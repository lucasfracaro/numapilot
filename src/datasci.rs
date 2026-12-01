//! Data science container: Jupyter's `datascience-notebook` image (JupyterLab, conda/mamba,
//! Python with pandas, scikit-learn, matplotlib, seaborn, statsmodels..., plus R and Julia), a
//! light stand-in for a full Anaconda install. Works on any PC with Podman or Docker; started
//! only by hand from the "Lab and containers" tab or `numapilot datasci up` (`--restart no`).
//!
//! - The user's course folder (default `~/datasci`) is mounted at `/home/jovyan/work`.
//! - The container's home is the `numapilot-datasci-home` volume, and new conda environments go
//!   to `~/.conda/envs` inside it, so `conda create`, `pip install --user` and Jupyter kernels
//!   survive an update; only packages added to the image's base environment are lost.
//! - JupyterLab listens on 127.0.0.1 only, with a token saved in the numapilot config folder.
//!
//! For deep learning on the GPU, numapilot's ROCm lab (same tab) is the right place: this image
//! has no ROCm.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const NAME: &str = "numapilot-datasci";
pub const HOME_VOLUME: &str = "numapilot-datasci-home";
pub const IMAGE: &str = "quay.io/jupyter/datascience-notebook:latest";
pub const PORT: u16 = 8890;
/// Label with the host folder the container was created with (a new folder recreates it).
/// (Renamed when the container needs new options, so older containers are recreated once.)
const DIR_LABEL: &str = "numapilot.datasci.dir";
/// Where this session's Wayland socket is mounted inside the container (see `run_args`).
pub const WL_DIR: &str = "/tmp/numapilot-wayland";
pub const WL_SOCKET: &str = "/tmp/numapilot-wayland/wayland-0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Container not created yet.
    Missing,
    Stopped,
    Running,
    /// No podman/docker.
    NoEngine,
}

#[derive(Debug, Clone)]
pub struct Status {
    pub state: State,
    pub engine: Option<String>,
    /// Folder mounted in the running/stopped container (None = not created).
    pub dir: Option<PathBuf>,
}

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".config"))
        .join("numapilot")
}

fn settings_path() -> PathBuf {
    config_dir().join("datasci.env")
}

fn settings() -> String {
    std::fs::read_to_string(settings_path()).unwrap_or_default()
}

fn setting(key: &str) -> Option<String> {
    crate::labcfg::parse_env(&settings())
        .remove(key)
        .filter(|v| !v.is_empty())
}

fn save_setting(key: &str, value: &str) -> Result<(), String> {
    let mut m = crate::labcfg::parse_env(&settings());
    m.insert(key.into(), value.into());
    let text: String = m.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    std::fs::create_dir_all(config_dir()).map_err(|e| e.to_string())?;
    let p = settings_path();
    std::fs::write(&p, text).map_err(|e| e.to_string())?;
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    Ok(())
}

pub fn default_dir() -> PathBuf {
    crate::labcfg::home().join("datasci")
}

/// Course/notebook folder on the PC (saved by `set_dir`, default `~/datasci`).
pub fn dir() -> PathBuf {
    setting("DIR")
        .map(PathBuf::from)
        .unwrap_or_else(default_dir)
}

/// Saves the folder; `~/` is expanded and relative paths are taken from the home folder.
pub fn set_dir(path: &str) -> Result<PathBuf, String> {
    let p = expand(path.trim(), &crate::labcfg::home());
    if p.as_os_str().is_empty() {
        return Err(crate::i18n::tr("empty folder").into());
    }
    save_setting("DIR", &p.to_string_lossy())?;
    Ok(p)
}

pub fn expand(path: &str, home: &Path) -> PathBuf {
    if path.is_empty() {
        PathBuf::new()
    } else if path == "~" {
        home.to_path_buf()
    } else if let Some(rest) = path.strip_prefix("~/") {
        home.join(rest)
    } else if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        home.join(path)
    }
}

