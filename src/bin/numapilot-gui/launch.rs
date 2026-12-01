//! `numapilot-gui --open TOOL`: what the menu shortcuts run (see `numapilot::launchers`).
//!
//! Turns the tool's container (or AI model) on when it is off, opens the tool, waits until it is
//! closed and then turns the container off again, but only when a shortcut turned it on and no
//! other shortcut is still using it. Web tools open in their own app window (a Chromium-family
//! browser with `--app`, or Firefox/LibreWolf with a separate profile) so closing that window is
//! "closing the tool"; without such a browser they open in the default browser and the container
//! stops after `IDLE_GRACE` with no connection to it.

use crate::jobs::{home, sibling_abs};
use crate::lab::{code_url, ensure_ssh_config, gfx, jupyter_url};
use numapilot::labcfg::LabSettings;
use numapilot::launchers::wait_port;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Default-browser fallback: stop after this long without any connection to the tool.
const IDLE_GRACE: Duration = Duration::from_secs(10 * 60);

/// What a tool runs on: shortcuts with the same key share it (and its on/off).
#[derive(Clone)]
enum Backend {
    Lab,
    Llm,
    Datasci,
    Automation,
    AiApp(numapilot::aiapps::AiApp),
    /// Container made by the "New container" wizard.
    Custom(numapilot::boxes::App),
    /// Any other container (apps chosen in its Tools window, terminal).
    Plain(String),
}

impl Backend {
    fn key(&self) -> String {
        match self {
            Backend::Lab => "lab".into(),
            Backend::Llm => "llm".into(),
            Backend::Datasci => "datasci".into(),
            Backend::Automation => "automation".into(),
            Backend::AiApp(a) => a.unit(),
            Backend::Custom(b) => format!("c-{}", b.name),
            Backend::Plain(n) => format!("c-{n}"),
        }
    }

    fn label(&self) -> String {
        match self {
            Backend::Lab => crate::i18n::tr("GPU lab").into(),
            Backend::Llm => crate::i18n::tr("AI server").into(),
            Backend::Datasci => crate::i18n::tr("data science").into(),
            Backend::Automation => "n8n + Nod".into(),
            Backend::AiApp(a) => a.name.clone(),
            Backend::Custom(b) => numapilot::launchers::container_name(&format!("c:{}", b.name)),
            Backend::Plain(n) => numapilot::launchers::container_name(&format!("c:{n}")),
        }
    }

    fn running(&self) -> bool {
        let st = LabSettings::load();
        match self {
            Backend::Lab => container_running(&st.get("LAB_NAME")),
            Backend::Llm => container_running(&st.get("LLM_NAME")),
            Backend::Datasci => {
                numapilot::datasci::status().state == numapilot::datasci::State::Running
            }
            Backend::Automation => {
                let s = numapilot::automation::status();
                s.n8n == numapilot::automation::State::Running
            }
            Backend::Custom(b) => container_running(&b.name),
            Backend::Plain(n) => container_running(n),
            Backend::AiApp(a) => numapilot::aiapps::running(std::slice::from_ref(a))
                .first()
                .copied()
                .unwrap_or(false),
        }
    }

    fn up_argv(&self) -> Vec<String> {
        let cli = |a: &[&str]| {
            let mut v = vec![sibling_abs("numapilot")];
            v.extend(a.iter().map(|s| s.to_string()));
            v
        };
        match self {
            Backend::Lab => gfx(&["lab", "up"]),
            Backend::Llm => gfx(&["llm", "up"]),
            Backend::Datasci => cli(&["datasci", "up"]),
            Backend::Automation => cli(&["automation", "up"]),
            Backend::Custom(b) => engine_cmd(&["start", &b.name]),
            Backend::Plain(n) => engine_cmd(&["start", n]),
            Backend::AiApp(a) => {
                let cfg = numapilot::config::Config::load().unwrap_or_default();
                a.up_argv(&numapilot::topo::Topology::load(&cfg))
            }
        }
    }

