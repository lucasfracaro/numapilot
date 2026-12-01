//! Data science environment on the PC itself (conda environment `ds`), for courses that use
//! Spyder like Anaconda's: Python with Spyder and the same libraries as the data science
//! container, from conda-forge, plus a "Spyder (ds)" shortcut in the application menu that opens
//! in the course folder (`datasci::dir()`).
//!
//! Uses micromamba, mamba or conda when present (in that order); otherwise downloads the
//! official static micromamba to `~/.local/bin` (no sudo). With micromamba the environments live
//! in `~/.local/share/mamba`. The environment is described by `ENV_YML`, which
//! `numapilot datasci env-file` prints, so the same environment can be made on any PC.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const ENV: &str = "ds";
/// Official static build (the URL mamba's own installer uses).
const MICROMAMBA_URL: &str =
    "https://github.com/mamba-org/micromamba-releases/releases/latest/download/micromamba-linux-64";
const DESKTOP: &str = "numapilot-spyder-ds.desktop";

/// Conda environment file (conda-forge only: no Anaconda channel licence).
pub const ENV_YML: &str = "\
# Data science environment made by numapilot (numapilot datasci pc-spyder).
# On any PC: micromamba create -n ds -f this-file.yml   (or mamba/conda env create)
name: ds
channels:
  - conda-forge
dependencies:
  - python=3.12
  - spyder
  - ipykernel
  - jupyterlab
  - numpy
  - pandas
  - scipy
  - scikit-learn
  - statsmodels
  - matplotlib
  - seaborn
  - plotly
  - openpyxl
  - xlrd
  - pyarrow
  - requests
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Micromamba,
    Mamba,
    Conda,
}

#[derive(Debug, Clone)]
pub struct Manager {
    pub kind: Kind,
    pub bin: PathBuf,
}

fn home() -> PathBuf {
    crate::labcfg::home()
}

fn local_micromamba() -> PathBuf {
    home().join(".local/bin/micromamba")
}

/// Root prefix for micromamba (its default since 2.0, written explicitly so every PC agrees).
pub fn mamba_root() -> PathBuf {
    std::env::var_os("MAMBA_ROOT_PREFIX")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/share/mamba"))
}

fn in_path(bin: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|p| {
        std::env::split_paths(&p)
            .map(|d| d.join(bin))
            .find(|f| f.is_file())
    })
}

pub fn manager() -> Option<Manager> {
    let mm = in_path("micromamba").or_else(|| {
        let l = local_micromamba();
        l.is_file().then_some(l)
    });
    if let Some(bin) = mm {
        return Some(Manager {
            kind: Kind::Micromamba,
            bin,
        });
    }
    if let Some(bin) = in_path("mamba") {
        return Some(Manager {
            kind: Kind::Mamba,
            bin,
        });
    }
    in_path("conda").map(|bin| Manager {
        kind: Kind::Conda,
        bin,
    })
}

impl Manager {
    /// `run -n ds` prefix for this manager.
    pub fn run_prefix(&self) -> Vec<String> {
        let mut v = vec![self.bin.to_string_lossy().into_owned(), "run".into()];
        if self.kind == Kind::Micromamba {
            v.extend(["-r".into(), mamba_root().to_string_lossy().into_owned()]);
        }
        v.extend(["-n".into(), ENV.into()]);
        v
    }

    /// Arguments that create (`exists` = false) or update the environment from `file`.
    pub fn apply_args(&self, exists: bool, file: &Path) -> Vec<String> {
        let f = file.to_string_lossy().into_owned();
        match self.kind {
            Kind::Micromamba => {
                let verb = if exists { "install" } else { "create" };
                vec![
                    verb.into(),
                    "-y".into(),
                    "-r".into(),
                    mamba_root().to_string_lossy().into_owned(),
                    "-n".into(),
                    ENV.into(),
                    "-f".into(),
                    f,
                ]
            }
            Kind::Mamba | Kind::Conda => {
                let verb = if exists { "update" } else { "create" };
                vec![
                    "env".into(),
                    verb.into(),
                    "-y".into(),
                    "-n".into(),
                    ENV.into(),
                    "-f".into(),
                    f,
                ]
            }
        }
    }
}