/// Jupyter token (created on first use, kept in ~/.config/numapilot/datasci.env).
pub fn token() -> String {
    if let Some(t) = setting("TOKEN") {
        return t;
    }
    let t = new_token();
    let _ = save_setting("TOKEN", &t);
    t
}

fn new_token() -> String {
    use std::io::Read;
    let mut b = [0u8; 24];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut b);
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn url() -> String {
    format!("http://127.0.0.1:{PORT}/lab?token={}", token())
}

/// Address without the /lab page, for VS Code ("Existing Jupyter Server") or PyCharm.
pub fn server_url() -> String {
    format!("http://127.0.0.1:{PORT}/?token={}", token())
}

/// Arguments of `ENGINE run` that create the container.
pub fn run_args(
    engine: &str,
    dir: &Path,
    token: &str,
    uid: u32,
    gid: u32,
    wayland: Option<&Path>,
) -> Vec<String> {
    let dir = dir.to_string_lossy();
    let mut v: Vec<String> = [
        "run",
        "-d",
        "--name",
        NAME,
        "--restart",
        "no",
        "--label",
        &format!("{DIR_LABEL}={dir}"),
        "-p",
        &format!("127.0.0.1:{PORT}:8888"),
        "-v",
        &format!("{HOME_VOLUME}:/home/jovyan"),
        "-v",
        &format!("{dir}:/home/jovyan/work"),
        "-e",
        &format!("JUPYTER_TOKEN={token}"),
        // New conda environments persist in the home volume.
        "-e",
        "CONDA_ENVS_DIRS=/home/jovyan/.conda/envs",
        "-e",
        "JUPYTER_PORT=8888",
        // Screen for Spyder (X11, also Xwayland on Wayland desktops).
        "-v",
        "/tmp/.X11-unix:/tmp/.X11-unix:ro",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    // Spyder as a native Wayland client: through Xwayland (no shared memory with the host, no
    // GPU) every redraw goes over the X socket and KWin's main thread stalls with it, which
    // freezes the mouse.
    if let Some(w) = wayland {
        v.extend(["-v".into(), wayland_mount(w)]);
    }
    if engine.ends_with("podman") {
        // Rootless Podman: the PC user becomes jovyan (1000:100) inside, so the course folder
        // stays writable on both sides.
        v.extend(["--userns".into(), "keep-id:uid=1000,gid=100".into()]);
    } else if uid != 1000 && uid != 0 {
        // Docker: the image's start script switches jovyan to the PC user's ids.
        v.extend(
            [
                "--user",
                "root",
                "-e",
                &format!("NB_UID={uid}"),
                "-e",
                &format!("NB_GID={gid}"),
                "-e",
                "CHOWN_HOME=yes",
            ]
            .iter()
            .map(|s| s.to_string()),
        );
    }
    if let Some(tz) = timezone() {
        v.extend(["-e".into(), format!("TZ={tz}")]);
    }
    v.push(IMAGE.into());
    v
}

fn timezone() -> Option<String> {
    let t = std::fs::read_link("/etc/localtime").ok()?;
    let t = t.to_string_lossy();
    t.split_once("zoneinfo/").map(|(_, z)| z.to_string())
}

fn quiet(cmd: &mut Command) -> Option<std::process::Output> {
    cmd.stdin(Stdio::null()).output().ok()
}

/// (state, folder label) of the container.
fn inspect(engine: &str) -> (State, Option<PathBuf>) {
    let fmt = format!("{{{{.State.Running}}}}|{{{{index .Config.Labels \"{DIR_LABEL}\"}}}}");
    match quiet(Command::new(engine).args(["inspect", "-f", &fmt, NAME])) {
        Some(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            let (run, dir) = out.trim().split_once('|').unwrap_or((out.trim(), ""));
            let st = if run == "true" {
                State::Running
            } else {
                State::Stopped
            };
            let dir = (!dir.is_empty() && dir != "<no value>").then(|| PathBuf::from(dir));
            (st, dir)
        }
        _ => (State::Missing, None),
    }
}

pub fn status() -> Status {
    let Some(engine) = crate::containers::engine() else {
        return Status {
            state: State::NoEngine,
            engine: None,
            dir: None,
        };
    };
    let (state, dir) = inspect(&engine);
    Status {
        state,
        engine: Some(engine),
        dir,
    }
}

fn run(log: &mut dyn FnMut(&str), cmd: &mut Command) -> Result<(), String> {
    let shown = format!("{:?}", cmd)
        .replace('"', "")
        .replace(&token(), "***");
    log(&format!("$ {shown}"));
    let st = cmd
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("{shown}: {e}"))?;
    if st.success() {
        Ok(())
    } else {
        Err(crate::tf!("failed: {}", "falhou: {}", shown))
    }
}

