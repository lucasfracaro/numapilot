//! Apps installed inside a container (its .desktop files): the "Tools" window lists them, the
//! chosen ones become menu shortcuts and/or buttons in the AI tabs, and they open on this
//! screen (X11/Xwayland, or `distrobox enter` for distrobox boxes). Also installs PyCharm
//! Community into a container.

use std::path::PathBuf;
use std::process::{Command, Stdio};

/// An app found inside a container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopApp {
    /// File name without ".desktop".
    pub id: String,
    pub name: String,
    /// Command (field codes like %U removed).
    pub exec: String,
    pub icon: String,
    /// Runs in a terminal (htop, vim...).
    pub terminal: bool,
}

/// Removes the .desktop field codes (%f %F %u %U %i %c %k ...); "%%" stays a "%".
pub fn strip_codes(exec: &str) -> String {
    let mut out = String::new();
    let mut it = exec.chars().peekable();
    while let Some(c) = it.next() {
        if c == '%' {
            match it.next() {
                Some('%') => out.push('%'),
                _ => {}
            }
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Reads "@@FILE path" + file blocks (the output of `LIST_SH`).
pub fn parse_listing(text: &str) -> Vec<DesktopApp> {
    let mut out: Vec<DesktopApp> = Vec::new();
    for block in text.split("@@FILE ").skip(1) {
        let (path, body) = block.split_once('\n').unwrap_or((block, ""));
        let id = path
            .trim()
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim_end_matches(".desktop")
            .to_string();
        let mut in_entry = false;
        let (mut name, mut exec, mut icon) = (String::new(), String::new(), String::new());
        let (mut terminal, mut hidden, mut app) = (false, false, true);
        for line in body.lines() {
            let l = line.trim();
            if l.starts_with('[') {
                in_entry = l == "[Desktop Entry]";
                continue;
            }
            if !in_entry {
                continue;
            }
            let Some((k, v)) = l.split_once('=') else {
                continue;
            };
            match k.trim() {
                "Name" => name = v.trim().to_string(),
                "Exec" => exec = strip_codes(v.trim()),
                "Icon" => icon = v.trim().to_string(),
                "Terminal" => terminal = v.trim() == "true",
                "NoDisplay" | "Hidden" => hidden |= v.trim() == "true",
                "Type" => app = v.trim() == "Application",
                _ => {}
            }
        }
        if id.is_empty() || name.is_empty() || exec.is_empty() || hidden || !app {
            continue;
        }
        // numapilot's own and distrobox-exported entries are not apps of the container.
        if is_own_launcher(&exec) || exec.contains("distrobox-enter") {
            continue;
        }
        if out.iter().any(|a| a.id == id) {
            continue;
        }
        out.push(DesktopApp {
            id,
            name,
            exec,
            icon,
            terminal,
        });
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// A command that runs numapilot itself (its menu shortcuts), not a program of the container.
fn is_own_launcher(exec: &str) -> bool {
    exec.split_whitespace().any(|w| {
        let base = w.rsplit('/').next().unwrap_or(w);
        base == "numapilot" || base == "numapilot-gui"
    })
}

/// Lists the .desktop files inside the container (the home one only when it is the
/// container's own home, not the PC's as in distrobox).
fn list_sh(with_home: bool) -> String {
    let mut dirs = String::from(
        "/usr/share/applications/*.desktop /usr/local/share/applications/*.desktop \
         /var/lib/flatpak/exports/share/applications/*.desktop",
    );
    if with_home {
        dirs.push_str(" \"$HOME\"/.local/share/applications/*.desktop");
    }
    format!(
        "for f in {dirs}; do [ -f \"$f\" ] && {{ echo \"@@FILE $f\"; cat \"$f\"; }}; done; true"
    )
}

fn engine() -> Result<String, String> {
    crate::containers::engine().ok_or_else(|| crate::i18n::tr("no podman/docker").into())
}

fn output(cmd: &mut Command) -> Option<std::process::Output> {
    cmd.stdin(Stdio::null()).output().ok()
}

fn inspect(engine: &str, container: &str, fmt: &str) -> Option<String> {
    let o = output(Command::new(engine).args(["inspect", "-f", fmt, container]))?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

pub fn running(container: &str) -> bool {
    let Ok(e) = engine() else { return false };
    inspect(&e, container, "{{.State.Running}}").as_deref() == Some("true")
}

/// Made by distrobox (it shares the PC's home and opens apps with `distrobox enter`).
pub fn is_distrobox(container: &str) -> bool {
    let Ok(e) = engine() else { return false };
    inspect(&e, container, "{{index .Config.Labels \"manager\"}}").as_deref() == Some("distrobox")
}

/// Mount points of the container.
fn mounts(container: &str) -> Vec<String> {
    let Ok(e) = engine() else { return vec![] };
    inspect(&e, container, "{{range .Mounts}}{{.Destination}} {{end}}")
        .map(|m| m.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Can open windows on this screen: distrobox, or the X11 or Wayland socket is mounted.
pub fn has_screen(container: &str) -> bool {
    if is_distrobox(container) {
        return true;
    }
    mounts(container)
        .iter()
        .any(|d| d == "/tmp/.X11-unix" || d == crate::datasci::WL_SOCKET)
}

/// Apps open as native Wayland clients: the container has this session's Wayland socket
/// (created by numapilot on a Wayland desktop), and the session is still Wayland.
fn has_wayland(container: &str) -> bool {
    crate::datasci::wayland_socket().is_some()
        && mounts(container)
            .iter()
            .any(|d| d == crate::datasci::WL_SOCKET)
}

/// Apps installed in the container. Turns it on for the reading when it is off (and off again).
pub fn list(container: &str) -> Result<Vec<DesktopApp>, String> {
    let e = engine()?;
    let was_on = running(container);
    if !was_on {
        let ok =
            output(Command::new(&e).args(["start", container])).is_some_and(|o| o.status.success());
        if !ok {
            return Err(crate::tf!(
                "could not turn on {}",
                "não deu para ligar {}",
                container
            ));
        }
    }
    let sh = list_sh(!is_distrobox(container));
    let o = output(Command::new(&e).args(["exec", container, "sh", "-c", &sh]));
    if !was_on {
        let _ = output(Command::new(&e).args(["stop", container]));
    }
    let o = o.ok_or(crate::i18n::tr("podman/docker did not answer"))?;
    if !o.status.success() {
        return Err(String::from_utf8_lossy(&o.stderr).trim().to_string());
    }
    Ok(parse_listing(&String::from_utf8_lossy(&o.stdout)))
}

/// Command that opens `exec` from the container on this screen (the container must be on).
/// `tty`: for terminal apps (run it inside a terminal window).
pub fn argv_for(container: &str, exec: &str, tty: bool) -> Result<Vec<String>, String> {
    let s = |x: &str| x.to_string();
    if is_distrobox(container) {
        return Ok(vec![
            s("distrobox"),
            s("enter"),
            s(container),
            s("--"),
            // The PC's shell (fish, zsh) may not exist in the box; pkexec (GParted...)
            // refuses a SHELL missing from its /etc/shells.
            s("env"),
            s("SHELL=/bin/bash"),
            s("sh"),
            s("-c"),
            s(exec),
        ]);
    }
    let e = engine()?;
    let mut a = vec![e.clone(), s("exec")];
    if tty {
        a.push(s("-it"));
    } else {
        let wayland = has_wayland(container);
        let display = std::env::var("DISPLAY").ok().filter(|d| !d.is_empty());
        if display.is_none() && !wayland {
            return Err(crate::i18n::tr(
                "no X11 screen (DISPLAY): the app needs a desktop session with X11 or Xwayland",
            )
            .into());
        }
        if !has_screen(container) {
            return Err(crate::tf!(
                "{} was created without access to the screen: create it again in numapilot to open windows from it",
                "{} foi criado sem acesso à tela: crie de novo no numapilot para abrir janelas dele",
                container
            ));
        }
        // X11 stays available as the fallback (and for Java apps such as PyCharm).
        if let Some(display) = &display {
            a.extend([s("-e"), format!("DISPLAY={display}")]);
            if let Some(x) = crate::datasci::share_xauth_into(&e, container, display) {
                a.extend([s("-e"), format!("XAUTHORITY={x}")]);
            }
        }
        let toolkit: &[&str] = if wayland {
            crate::datasci::WAYLAND_ENV
        } else {
            &["QT_QPA_PLATFORM=xcb", "GDK_BACKEND=x11"]
        };
        for v in toolkit.iter().chain(&[
            "QTWEBENGINE_CHROMIUM_FLAGS=--disable-gpu",
            "QTWEBENGINE_DISABLE_SANDBOX=1",
        ]) {
            a.extend([s("-e"), s(v)]);
        }
    }
    a.extend([s(container), s("sh"), s("-c"), s(exec)]);
    Ok(a)
}

// ---------- chosen apps ----------

/// An app chosen in the "Tools" window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pinned {
    pub container: String,
    pub app: DesktopApp,
    /// Shortcut in the "numapilot AI" menu.
    pub menu: bool,
    /// Button in the Lab and AI server tabs.
    pub tab: bool,
}

impl Pinned {
    /// Shortcut/launch id (`numapilot-gui --open ID`).
    pub fn tool_id(&self) -> String {
        tool_id(&self.container, &self.app.id)
    }
}

pub fn tool_id(container: &str, app: &str) -> String {
    format!(
        "ct-{}-{}",
        crate::launchers::slug(container),
        crate::launchers::slug(app)
    )
}

pub fn pins_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".config"))
        .join("numapilot/container-apps.tsv")
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\n'], " ")
}

pub fn parse_pins(text: &str) -> Vec<Pinned> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            if f.len() < 8 {
                return None;
            }
            Some(Pinned {
                container: f[0].into(),
                app: DesktopApp {
                    id: f[1].into(),
                    name: f[2].into(),
                    exec: f[3].into(),
                    icon: f[4].into(),
                    terminal: f[5] == "1",
                },
                menu: f[6] == "1",
                tab: f[7] == "1",
            })
        })
        .collect()
}

pub fn pins_text(pins: &[Pinned]) -> String {
    let b = |v: bool| if v { "1" } else { "0" };
    let mut t = String::from(
        "# container\tapp\tname\tcommand\ticon\tterminal\tmenu\ttab (numapilot, Tools window)\n",
    );
    for p in pins {
        t.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            clean(&p.container),
            clean(&p.app.id),
            clean(&p.app.name),
            clean(&p.app.exec),
            clean(&p.app.icon),
            b(p.app.terminal),
            b(p.menu),
            b(p.tab)
        ));
    }
    t
}