    fn down_argv(&self) -> Vec<String> {
        let cli = |a: &[&str]| {
            let mut v = vec![sibling_abs("numapilot")];
            v.extend(a.iter().map(|s| s.to_string()));
            v
        };
        match self {
            Backend::Lab => gfx(&["lab", "down"]),
            Backend::Llm => gfx(&["llm", "down"]),
            Backend::Datasci => cli(&["datasci", "down"]),
            Backend::Automation => cli(&["automation", "down"]),
            Backend::AiApp(a) => a.down_argv(),
            Backend::Custom(b) => engine_cmd(&["stop", &b.name]),
            Backend::Plain(n) => engine_cmd(&["stop", n]),
        }
    }

    /// Port that answers once the backend is ready.
    fn port(&self) -> Option<u16> {
        let st = LabSettings::load();
        let p = |k: &str| st.get(k).trim().parse().ok();
        match self {
            Backend::Lab => p("LAB_PORT_JUPYTER"),
            Backend::Llm => p("LLM_PORT"),
            Backend::Datasci => Some(numapilot::datasci::PORT),
            Backend::Automation => Some(numapilot::automation::N8N_PORT),
            Backend::AiApp(a) => Some(a.port),
            Backend::Custom(b) => numapilot::boxes::port_of(&b.url),
            Backend::Plain(_) => None,
        }
    }
}

/// The backend of a container, so its shortcuts share the on/off with the tab's ones.
fn backend_for(container: &str) -> Backend {
    let st = LabSettings::load();
    if container == numapilot::datasci::NAME {
        Backend::Datasci
    } else if container == st.get("LAB_NAME") {
        Backend::Lab
    } else if container == st.get("LLM_NAME") {
        Backend::Llm
    } else if container == numapilot::automation::N8N_NAME {
        Backend::Automation
    } else if let Some(b) = numapilot::boxes::apps()
        .into_iter()
        .find(|b| b.name == container)
    {
        Backend::Custom(b)
    } else {
        Backend::Plain(container.to_string())
    }
}

fn engine_cmd(args: &[&str]) -> Vec<String> {
    let mut v = vec![numapilot::containers::engine().unwrap_or_else(|| "podman".into())];
    v.extend(args.iter().map(|s| s.to_string()));
    v
}

fn container_running(name: &str) -> bool {
    let Some(eng) = numapilot::containers::engine() else {
        return false;
    };
    Command::new(eng)
        .args(["inspect", "-f", "{{.State.Running}}", name])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "true")
}

/// How the tool is shown and how its closing is noticed.
enum Show {
    /// Web page (url, port the browser connects to, text to copy first).
    Web(String, u16, Option<(String, String)>),
    /// The PC's VS Code connected to the lab by SSH.
    VsCode,
    /// PyCharm inside the lab (X11/Wayland from the container).
    PyCharm,
    /// Terminal inside a container.
    Terminal(String),
    /// Terminal running a command (argv).
    TerminalCmd(Vec<String>),
    /// App installed in a container, opened on this screen (or in a terminal).
    App {
        container: String,
        exec: String,
        terminal: bool,
    },
    /// Spyder from the data science container.
    DatasciSpyder,
}