fn ids() -> (u32, u32) {
    unsafe { (libc::getuid(), libc::getgid()) }
}

/// Creates (or starts) the container. A different folder than the one it was created with
/// recreates it (the home volume, with the conda environments, stays).
pub fn up(log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    let dir = dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let (state, made_with) = inspect(&engine);
    if state != State::Missing && made_with.is_none() {
        log(&crate::i18n::tr(
            "Recreating the container to give Spyder access to the screen (your folder and conda environments are kept)",
        ));
        run(log, Command::new(&engine).args(["rm", "-f", NAME]))?;
    } else if state != State::Missing && made_with.as_deref() != Some(dir.as_path()) {
        log(&crate::tf!(
            "The folder changed to {}: recreating the container (conda environments are kept)",
            "A pasta mudou para {}: recriando o container (os ambientes conda ficam)",
            dir.display()
        ));
        run(log, Command::new(&engine).args(["rm", "-f", NAME]))?;
    } else if state == State::Running {
        log(&format!("JupyterLab: {}", url()));
        return Ok(());
    } else if state == State::Stopped {
        run(log, Command::new(&engine).args(["start", NAME]))?;
        log(&format!("JupyterLab: {}", url()));
        return Ok(());
    }
    log(&crate::i18n::tr(
        "Creating the data science container (downloads about 2 GB the first time)",
    ));
    let (uid, gid) = ids();
    run(
        log,
        Command::new(&engine).args(run_args(
            &engine,
            &dir,
            &token(),
            uid,
            gid,
            wayland_socket().as_deref(),
        )),
    )?;
    log(&crate::tf!(
        "Folder {} = work in JupyterLab",
        "Pasta {} = work no JupyterLab",
        dir.display()
    ));
    log(&format!("JupyterLab: {}", url()));
    // A new container also gets Spyder, next to JupyterLab, unless turned off.
    if spyder_with_container()
        && let Err(e) = spyder_install(&engine, log)
    {
        log(&crate::tf!(
            "Spyder was not installed in the container: {}",
            "O Spyder não foi instalado no container: {}",
            e
        ));
    }
    Ok(())
}

/// System libraries Qt (Spyder) needs on the image's Ubuntu.
pub const QT_LIBS: &str = "libgl1 libegl1 libgl1-mesa-dri libglib2.0-0 libfontconfig1 libdbus-1-3 \
libxkbcommon-x11-0 libxcb-cursor0 libxcb-icccm4 libxcb-keysyms1 libxcb-shape0 libxcb-xinerama0 \
libxcb-randr0 libxcb-render-util0 libxcb-image0 libxcb-xkb1 libnss3 libxcomposite1 libxdamage1 \
libxrandr2 libxtst6 libxkbfile1 fonts-dejavu-core";

fn has_spyder(engine: &str) -> bool {
    quiet(Command::new(engine).args(["exec", NAME, "sh", "-c", "command -v spyder"]))
        .is_some_and(|o| o.status.success())
}