pub fn pinned() -> Vec<Pinned> {
    std::fs::read_to_string(pins_path())
        .map(|t| parse_pins(&t))
        .unwrap_or_default()
}

pub fn find(id: &str) -> Option<Pinned> {
    pinned().into_iter().find(|p| p.tool_id() == id)
}

/// Saves the choice of an app (removed when neither menu nor tab is on) and updates the menu
/// shortcuts when they exist.
pub fn set(p: Pinned) -> Result<(), String> {
    let mut all = pinned();
    all.retain(|x| !(x.container == p.container && x.app.id == p.app.id));
    if p.menu || p.tab {
        all.push(p);
    }
    let path = pins_path();
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(&path, pins_text(&all)).map_err(|e| format!("{}: {e}", path.display()))?;
    crate::launchers::refresh_if_present();
    Ok(())
}

/// Forgets the apps of a removed container.
pub fn forget_container(container: &str) {
    let mut all = pinned();
    let n = all.len();
    all.retain(|x| x.container != container);
    if all.len() != n {
        let _ = std::fs::write(pins_path(), pins_text(&all));
    }
}

/// Nickname key of a container ("datasci", "lab"... or "c:NAME").
pub fn name_key(container: &str) -> String {
    let st = crate::labcfg::LabSettings::load();
    if container == crate::datasci::NAME {
        "datasci".into()
    } else if container == st.get("LAB_NAME") {
        "lab".into()
    } else if container == st.get("LLM_NAME") {
        "llm".into()
    } else if container == crate::automation::N8N_NAME {
        "automation".into()
    } else {
        format!("c:{container}")
    }
}