fn resolve(id: &str) -> Option<(Backend, Show)> {
    let st = LabSettings::load();
    let port = |k: &str| st.get(k).trim().parse::<u16>().unwrap_or(0);
    Some(match id {
        "ai-chat" => {
            let p = port("LLM_PORT");
            (
                Backend::Llm,
                Show::Web(format!("http://127.0.0.1:{p}"), p, None),
            )
        }
        "lab-jupyter" => (
            Backend::Lab,
            Show::Web(jupyter_url(&st), port("LAB_PORT_JUPYTER"), None),
        ),
        "lab-vscode-web" => (
            Backend::Lab,
            Show::Web(
                code_url(&st),
                port("LAB_PORT_CODE"),
                Some((
                    st.token(),
                    crate::i18n::tr("VS Code password copied (paste it on the login screen)")
                        .into(),
                )),
            ),
        ),
        "lab-vscode" => (Backend::Lab, Show::VsCode),
        "lab-pycharm" => (Backend::Lab, Show::PyCharm),
        "lab-terminal" => (Backend::Lab, Show::Terminal(st.get("LAB_NAME"))),
        "datasci" => (
            Backend::Datasci,
            Show::Web(numapilot::datasci::url(), numapilot::datasci::PORT, None),
        ),
        "datasci-spyder" => (Backend::Datasci, Show::DatasciSpyder),
        "datasci-terminal" => (
            Backend::Datasci,
            Show::Terminal(numapilot::datasci::NAME.into()),
        ),
        "n8n" => (
            Backend::Automation,
            Show::Web(
                numapilot::automation::n8n_url(),
                numapilot::automation::N8N_PORT,
                None,
            ),
        ),
        "nod" => {
            let p = numapilot::automation::nod_port();
            (
                Backend::Automation,
                Show::Web(
                    numapilot::automation::nod_url(p),
                    p,
                    numapilot::automation::nod_token().map(|t| {
                        (
                            t,
                            crate::i18n::tr(
                                "Nod access token copied (paste it on the login screen)",
                            )
                            .into(),
                        )
                    }),
                ),
            )
        }
        _ if id.starts_with("ct-") => {
            let p = numapilot::ctapps::find(id)?;
            (
                backend_for(&p.container),
                Show::App {
                    container: p.container,
                    exec: p.app.exec,
                    terminal: p.app.terminal,
                },
            )
        }
        _ if id.starts_with("run:") || id.starts_with("trun:") => {
            let (kind, rest) = id.split_once(':')?;
            let (container, exec) = rest.split_once(':')?;
            (
                backend_for(container),
                Show::App {
                    container: container.into(),
                    exec: exec.into(),
                    terminal: kind == "trun",
                },
            )
        }
        _ if id.starts_with("term:") => {
            let container = &id["term:".len()..];
            let shell = if numapilot::ctapps::is_distrobox(container) {
                vec!["distrobox".into(), "enter".into(), container.into()]
            } else {
                engine_cmd(&[
                    "exec",
                    "-it",
                    container,
                    "sh",
                    "-c",
                    "command -v bash >/dev/null && exec bash || exec sh",
                ])
            };
            (backend_for(container), Show::TerminalCmd(shell))
        }
        _ if id.starts_with("box-") => {
            let name = &id["box-".len()..];
            let b = numapilot::boxes::apps()
                .into_iter()
                .find(|b| b.name == name)?;
            let secret = numapilot::boxes::secret_of(&b.name);
            let show = match b.kind {
                numapilot::boxes::Kind::Web => {
                    let clip = (b.template == "code-server")
                        .then_some(secret)
                        .flatten()
                        .map(|s| {
                            (
                                s,
                                crate::i18n::tr("Password copied (paste it on the login screen)")
                                    .into(),
                            )
                        });
                    Show::Web(
                        b.url.clone(),
                        numapilot::boxes::port_of(&b.url).unwrap_or(0),
                        clip,
                    )
                }
                numapilot::boxes::Kind::Service => Show::TerminalCmd(engine_cmd(&[
                    "exec", "-it", &b.name, "psql", "-U", "postgres",
                ])),
                numapilot::boxes::Kind::Box => {
                    Show::TerminalCmd(vec!["distrobox".into(), "enter".into(), b.name.clone()])
                }
            };
            (Backend::Custom(b), show)
        }
        _ => {
            let slug = id.strip_prefix("app-")?;
            let a = numapilot::aiapps::load_apps()
                .into_iter()
                .find(|a| numapilot::launchers::slug(&a.name) == slug)?;
            let (url, p) = (a.url(), a.port);
            (Backend::AiApp(a), Show::Web(url, p, None))
        }
    })
}

fn notify(text: &str) {
    let _ = Command::new("notify-send")
        .args([
            "-a",
            "numapilot",
            "-i",
            "preferences-system-performance",
            "numapilot",
            text,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn copy(text: &str) -> bool {
    for (bin, args) in [
        ("wl-copy", &[][..]),
        ("xclip", &["-selection", "clipboard"][..]),
        ("xsel", &["--clipboard", "--input"][..]),
    ] {
        if !numapilot::containers::which(bin) {
            continue;
        }
        if let Ok(mut c) = Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            use std::io::Write;
            if let Some(mut i) = c.stdin.take() {
                let _ = i.write_all(text.as_bytes());
            }
            // wl-copy stays in the background serving the clipboard.
            std::thread::spawn(move || {
                let _ = c.wait();
            });
            return true;
        }
    }
    false
}

fn run(argv: &[String]) -> bool {
    numapilot::log::info(&format!("launch: {}", argv.join(" ")));
    Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

// ---------- sharing a backend between shortcuts ----------

fn use_dir(b: &Backend) -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("numapilot-launch")
        .join(b.key())
}

fn alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

/// Other shortcuts (live processes) still using the backend.
fn others(b: &Backend) -> usize {
    let me = std::process::id();
    std::fs::read_dir(use_dir(b))
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
                .filter(|p| *p != me && alive(*p))
                .count()
        })
        .unwrap_or(0)
}