fn quiet(cmd: &mut Command) -> Option<std::process::Output> {
    cmd.stdin(Stdio::null()).output().ok()
}

fn run_in_env(m: &Manager, args: &[&str]) -> Option<std::process::Output> {
    let p = m.run_prefix();
    quiet(Command::new(&p[0]).args(&p[1..]).args(args))
}

/// Prefix (folder) of the `ds` environment, if it exists.
pub fn env_prefix(m: &Manager) -> Option<PathBuf> {
    let o = run_in_env(m, &["python", "-c", "import sys; print(sys.prefix)"])?;
    if !o.status.success() {
        return None;
    }
    let p = PathBuf::from(String::from_utf8_lossy(&o.stdout).trim());
    p.is_dir().then_some(p)
}

/// Spyder is installed in the `ds` environment.
pub fn spyder_ready(m: &Manager) -> bool {
    env_prefix(m).is_some_and(|p| p.join("bin/spyder").is_file())
}

#[derive(Debug, Clone)]
pub struct Status {
    pub manager: Option<Manager>,
    pub env: Option<PathBuf>,
    pub spyder: bool,
    pub shortcut: bool,
}

pub fn status() -> Status {
    let manager = manager();
    let env = manager.as_ref().and_then(env_prefix);
    let spyder = env.as_ref().is_some_and(|p| p.join("bin/spyder").is_file());
    Status {
        manager,
        env,
        spyder,
        shortcut: desktop_path().is_file(),
    }
}

fn run(log: &mut dyn FnMut(&str), cmd: &mut Command) -> Result<(), String> {
    let shown = format!("{:?}", cmd).replace('"', "");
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

/// Downloads the official static micromamba to ~/.local/bin.
fn install_micromamba(log: &mut dyn FnMut(&str)) -> Result<Manager, String> {
    log(&crate::i18n::tr(
        "No micromamba, mamba or conda: downloading micromamba to ~/.local/bin",
    ));
    let bin_dir = home().join(".local/bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let part = bin_dir.join(".micromamba.part");
    let r = run(
        log,
        Command::new("curl")
            .args(["-fSL", "--retry", "3", "-o"])
            .arg(&part)
            .arg(MICROMAMBA_URL),
    );
    if let Err(e) = r {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&part, std::fs::Permissions::from_mode(0o755))
        .and_then(|()| std::fs::rename(&part, local_micromamba()))
        .map_err(|e| e.to_string())?;
    Ok(Manager {
        kind: Kind::Micromamba,
        bin: local_micromamba(),
    })
}

pub fn env_file_path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".config"))
        .join("numapilot/datasci-env.yml")
}

/// Environment file in use: the user's copy if they edited it, else numapilot's.
fn write_env_file() -> Result<PathBuf, String> {
    let p = env_file_path();
    if !p.is_file() {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, ENV_YML).map_err(|e| e.to_string())?;
    }
    Ok(p)
}

fn desktop_path() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/share"))
        .join("applications")
        .join(DESKTOP)
}

/// Quotes one argument for a .desktop Exec line.
fn exec_quote(s: &str) -> String {
    if s.chars()
        .all(|c| c.is_ascii_alphanumeric() || "/._-+=:,@".contains(c))
    {
        s.into()
    } else {
        let e = s
            .replace('\\', "\\\\\\\\")
            .replace('"', "\\\\\"")
            .replace('`', "\\\\`")
            .replace('$', "\\\\$");
        format!("\"{e}\"")
    }
}

pub fn desktop_entry(m: &Manager, workdir: &Path, icon: &str) -> String {
    let mut argv = m.run_prefix();
    argv.extend([
        "spyder".into(),
        "-w".into(),
        workdir.to_string_lossy().into_owned(),
    ]);
    let exec: Vec<String> = argv.iter().map(|a| exec_quote(a)).collect();
    format!(
        "[Desktop Entry]\nType=Application\nName=Spyder (ds)\nComment=Python IDE for data science (numapilot environment ds)\nExec={}\nIcon={icon}\nTerminal=false\nCategories=Development;Science;IDE;\nStartupWMClass=Spyder\nX-Numapilot-Datasci=true\n",
        exec.join(" ")
    )
}