/// Icon for the PC's menu: a theme name is kept, a path inside the container is not visible.
pub fn host_icon(app: &DesktopApp) -> String {
    if app.id.contains("pycharm") || app.exec.contains("pycharm") {
        "pycharm".into()
    } else if !app.icon.is_empty() && !app.icon.contains('/') {
        app.icon.clone()
    } else if app.terminal {
        "utilities-terminal".into()
    } else {
        "application-x-executable".into()
    }
}

// ---------- PyCharm Community ----------

/// JetBrains' release list: Community (PCC) first, the unified PyCharm (free core) after.
const RELEASES: &[&str] = &[
    "https://data.services.jetbrains.com/products/releases?code=PCC&latest=true&type=release",
    "https://data.services.jetbrains.com/products/releases?code=PCP&latest=true&type=release",
];

/// (version, tarball link, checksum link) from a JetBrains release answer.
pub fn parse_release(json: &str) -> Option<(String, String, Option<String>)> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    let obj = v.as_object()?;
    let rel = obj.values().find_map(|r| r.as_array()?.first().cloned())?;
    let linux = rel.get("downloads")?.get("linux")?;
    let link = linux.get("link")?.as_str()?.to_string();
    let sum = linux
        .get("checksumLink")
        .and_then(|s| s.as_str())
        .map(String::from);
    let ver = rel.get("version")?.as_str()?.to_string();
    Some((ver, link, sum))
}