// ---------- app windows ----------

fn default_browser() -> String {
    crate::jobs::quick(&["xdg-settings", "get", "default-web-browser"]).to_lowercase()
}

const CHROMIUMS: &[&str] = &[
    "chromium",
    "google-chrome-stable",
    "google-chrome",
    "brave",
    "brave-browser",
    "vivaldi-stable",
    "microsoft-edge-stable",
];
const FIREFOXES: &[&str] = &["firefox", "librewolf", "floorp"];

/// Browser for an app window: the default one when it can, else any that can.
fn app_browser() -> Option<(String, bool)> {
    let def = default_browser();
    let chromium = CHROMIUMS.iter().find(|b| numapilot::containers::which(b));
    let firefox = FIREFOXES.iter().find(|b| numapilot::containers::which(b));
    let def_is_firefox = FIREFOXES
        .iter()
        .any(|f| def.contains(f.trim_end_matches("-stable")));
    match (def_is_firefox, chromium, firefox) {
        (true, _, Some(f)) => Some((f.to_string(), false)),
        (_, Some(c), _) => Some((c.to_string(), true)),
        (_, None, Some(f)) => Some((f.to_string(), false)),
        _ => None,
    }
}

fn profile_dir(browser: &str, id: &str) -> PathBuf {
    home()
        .join(".local/share/numapilot/app-windows")
        .join(browser)
        .join(id)
}

/// Firefox profile without first-run pages.
fn firefox_profile(dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    let user = dir.join("user.js");
    if !user.is_file() {
        let _ = std::fs::write(
            user,
            "user_pref(\"browser.shell.checkDefaultBrowser\", false);\n\
             user_pref(\"browser.aboutwelcome.enabled\", false);\n\
             user_pref(\"browser.startup.homepage_override.mstone\", \"ignore\");\n\
             user_pref(\"datareporting.policy.dataSubmissionPolicyBypassNotification\", true);\n\
             user_pref(\"trailhead.firstrun.didSeeAboutWelcome\", true);\n\
             user_pref(\"browser.tabs.warnOnClose\", false);\n",
        );
    }
}

/// Opens the page in its own window and waits for it to close (true); false = could not.
fn app_window(id: &str, url: &str) -> bool {
    let Some((browser, chromium)) = app_browser() else {
        return false;
    };
    let dir = profile_dir(&browser, id);
    let mut c = Command::new(&browser);
    if chromium {
        let _ = std::fs::create_dir_all(&dir);
        c.arg(format!("--app={url}"))
            .arg(format!("--user-data-dir={}", dir.display()))
            .args([
                "--no-first-run",
                "--no-default-browser-check",
                &format!("--class=numapilot-{id}"),
            ]);
    } else {
        firefox_profile(&dir);
        c.args(["--new-instance", "--profile"]).arg(&dir).arg(url);
    }
    numapilot::log::info(&format!("launch: app window {browser} {id}"));
    match c
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
    {
        Ok(_) => true,
        Err(e) => {
            numapilot::log::warn(&format!("launch: {browser}: {e}"));
            false
        }
    }
}

// ---------- watching connections ----------

/// Established TCP connections from this PC to 127.0.0.1/::1 port `port` (the browser's side).
fn connections(port: u16) -> usize {
    let hex = format!("{port:04X}");
    ["/proc/net/tcp", "/proc/net/tcp6"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .map(|t| count_conns(&t, &hex))
        .sum()
}

/// Lines of /proc/net/tcp whose remote port is `hex` and state is ESTABLISHED (01).
pub fn count_conns(table: &str, hex: &str) -> usize {
    table
        .lines()
        .skip(1)
        .filter(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            f.len() > 3 && f[3] == "01" && f[2].rsplit(':').next() == Some(hex)
        })
        .count()
}