/// Installs Spyder in the container's base environment (and the system libraries Qt needs).
/// Lost when the container is recreated (Update, new folder): `up` and `spyder_open` put it back.
pub fn spyder_install(engine: &str, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    if has_spyder(engine) {
        return Ok(());
    }
    log(&crate::i18n::tr(
        "Installing Spyder in the container (a few minutes, only after creating it)",
    ));
    let apt = format!(
        "apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends {QT_LIBS}"
    );
    // The libraries help Qt find a screen; without them Spyder may still open, so not fatal.
    if let Err(e) = run(
        log,
        Command::new(engine).args(["exec", "-u", "root", NAME, "sh", "-c", &apt]),
    ) {
        log(&e);
    }
    run(
        log,
        Command::new(engine).args([
            "exec",
            NAME,
            "mamba",
            "install",
            "-y",
            "-q",
            "-n",
            "base",
            "-c",
            "conda-forge",
            "spyder",
            "qt-wayland",
        ]),
    )
}

/// Xauthority entries for `display` (":0" → "0"), with the family set to "any host" so the
/// cookie also works inside the container (it has another host name).
pub fn wildcard_xauth(data: &[u8], display: &str) -> Vec<u8> {
    let num = display
        .rsplit(':')
        .next()
        .unwrap_or("0")
        .split('.')
        .next()
        .unwrap_or("0");
    let mut out = Vec::new();
    let mut i = 0;
    let field = |i: &mut usize| -> Option<Vec<u8>> {
        let n = u16::from_be_bytes([*data.get(*i)?, *data.get(*i + 1)?]) as usize;
        let v = data.get(*i + 2..*i + 2 + n)?.to_vec();
        *i += 2 + n;
        Some(v)
    };
    while i + 2 <= data.len() {
        i += 2; // family
        let (Some(addr), Some(number), Some(name), Some(cookie)) =
            (field(&mut i), field(&mut i), field(&mut i), field(&mut i))
        else {
            break;
        };
        if number != num.as_bytes() {
            continue;
        }
        out.extend_from_slice(&0xffffu16.to_be_bytes());
        for f in [&addr, &number, &name, &cookie] {
            out.extend_from_slice(&(f.len() as u16).to_be_bytes());
            out.extend_from_slice(f);
        }
    }
    out
}

/// This session's Wayland socket, if the desktop is Wayland.
pub fn wayland_socket() -> Option<PathBuf> {
    let name = std::env::var_os("WAYLAND_DISPLAY").filter(|n| !n.is_empty())?;
    let name = PathBuf::from(name);
    let path = if name.is_absolute() {
        name
    } else {
        PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join(name)
    };
    use std::os::unix::fs::FileTypeExt;
    std::fs::metadata(&path)
        .ok()
        .filter(|m| m.file_type().is_socket())
        .map(|_| path)
}

/// `-v` value that puts this session's Wayland socket at `WL_SOCKET` in a container.
pub fn wayland_mount(socket: &Path) -> String {
    format!("{}:{WL_SOCKET}:ro", socket.display())
}

/// Environment for a GUI app in a container that has `WL_SOCKET`: native Wayland first, X11
/// (DISPLAY) when the app's toolkit has no Wayland support in that image.
pub const WAYLAND_ENV: &[&str] = &[
    "WAYLAND_DISPLAY=/tmp/numapilot-wayland/wayland-0",
    "XDG_RUNTIME_DIR=/tmp/numapilot-wayland",
    "QT_QPA_PLATFORM=wayland;xcb",
    "GDK_BACKEND=wayland,x11",
    "SDL_VIDEODRIVER=wayland,x11",
    "MOZ_ENABLE_WAYLAND=1",
    "ELECTRON_OZONE_PLATFORM_HINT=auto",
];

/// The container has the Wayland socket and Qt's Wayland plugin (installs the plugin if missing).
fn spyder_wayland(engine: &str, log: &mut dyn FnMut(&str)) -> bool {
    let has = |test: &str| {
        quiet(Command::new(engine).args([
            "exec",
            NAME,
            "test",
            test,
            if test == "-S" { WL_SOCKET } else { WL_PLUGIN },
        ]))
        .is_some_and(|o| o.status.success())
    };
    if !has("-S") {
        return false;
    }
    if !has("-e") {
        log(&crate::i18n::tr(
            "Installing Qt's Wayland support in the container",
        ));
        let _ = run(
            log,
            Command::new(engine).args([
                "exec",
                NAME,
                "mamba",
                "install",
                "-y",
                "-q",
                "-n",
                "base",
                "-c",
                "conda-forge",
                "qt-wayland",
            ]),
        );
    }
    has("-e")
}