/// Spyder's icon inside the environment (falls back to a theme icon).
fn find_icon(prefix: &Path) -> String {
    for rel in [
        "share/icons/spyder.png",
        "share/icons/hicolor/scalable/apps/spyder.svg",
        "share/pixmaps/spyder.png",
        "Menu/spyder.png",
    ] {
        let p = prefix.join(rel);
        if p.is_file() {
            return p.to_string_lossy().into_owned();
        }
    }
    let sp = prefix.join("lib");
    if let Ok(rd) = std::fs::read_dir(&sp) {
        for e in rd.flatten() {
            let p = e.path().join("site-packages/spyder/images/spyder.svg");
            if p.is_file() {
                return p.to_string_lossy().into_owned();
            }
        }
    }
    "applications-science".into()
}

pub fn write_shortcut(m: &Manager, prefix: &Path) -> Result<PathBuf, String> {
    let p = desktop_path();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let dir = crate::datasci::dir();
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(&p, desktop_entry(m, &dir, &find_icon(prefix))).map_err(|e| e.to_string())?;
    let _ = quiet(Command::new("update-desktop-database").arg(p.parent().unwrap_or(&p)));
    Ok(p)
}

/// conda-forge's libdrm is older than the one the system's Mesa was built against, so Qt
/// (Spyder, with QtWebEngine) fails to load the GLX driver ("undefined symbol
/// amdgpu_va_manager_query_sw_info") and aborts. These activation hooks preload the system's
/// libdrm whenever the environment is active (`run`, the menu shortcut, `conda activate`).
const DRM_ACTIVATE: &str = r#"# Made by numapilot: use the system's libdrm (the environment's is older than Mesa's).
for _np_d in /usr/lib/x86_64-linux-gnu /usr/lib64 /usr/lib; do
  if [ -e "$_np_d/libdrm_amdgpu.so.1" ] && [ -e "$_np_d/libdrm.so.2" ]; then
    export NUMAPILOT_LD_PRELOAD_BACKUP="${LD_PRELOAD:-}"
    export LD_PRELOAD="$_np_d/libdrm.so.2 $_np_d/libdrm_amdgpu.so.1${LD_PRELOAD:+ $LD_PRELOAD}"
    break
  fi
done
unset _np_d
"#;
const DRM_DEACTIVATE: &str = r#"# Made by numapilot (see activate.d/numapilot-system-libdrm.sh).
if [ -n "${NUMAPILOT_LD_PRELOAD_BACKUP+x}" ]; then
  if [ -n "$NUMAPILOT_LD_PRELOAD_BACKUP" ]; then
    export LD_PRELOAD="$NUMAPILOT_LD_PRELOAD_BACKUP"
  else
    unset LD_PRELOAD
  fi
  unset NUMAPILOT_LD_PRELOAD_BACKUP
fi
"#;
const DRM_HOOK: &str = "numapilot-system-libdrm.sh";

/// Writes the libdrm activation hooks into the environment (idempotent).
pub fn write_drm_hooks(prefix: &Path) -> Result<(), String> {
    for (dir, text) in [
        ("activate.d", DRM_ACTIVATE),
        ("deactivate.d", DRM_DEACTIVATE),
    ] {
        let d = prefix.join("etc/conda").join(dir);
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        let f = d.join(DRM_HOOK);
        if std::fs::read_to_string(&f).ok().as_deref() != Some(text) {
            std::fs::write(&f, text).map_err(|e| format!("{}: {e}", f.display()))?;
        }
    }
    Ok(())
}