/// Waits for a first connection (up to `first`), then until none for `grace`.
fn wait_idle(port: u16, first: Duration, grace: Duration) {
    let start = Instant::now();
    while connections(port) == 0 {
        if start.elapsed() > first {
            return;
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    let mut quiet_since: Option<Instant> = None;
    loop {
        std::thread::sleep(Duration::from_secs(5));
        if connections(port) > 0 {
            quiet_since = None;
        } else if quiet_since.get_or_insert_with(Instant::now).elapsed() > grace {
            return;
        }
    }
}

fn terminal_blocking(container: &str) -> bool {
    let Some(eng) = numapilot::containers::engine() else {
        return false;
    };
    terminal_run(&[
        eng,
        "exec".into(),
        "-it".into(),
        container.into(),
        "bash".into(),
    ])
}

/// Runs argv in a terminal window and waits for the window to close.
fn terminal_run(inner: &[String]) -> bool {
    let has = |b: &str| numapilot::containers::which(b);
    let mut c = if has("konsole") {
        let mut c = Command::new("konsole");
        c.args(["--nofork", "-e"]);
        c
    } else if has("gnome-terminal") {
        let mut c = Command::new("gnome-terminal");
        c.args(["--wait", "--"]);
        c
    } else if has("kitty") {
        Command::new("kitty")
    } else if has("alacritty") {
        let mut c = Command::new("alacritty");
        c.arg("-e");
        c
    } else if has("xterm") {
        let mut c = Command::new("xterm");
        c.arg("-e");
        c
    } else {
        return false;
    };
    c.args(inner)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
}

fn pycharm_open(lab: &str) -> bool {
    let Some(eng) = numapilot::containers::engine() else {
        return false;
    };
    Command::new(eng)
        .args(["exec", lab, "pgrep", "-f", "/opt/pycharm/"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

fn show(id: &str, s: &Show) {
    let st = LabSettings::load();
    match s {
        Show::Web(url, port, clip) => {
            if let Some((text, msg)) = clip
                && copy(text)
            {
                notify(msg);
            }
            if !app_window(id, url) {
                let _ = crate::jobs::open_url(url);
                wait_idle(*port, Duration::from_secs(120), IDLE_GRACE);
            }
        }
        Show::VsCode => {
            let bin = ["code", "codium", "code-oss"]
                .into_iter()
                .find(|b| numapilot::containers::which(b));
            let Some(bin) = bin else {
                notify(&crate::i18n::tr("VS Code is not installed on the PC"));
                return;
            };
            let _ = ensure_ssh_config(&st);
            let _ = Command::new(bin)
                .args([
                    "--new-window",
                    "--remote",
                    "ssh-remote+gfx906-lab",
                    "/workspace",
                ])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            // VS Code keeps an SSH connection to the lab while its window is open.
            let ssh = st.get("LAB_PORT_SSH").trim().parse().unwrap_or(2222);
            wait_idle(ssh, Duration::from_secs(180), Duration::from_secs(30));
        }
        Show::PyCharm => {
            let lab = st.get("LAB_NAME");
            if !run(&gfx(&["lab", "pycharm"])) {
                notify(&crate::i18n::tr(
                    "PyCharm did not open (is it installed in the lab?)",
                ));
                return;
            }
            let start = Instant::now();
            while !pycharm_open(&lab) && start.elapsed() < Duration::from_secs(60) {
                std::thread::sleep(Duration::from_secs(2));
            }
            while pycharm_open(&lab) {
                std::thread::sleep(Duration::from_secs(5));
            }
        }
        Show::DatasciSpyder => {
            let mut log = |m: &str| numapilot::log::info(&format!("launch: {m}"));
            if !numapilot::datasci::spyder_running() {
                if let Err(e) = numapilot::datasci::spyder_open(&mut log) {
                    notify(&e);
                    return;
                }
                let start = Instant::now();
                while !numapilot::datasci::spyder_running()
                    && start.elapsed() < Duration::from_secs(90)
                {
                    std::thread::sleep(Duration::from_secs(2));
                }
            }
            while numapilot::datasci::spyder_running() {
                std::thread::sleep(Duration::from_secs(5));
            }
        }
        Show::App {
            container,
            exec,
            terminal,
        } => match numapilot::ctapps::argv_for(container, exec, *terminal) {
            Ok(argv) if *terminal => {
                if !terminal_run(&argv) {
                    notify(&crate::i18n::tr(
                        "no terminal found (konsole, gnome-terminal, kitty, alacritty, xterm)",
                    ));
                }
            }
            Ok(argv) => {
                // Blocks until the app closes (its last window).
                let st = Command::new(&argv[0])
                    .args(&argv[1..])
                    .stdin(Stdio::null())
                    .status();
                if !st.is_ok_and(|s| s.success()) {
                    notify(&crate::tf!(
                        "{} closed with an error (see numapilot log)",
                        "{} fechou com erro (veja numapilot log)",
                        exec
                    ));
                }
            }
            Err(e) => notify(&e),
        },
        Show::TerminalCmd(argv) => {
            if !terminal_run(argv) {
                notify(&crate::i18n::tr(
                    "no terminal found (konsole, gnome-terminal, kitty, alacritty, xterm)",
                ));
            }
        }
        Show::Terminal(name) => {
            if !terminal_blocking(name) {
                notify(&crate::i18n::tr(
                    "no terminal found (konsole, gnome-terminal, kitty, alacritty, xterm)",
                ));
            }
        }
    }
}

/// Entry point of `numapilot-gui --open ID`; returns the exit code.
pub fn main(id: &str) -> i32 {
    numapilot::log::init("launch");
    let Some((backend, how)) = resolve(id) else {
        notify(&crate::tf!(
            "Unknown shortcut \"{}\": create the menu shortcuts again in numapilot",
            "Atalho \"{}\" desconhecido: crie os atalhos do menu de novo no numapilot",
            id
        ));
        return 2;
    };
    let dir = use_dir(&backend);
    let _ = std::fs::create_dir_all(&dir);
    let me = dir.join(std::process::id().to_string());
    let _ = std::fs::write(&me, id);
    let marker = dir.join("started-by-shortcut");

    if !backend.running() {
        notify(&crate::tf!(
            "Turning on {} (closing the tool turns it off again)",
            "Ligando {} (fechar a ferramenta desliga de novo)",
            backend.label()
        ));
        if !run(&backend.up_argv()) {
            notify(&crate::tf!(
                "Could not turn on {}: open numapilot to see why",
                "Não deu para ligar {}: abra o numapilot para ver o motivo",
                backend.label()
            ));
            let _ = std::fs::remove_file(&me);
            return 1;
        }
        let _ = std::fs::write(&marker, "");
    }
    if let Some(p) = backend.port()
        && !wait_port(p, 600)
    {
        notify(&crate::tf!(
            "{} did not answer on port {}",
            "{} não respondeu na porta {}",
            backend.label(),
            p
        ));
    }

    show(id, &how);

    let _ = std::fs::remove_file(&me);
    // Turned on by a shortcut and nobody else using it: turn it off.
    if marker.is_file() && others(&backend) == 0 {
        // A few seconds for a reopened window to register first.
        std::thread::sleep(Duration::from_secs(5));
        if others(&backend) == 0 && marker.is_file() {
            let _ = std::fs::remove_file(&marker);
            if run(&backend.down_argv()) {
                notify(&crate::tf!(
                    "{} turned off",
                    "{} desligado",
                    backend.label()
                ));
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_established_client_connections() {
        let t = "  sl  local_address rem_address   st\n\
                 0: 0100007F:A1B2 0100007F:22B8 01 0\n\
                 1: 0100007F:22B8 0100007F:A1B2 01 0\n\
                 2: 0100007F:A1B3 0100007F:22B8 06 0\n\
                 3: 00000000:22B8 00000000:0000 0A 0\n";
        // 0x22B8 = 8888: only the browser's side of the established one counts.
        assert_eq!(count_conns(t, "22B8"), 1);
        assert_eq!(count_conns(t, "1F90"), 0);
    }
}