/// Qt 5 Wayland platform plugin from conda-forge's `qt-wayland`.
const WL_PLUGIN: &str = "/opt/conda/plugins/platforms/libqwayland-generic.so";

/// Copies this session's X11 cookie into the container (path inside it), if there is one.
fn share_xauth(engine: &str, display: &str) -> Option<&'static str> {
    share_xauth_into(engine, NAME, display)
}

/// Same for any container.
pub fn share_xauth_into(engine: &str, container: &str, display: &str) -> Option<&'static str> {
    const INSIDE: &str = "/tmp/.numapilot-xauth";
    let src = std::env::var_os("XAUTHORITY")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".Xauthority"));
    let data = std::fs::read(src).ok()?;
    let cookie = wildcard_xauth(&data, display);
    if cookie.is_empty() {
        return None;
    }
    let tmp = std::env::temp_dir().join(format!("numapilot-xauth-{}", std::process::id()));
    std::fs::write(&tmp, cookie).ok()?;
    let ok = quiet(
        Command::new(engine)
            .arg("cp")
            .arg(&tmp)
            .arg(format!("{container}:{INSIDE}")),
    )
    .is_some_and(|o| o.status.success());
    let _ = std::fs::remove_file(&tmp);
    if !ok {
        return None;
    }
    let _ = quiet(
        Command::new(engine).args(["exec", "-u", "root", container, "chmod", "0644", INSIDE]),
    );
    Some(INSIDE)
}

/// Spyder is open inside the container.
pub fn spyder_running() -> bool {
    let Some(engine) = crate::containers::engine() else {
        return false;
    };
    quiet(Command::new(engine).args(["exec", NAME, "pgrep", "-f", "bin/spyder"]))
        .is_some_and(|o| o.status.success())
}

/// Opens Spyder from the container on this screen, in the course folder (turns the container on
/// and installs Spyder first when needed).
pub fn spyder_open(log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    up(log)?;
    spyder_install(&engine, log)?;
    let display = std::env::var("DISPLAY")
        .ok()
        .filter(|d| !d.is_empty())
        .ok_or(crate::i18n::tr(
            "no X11 screen (DISPLAY): Spyder needs a desktop session with X11 or Xwayland",
        ))?;
    // Wayland first (KWin no longer waits on Xwayland), X11 if that fails.
    let qpa = if spyder_wayland(&engine, log) {
        "wayland;xcb"
    } else {
        "xcb"
    };
    let mut c = Command::new(&engine);
    c.args(["exec", "-d", "-w", "/home/jovyan/work"])
        .args(["-e", &format!("DISPLAY={display}")])
        .args(["-e", &format!("QT_QPA_PLATFORM={qpa}")]);
    if qpa != "xcb" {
        c.args(["-e", &format!("WAYLAND_DISPLAY={WL_SOCKET}")])
            .args(["-e", &format!("XDG_RUNTIME_DIR={WL_DIR}")]);
    }
    c.args(["-e", "QTWEBENGINE_CHROMIUM_FLAGS=--disable-gpu"])
        .args(["-e", "QTWEBENGINE_DISABLE_SANDBOX=1"]);
    if let Some(x) = share_xauth(&engine, &display) {
        c.args(["-e", &format!("XAUTHORITY={x}")]);
    }
    c.args([NAME, "spyder", "--new-instance"]);
    run(log, &mut c)?;
    log(&crate::i18n::tr(
        "Spyder is opening (from the data science container)",
    ));
    Ok(())
}

/// Install Spyder in a newly created container (default yes).
pub fn spyder_with_container() -> bool {
    setting("SPYDER").is_none_or(|v| v.trim() != "0")
}

pub fn set_spyder_with_container(on: bool) -> Result<(), String> {
    save_setting("SPYDER", if on { "1" } else { "0" })
}