/// Creates or updates the `ds` environment with Spyder and writes the menu shortcut.
pub fn setup(log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let m = match manager() {
        Some(m) => m,
        None => install_micromamba(log)?,
    };
    let file = write_env_file()?;
    let exists = env_prefix(&m).is_some();
    log(&if exists {
        crate::tf!(
            "Updating the {} environment (Spyder and the data libraries)",
            "Atualizando o ambiente {} (Spyder e as bibliotecas de dados)",
            ENV
        )
    } else {
        crate::tf!(
            "Creating the {} environment with Spyder (downloads about 1 GB the first time)",
            "Criando o ambiente {} com o Spyder (baixa cerca de 1 GB na primeira vez)",
            ENV
        )
    });
    run(log, Command::new(&m.bin).args(m.apply_args(exists, &file)))?;
    let prefix = env_prefix(&m).ok_or(crate::i18n::tr("the environment was not created"))?;
    write_drm_hooks(&prefix)?;
    let sc = write_shortcut(&m, &prefix)?;
    log(&crate::tf!(
        "Spyder ready: \"Spyder (ds)\" in the application menu ({}), opens in {}",
        "Spyder pronto: \"Spyder (ds)\" no menu de aplicativos ({}), abre em {}",
        sc.display(),
        crate::datasci::dir().display()
    ));
    Ok(())
}

/// Opens Spyder from the environment (detached).
pub fn open() -> Result<(), String> {
    let m = manager().ok_or(crate::i18n::tr("Spyder is not prepared yet"))?;
    let prefix = env_prefix(&m)
        .filter(|p| p.join("bin/spyder").is_file())
        .ok_or(crate::i18n::tr("Spyder is not prepared yet"))?;
    // Environments made before the hooks existed get them here.
    let _ = write_drm_hooks(&prefix);
    let p = m.run_prefix();
    Command::new(&p[0])
        .args(&p[1..])
        .args(["spyder", "-w"])
        .arg(crate::datasci::dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mm() -> Manager {
        Manager {
            kind: Kind::Micromamba,
            bin: "/usr/bin/micromamba".into(),
        }
    }

    #[test]
    fn drm_hooks_are_written_once_and_restore_ld_preload() {
        let d = std::env::temp_dir().join(format!("np-drm-{}", std::process::id()));
        write_drm_hooks(&d).unwrap();
        write_drm_hooks(&d).unwrap();
        let a = std::fs::read_to_string(d.join("etc/conda/activate.d").join(DRM_HOOK)).unwrap();
        assert!(a.contains("libdrm_amdgpu.so.1"));
        let out = Command::new("sh")
            .arg("-c")
            .arg(format!(
                "LD_PRELOAD=keep; . '{0}/etc/conda/activate.d/{1}'; . '{0}/etc/conda/deactivate.d/{1}'; echo \"$LD_PRELOAD\"",
                d.display(),
                DRM_HOOK
            ))
            .output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "keep");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn env_file_has_spyder_and_only_conda_forge() {
        assert!(ENV_YML.contains("name: ds"));
        assert!(ENV_YML.contains("  - spyder\n"));
        assert!(ENV_YML.contains("  - conda-forge\n"));
        assert!(!ENV_YML.contains("defaults"));
    }

    #[test]
    fn create_then_update_args() {
        let f = Path::new("/c/env.yml");
        let c = mm().apply_args(false, f).join(" ");
        assert!(c.starts_with("create -y -r ") && c.ends_with("-n ds -f /c/env.yml"));
        assert!(mm().apply_args(true, f)[0] == "install");
        let conda = Manager {
            kind: Kind::Conda,
            bin: "/opt/conda/bin/conda".into(),
        };
        assert_eq!(
            conda.apply_args(true, f).join(" "),
            "env update -y -n ds -f /c/env.yml"
        );
    }

    #[test]
    fn shortcut_runs_spyder_in_the_course_folder() {
        let d = desktop_entry(&mm(), Path::new("/home/lucas/MBA aulas"), "spyder");
        assert!(d.contains("Exec=/usr/bin/micromamba run -r "));
        assert!(d.contains(" -n ds spyder -w \"/home/lucas/MBA aulas\"\n"));
        assert!(d.contains("Name=Spyder (ds)"));
    }
}