fn curl(url: &str) -> Result<String, String> {
    let o = output(Command::new("curl").args(["-fsSL", "--max-time", "60", url]))
        .ok_or(crate::i18n::tr("curl is not installed"))?;
    if !o.status.success() {
        return Err(crate::tf!(
            "download failed: {}",
            "falha ao baixar: {}",
            url
        ));
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Downloads (once) the latest PyCharm to ~/.cache/numapilot/pycharm and checks its SHA-256.
pub fn pycharm_tarball(log: &mut dyn FnMut(&str)) -> Result<PathBuf, String> {
    let mut last = String::new();
    let mut found = None;
    for url in RELEASES {
        match curl(url).map(|j| parse_release(&j)) {
            Ok(Some(r)) => {
                found = Some(r);
                break;
            }
            Ok(None) => {}
            Err(e) => last = e,
        }
    }
    let (ver, link, sum) = found.ok_or(last)?;
    let file = link
        .rsplit('/')
        .next()
        .unwrap_or("pycharm.tar.gz")
        .to_string();
    let dir = crate::labcfg::home().join(".cache/numapilot/pycharm");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let dest = dir.join(&file);
    if dest.is_file() {
        return Ok(dest);
    }
    log(&crate::tf!(
        "Downloading PyCharm {} ({}), about 1 GB, only once",
        "Baixando o PyCharm {} ({}), cerca de 1 GB, só uma vez",
        ver,
        file
    ));
    let part = dir.join(format!("{file}.part"));
    let st = Command::new("curl")
        .args(["-fL", "--progress-bar", "-o"])
        .arg(&part)
        .arg(&link)
        .stdin(Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    if !st.success() {
        let _ = std::fs::remove_file(&part);
        return Err(crate::tf!(
            "download failed: {}",
            "falha ao baixar: {}",
            link
        ));
    }
    if let Some(s) = sum {
        let want = curl(&s)?
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_lowercase();
        let got = output(Command::new("sha256sum").arg(&part))
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .unwrap_or_default();
        if want.is_empty() || got != want {
            let _ = std::fs::remove_file(&part);
            return Err(crate::i18n::tr("the PyCharm download did not match its SHA-256").into());
        }
    }
    std::fs::rename(&part, &dest).map_err(|e| e.to_string())?;
    Ok(dest)
}

/// Libraries the bundled Java runtime needs (Debian/Ubuntu and Fedora names).
const JBR_APT: &str =
    "libxi6 libxrender1 libxext6 libxtst6 libx11-6 libfreetype6 libfontconfig1 fonts-dejavu-core";
const JBR_DNF: &str =
    "libXi libXrender libXext libXtst libX11 freetype fontconfig dejavu-sans-fonts";

/// Folder of PyCharm inside the container's home.
pub const PYCHARM_DIR: &str = ".local/share/numapilot-pycharm";

fn exec_user(engine: &str, container: &str) -> Vec<String> {
    // distrobox containers run as root: use the PC user and home (they share it).
    if is_distrobox(container) {
        let uid = unsafe { libc::getuid() };
        vec![
            engine.into(),
            "exec".into(),
            "-u".into(),
            uid.to_string(),
            "-e".into(),
            format!("HOME={}", crate::labcfg::home().display()),
            container.into(),
        ]
    } else {
        vec![engine.into(), "exec".into(), container.into()]
    }
}

fn run(log: &mut dyn FnMut(&str), argv: &[String]) -> Result<(), String> {
    log(&format!("$ {}", argv.join(" ")));
    let st = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("{}: {e}", argv[0]))?;
    if st.success() {
        Ok(())
    } else {
        Err(crate::tf!("failed: {}", "falhou: {}", argv.join(" ")))
    }
}

/// PyCharm is installed in the container.
pub fn has_pycharm(container: &str) -> bool {
    let Ok(e) = engine() else { return false };
    let mut a = exec_user(&e, container);
    a.extend([
        "sh".into(),
        "-c".into(),
        format!("[ -d \"$HOME/{PYCHARM_DIR}/bin\" ]"),
    ]);
    output(Command::new(&a[0]).args(&a[1..])).is_some_and(|o| o.status.success())
}

/// Installs PyCharm Community in the container's home (kept when the container is recreated if
/// the home is a volume) with a .desktop entry, so it shows up in the Tools window. The
/// container must be on.
pub fn install_pycharm(container: &str, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let e = engine()?;
    // System libraries (lost when a container is recreated, so checked every time).
    let libs = format!(
        "if command -v apt-get >/dev/null; then (dpkg -s libxtst6 libxi6 libfreetype6 >/dev/null 2>&1 || \
         (apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends {JBR_APT})); \
         elif command -v dnf >/dev/null; then (rpm -q libXtst libXi >/dev/null 2>&1 || dnf install -y -q {JBR_DNF}); fi"
    );
    if let Err(err) = run(
        log,
        &[
            e.clone(),
            "exec".into(),
            "-u".into(),
            "root".into(),
            container.into(),
            "sh".into(),
            "-c".into(),
            libs,
        ],
    ) {
        log(&err);
    }
    if has_pycharm(container) {
        log(&crate::i18n::tr(
            "PyCharm is already installed in the container",
        ));
        return Ok(());
    }
    let tar = pycharm_tarball(log)?;
    // Community until 2025.2; after that JetBrains ships one PyCharm (free core features).
    let title = if tar.to_string_lossy().contains("community") {
        "PyCharm Community"
    } else {
        "PyCharm"
    };
    let inside = "/tmp/numapilot-pycharm.tar.gz";
    run(
        log,
        &[
            e.clone(),
            "cp".into(),
            tar.to_string_lossy().into_owned(),
            format!("{container}:{inside}"),
        ],
    )?;
    let _ = run(
        log,
        &[
            e.clone(),
            "exec".into(),
            "-u".into(),
            "root".into(),
            container.into(),
            "chmod".into(),
            "0644".into(),
            inside.into(),
        ],
    );
    let desktop_dir = if is_distrobox(container) {
        // The PC's home is shared: keep the entry inside the box (its /usr/local).
        "/usr/local/share/applications"
    } else {
        "$HOME/.local/share/applications"
    };
    let script = format!(
        "set -e; d=\"$HOME/{PYCHARM_DIR}\"; rm -rf \"$d\"; mkdir -p \"$d\"; \
         tar xzf {inside} -C \"$d\" --strip-components=1; \
         b=\"$d/bin/pycharm\"; [ -x \"$b\" ] || b=\"$d/bin/pycharm.sh\"; \
         printf '[Desktop Entry]\\nType=Application\\nName={title}\\nExec=%s\\nIcon=%s\\nTerminal=false\\nCategories=Development;IDE;\\n' \
         \"$b\" \"$d/bin/pycharm.png\" > \"$d/numapilot-pycharm.desktop\""
    );
    let mut a = exec_user(&e, container);
    a.extend(["sh".into(), "-c".into(), script]);
    log(&crate::i18n::tr("Unpacking PyCharm in the container"));
    run(log, &a)?;
    let place = format!(
        "mkdir -p {desktop_dir} && cp \"$HOME/{PYCHARM_DIR}/numapilot-pycharm.desktop\" {desktop_dir}/"
    );
    let mut a = if is_distrobox(container) {
        vec![
            e.clone(),
            "exec".into(),
            "-u".into(),
            "root".into(),
            "-e".into(),
            format!("HOME={}", crate::labcfg::home().display()),
            container.into(),
        ]
    } else {
        exec_user(&e, container)
    };
    a.extend(["sh".into(), "-c".into(), place]);
    run(log, &a)?;
    let _ = run(
        log,
        &[
            e,
            "exec".into(),
            "-u".into(),
            "root".into(),
            container.into(),
            "rm".into(),
            "-f".into(),
            inside.into(),
        ],
    );
    log(&crate::i18n::tr("PyCharm installed in the container"));
    Ok(())
}

/// Installs PyCharm in the container (turning it on when needed) and keeps it as a menu
/// shortcut and a tab button.
pub fn pycharm_setup(container: &str, log: &mut dyn FnMut(&str)) -> Result<Pinned, String> {
    let e = engine()?;
    if !running(container) {
        run(log, &[e, "start".into(), container.into()])?;
    }
    if !has_screen(container) {
        return Err(crate::tf!(
            "{} was created without access to the screen: create it again in numapilot to open windows from it",
            "{} foi criado sem acesso à tela: crie de novo no numapilot para abrir janelas dele",
            container
        ));
    }
    install_pycharm(container, log)?;
    let app = pycharm_app(container).ok_or(crate::i18n::tr(
        "PyCharm was unpacked but its menu entry was not found in the container",
    ))?;
    let p = Pinned {
        container: container.into(),
        app,
        menu: true,
        tab: true,
    };
    set(p.clone())?;
    Ok(p)
}

/// The PyCharm entry of a container where it was installed (for pinning it).
pub fn pycharm_app(container: &str) -> Option<DesktopApp> {
    list(container)
        .ok()?
        .into_iter()
        .find(|a| a.id == "numapilot-pycharm")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_keeps_visible_apps_and_strips_field_codes() {
        let t = "@@FILE /usr/share/applications/gparted.desktop\n\
                 [Desktop Entry]\nType=Application\nName=GParted\nExec=/usr/sbin/gparted %f\nIcon=gparted\n\
                 [Desktop Action New]\nName=Other\nExec=nope\n\
                 @@FILE /usr/share/applications/hidden.desktop\n\
                 [Desktop Entry]\nType=Application\nName=Hidden\nExec=x\nNoDisplay=true\n\
                 @@FILE /usr/share/applications/htop.desktop\n\
                 [Desktop Entry]\nType=Application\nName=htop\nExec=htop\nTerminal=true\n\
                 @@FILE /home/u/.local/share/applications/numapilot-ai-x.desktop\n\
                 [Desktop Entry]\nType=Application\nName=Mine\nExec=numapilot-gui --open x\n";
        let apps = parse_listing(t);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "GParted");
        assert_eq!(apps[0].exec, "/usr/sbin/gparted");
        assert_eq!(apps[0].id, "gparted");
        assert!(apps[1].terminal);
        assert_eq!(strip_codes("a %U b %% c"), "a b % c");
        // PyCharm installed by numapilot lives in a folder with "numapilot" in its name.
        let t = "@@FILE /home/jovyan/.local/share/applications/numapilot-pycharm.desktop\n\
                 [Desktop Entry]\nType=Application\nName=PyCharm\n\
                 Exec=/home/jovyan/.local/share/numapilot-pycharm/bin/pycharm\n";
        assert_eq!(parse_listing(t).len(), 1);
    }

    #[test]
    fn pins_round_trip_and_ids() {
        let p = Pinned {
            container: "numapilot-datasci".into(),
            app: DesktopApp {
                id: "numapilot-pycharm".into(),
                name: "PyCharm Community".into(),
                exec: "/home/jovyan/.local/share/numapilot-pycharm/bin/pycharm".into(),
                icon: "/x/pycharm.png".into(),
                terminal: false,
            },
            menu: true,
            tab: false,
        };
        let back = parse_pins(&pins_text(std::slice::from_ref(&p)));
        assert_eq!(back, vec![p.clone()]);
        assert_eq!(p.tool_id(), "ct-numapilot-datasci-numapilot-pycharm");
        assert_eq!(host_icon(&p.app), "pycharm");
    }

    #[test]
    fn release_answer_gives_the_linux_tarball() {
        let j = r#"{"PCC":[{"version":"2025.2.1","downloads":{"linux":{"link":"https://download.jetbrains.com/python/pycharm-community-2025.2.1.tar.gz","checksumLink":"https://download.jetbrains.com/python/pycharm-community-2025.2.1.tar.gz.sha256"}}}]}"#;
        let (v, l, s) = parse_release(j).unwrap();
        assert_eq!(v, "2025.2.1");
        assert!(l.ends_with("pycharm-community-2025.2.1.tar.gz"));
        assert!(s.unwrap().ends_with(".sha256"));
        assert!(parse_release(r#"{"PCC":[]}"#).is_none());
    }
}