pub fn down(log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    if inspect(&engine).0 == State::Running {
        run(log, Command::new(&engine).args(["stop", NAME]))?;
    }
    Ok(())
}

/// New image, then recreates the container (the folder and the home volume stay).
pub fn update(log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    run(log, Command::new(&engine).args(["pull", IMAGE]))?;
    if inspect(&engine).0 != State::Missing {
        run(log, Command::new(&engine).args(["rm", "-f", NAME]))?;
    }
    up(log)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_the_folder() {
        let h = Path::new("/home/lucas");
        assert_eq!(expand("~/mba", h), PathBuf::from("/home/lucas/mba"));
        assert_eq!(expand("~", h), PathBuf::from("/home/lucas"));
        assert_eq!(expand("mba", h), PathBuf::from("/home/lucas/mba"));
        assert_eq!(expand("/data/mba", h), PathBuf::from("/data/mba"));
        assert_eq!(expand("", h), PathBuf::new());
    }

    #[test]
    fn run_args_local_only_no_restart_and_folder_mounted() {
        let a = run_args(
            "podman",
            Path::new("/home/lucas/mba"),
            "tok",
            1000,
            1000,
            None,
        );
        let s = a.join(" ");
        assert!(s.contains("--restart no"));
        assert!(s.contains("-p 127.0.0.1:8890:8888"));
        assert!(s.contains("-v /home/lucas/mba:/home/jovyan/work"));
        assert!(s.contains("-v numapilot-datasci-home:/home/jovyan"));
        assert!(s.contains("JUPYTER_TOKEN=tok"));
        assert!(s.contains("--userns keep-id:uid=1000,gid=100"));
        assert!(s.contains("numapilot.datasci.dir=/home/lucas/mba"));
        assert!(!s.contains("wayland"));
        assert!(s.contains("-v /tmp/.X11-unix:/tmp/.X11-unix:ro"));
        assert_eq!(a.last().map(String::as_str), Some(IMAGE));
        let w = Path::new("/run/user/1000/wayland-1");
        let s = run_args("podman", Path::new("/x"), "t", 1000, 1000, Some(w)).join(" ");
        assert!(s.contains("-v /run/user/1000/wayland-1:/tmp/numapilot-wayland/wayland-0:ro"));
    }

    #[test]
    fn xauth_cookie_for_the_display_becomes_wildcard() {
        let entry = |fam: u16, num: &str| {
            let mut v = fam.to_be_bytes().to_vec();
            for f in [
                &b"host"[..],
                num.as_bytes(),
                b"MIT-MAGIC-COOKIE-1",
                &[1, 2, 3],
            ] {
                v.extend_from_slice(&(f.len() as u16).to_be_bytes());
                v.extend_from_slice(f);
            }
            v
        };
        let data = [entry(256, "0"), entry(256, "1")].concat();
        let out = wildcard_xauth(&data, ":1");
        assert_eq!(out, {
            let mut e = entry(256, "1");
            e[0] = 0xff;
            e[1] = 0xff;
            e
        });
        assert!(wildcard_xauth(&data, ":5").is_empty());
        assert!(wildcard_xauth(&[0, 1, 0], ":0").is_empty());
    }

    #[test]
    fn wayland_env_points_at_the_mounted_socket() {
        assert!(WAYLAND_ENV.contains(&format!("WAYLAND_DISPLAY={WL_SOCKET}").as_str()));
        assert!(WAYLAND_ENV.contains(&format!("XDG_RUNTIME_DIR={WL_DIR}").as_str()));
        assert!(WL_SOCKET.starts_with(WL_DIR));
    }

    #[test]
    fn docker_maps_other_user_ids() {
        let d = Path::new("/x");
        let s = run_args("docker", d, "t", 1001, 1001, None).join(" ");
        assert!(s.contains("--user root") && s.contains("NB_UID=1001"));
        assert!(!s.contains("--userns"));
        let s = run_args("docker", d, "t", 1000, 1000, None).join(" ");
        assert!(!s.contains("NB_UID") && !s.contains("--userns"));
    }
}
