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
const DIR_LABEL: &str = "numapilot.datasci.dir";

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
pub fn run_args(engine: &str, dir: &Path, token: &str, uid: u32, gid: u32) -> Vec<String> {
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
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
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
    if state != State::Missing && made_with.as_deref() != Some(dir.as_path()) {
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
        Command::new(&engine).args(run_args(&engine, &dir, &token(), uid, gid)),
    )?;
    log(&crate::tf!(
        "Folder {} = work in JupyterLab",
        "Pasta {} = work no JupyterLab",
        dir.display()
    ));
    log(&format!("JupyterLab: {}", url()));
    // A new container also prepares Spyder on the PC (environment `ds`) unless turned off.
    if spyder_with_container()
        && !crate::dsenv::manager().is_some_and(|m| crate::dsenv::spyder_ready(&m))
        && let Err(e) = crate::dsenv::setup(log)
    {
        log(&crate::tf!(
            "Spyder was not prepared: {}",
            "O Spyder não foi preparado: {}",
            e
        ));
    }
    Ok(())
}

/// Prepare Spyder (environment `ds` on the PC) when the container is created (default yes).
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
        let a = run_args("podman", Path::new("/home/lucas/mba"), "tok", 1000, 1000);
        let s = a.join(" ");
        assert!(s.contains("--restart no"));
        assert!(s.contains("-p 127.0.0.1:8890:8888"));
        assert!(s.contains("-v /home/lucas/mba:/home/jovyan/work"));
        assert!(s.contains("-v numapilot-datasci-home:/home/jovyan"));
        assert!(s.contains("JUPYTER_TOKEN=tok"));
        assert!(s.contains("--userns keep-id:uid=1000,gid=100"));
        assert!(s.contains("numapilot.datasci.dir=/home/lucas/mba"));
        assert_eq!(a.last().map(String::as_str), Some(IMAGE));
    }

    #[test]
    fn docker_maps_other_user_ids() {
        let d = Path::new("/x");
        let s = run_args("docker", d, "t", 1001, 1001).join(" ");
        assert!(s.contains("--user root") && s.contains("NB_UID=1001"));
        assert!(!s.contains("--userns"));
        let s = run_args("docker", d, "t", 1000, 1000).join(" ");
        assert!(!s.contains("NB_UID") && !s.contains("--userns"));
    }
}
