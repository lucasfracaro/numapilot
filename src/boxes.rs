//! New containers from ready-made templates (the "New container" wizard of the Lab tab and
//! `numapilot box`). Each template is an official image with sensible options: the web page only
//! on 127.0.0.1, a folder of the PC shared with it, files kept in a volume, `--restart no`.
//!
//! What the wizard made is described by labels on the container (`numapilot.app.*`), which the
//! menu shortcuts read: web tools open their page, the others a terminal. Distrobox boxes are
//! made with `distrobox create` and opened with `distrobox enter`.

use std::path::Path;
use std::process::{Command, Stdio};

pub const LABEL: &str = "numapilot.app";
pub const LABEL_KIND: &str = "numapilot.app.kind";
pub const LABEL_URL: &str = "numapilot.app.url";
pub const LABEL_TEMPLATE: &str = "numapilot.app.template";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Has a web page (opened in its own window).
    Web,
    /// A service without a page (database...): opened as a terminal.
    Service,
    /// Distrobox: a Linux system that shares the home folder and the screen.
    Box,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::Web => "web",
            Kind::Service => "service",
            Kind::Box => "box",
        }
    }

    pub fn from_id(s: &str) -> Option<Kind> {
        match s {
            "web" => Some(Kind::Web),
            "service" => Some(Kind::Service),
            "box" => Some(Kind::Box),
            _ => None,
        }
    }
}

/// How the template's user maps to the PC user (so the shared folder stays writable).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum User {
    /// Jupyter images: jovyan 1000:100.
    Jovyan,
    /// code-server: coder 1000:1000.
    Coder,
    /// Runs as root inside (fine for its own volume).
    Root,
}

#[derive(Debug, Clone, Copy)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    /// Name of its menu shortcut (the nickname goes after it, between parentheses).
    pub short: &'static str,
    pub short_pt: &'static str,
    pub about: &'static str,
    pub image: &'static str,
    pub kind: Kind,
    /// Port of the page/service inside the container.
    pub port: u16,
    /// Page path ("/lab").
    pub path: &'static str,
    /// Where the shared folder appears inside ("" = no folder).
    pub folder_at: &'static str,
    /// Volume for the tool's own data (mount point; "" = none).
    pub data_at: &'static str,
    pub user: User,
    /// Default host port (the next free one is used).
    pub host_port: u16,
}

/// Templates offered by the wizard (texts in English; Portuguese in i18n_pt.rs).
pub const TEMPLATES: &[Template] = &[
    Template {
        id: "jupyter",
        short: "JupyterLab",
        short_pt: "JupyterLab",
        name: "JupyterLab (Python)",
        about: "Notebooks with Python, pandas, matplotlib and conda: a clean start for studies and small projects.",
        image: "quay.io/jupyter/scipy-notebook:latest",
        kind: Kind::Web,
        port: 8888,
        path: "/lab",
        folder_at: "/home/jovyan/work",
        data_at: "/home/jovyan",
        user: User::Jovyan,
        host_port: 8891,
    },
    Template {
        id: "jupyter-r",
        short: "JupyterLab R",
        short_pt: "JupyterLab R",
        name: "JupyterLab with R",
        about: "Notebooks in R with the tidyverse (statistics, charts), plus Python.",
        image: "quay.io/jupyter/r-notebook:latest",
        kind: Kind::Web,
        port: 8888,
        path: "/lab",
        folder_at: "/home/jovyan/work",
        data_at: "/home/jovyan",
        user: User::Jovyan,
        host_port: 8892,
    },
    Template {
        id: "pytorch-cpu",
        short: "JupyterLab PyTorch",
        short_pt: "JupyterLab PyTorch",
        name: "JupyterLab with PyTorch (CPU)",
        about: "Machine learning notebooks with PyTorch on the processor (for the GPU, use the GPU lab).",
        image: "quay.io/jupyter/pytorch-notebook:latest",
        kind: Kind::Web,
        port: 8888,
        path: "/lab",
        folder_at: "/home/jovyan/work",
        data_at: "/home/jovyan",
        user: User::Jovyan,
        host_port: 8893,
    },
    Template {
        id: "code-server",
        short: "VS Code",
        short_pt: "VS Code",
        name: "VS Code in the browser",
        about: "A VS Code of its own in the browser, with the chosen folder open.",
        image: "docker.io/codercom/code-server:latest",
        kind: Kind::Web,
        port: 8080,
        path: "/",
        folder_at: "/home/coder/project",
        data_at: "/home/coder",
        user: User::Coder,
        host_port: 8450,
    },
    Template {
        id: "open-webui",
        short: "Open WebUI",
        short_pt: "Open WebUI",
        name: "Open WebUI (chat for the AI server)",
        about: "A ChatGPT-style chat page (history, documents) for the models of the AI server (llama.cpp).",
        image: "ghcr.io/open-webui/open-webui:main",
        kind: Kind::Web,
        port: 8080,
        path: "/",
        folder_at: "",
        data_at: "/app/backend/data",
        user: User::Root,
        host_port: 3000,
    },
    Template {
        id: "postgres",
        short: "PostgreSQL (psql)",
        short_pt: "PostgreSQL (psql)",
        name: "PostgreSQL database",
        about: "A SQL database for classes and projects; the shortcut opens psql. Python connects at localhost with the password shown.",
        image: "docker.io/library/postgres:17",
        kind: Kind::Service,
        port: 5432,
        path: "",
        folder_at: "",
        data_at: "/var/lib/postgresql/data",
        user: User::Root,
        host_port: 5432,
    },
    Template {
        id: "ubuntu",
        short: "Ubuntu terminal",
        short_pt: "Terminal Ubuntu",
        name: "Ubuntu box (distrobox)",
        about: "An Ubuntu that shares your home folder and screen: install programs with apt and open them from the menu.",
        image: "docker.io/library/ubuntu:24.04",
        kind: Kind::Box,
        port: 0,
        path: "",
        folder_at: "",
        data_at: "",
        user: User::Root,
        host_port: 0,
    },
    Template {
        id: "fedora",
        short: "Fedora terminal",
        short_pt: "Terminal Fedora",
        name: "Fedora box (distrobox)",
        about: "A Fedora that shares your home folder and screen: install programs with dnf.",
        image: "registry.fedoraproject.org/fedora-toolbox:latest",
        kind: Kind::Box,
        port: 0,
        path: "",
        folder_at: "",
        data_at: "",
        user: User::Root,
        host_port: 0,
    },
];

pub fn template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id)
}

/// Container names: letters, digits, '.', '_' and '-', starting with a letter or digit.
pub fn valid_name(n: &str) -> bool {
    !n.is_empty()
        && n.len() <= 63
        && n.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// Suggested name from a nickname ("Aulas de R" → "aulas-de-r").
pub fn suggest_name(nick: &str, t: &Template) -> String {
    let s = crate::launchers::slug(nick);
    if valid_name(&s) {
        s
    } else {
        format!("np-{}", t.id)
    }
}

/// Port free on 127.0.0.1, starting at `from`.
pub fn free_port(from: u16) -> u16 {
    (from..from.saturating_add(200))
        .find(|p| std::net::TcpListener::bind(("127.0.0.1", *p)).is_ok())
        .unwrap_or(from)
}

/// What the user chose in the wizard.
#[derive(Debug, Clone)]
pub struct Plan {
    pub template: &'static Template,
    pub name: String,
    pub folder: Option<String>,
    pub host_port: u16,
    /// Password/token for the page or the database.
    pub secret: String,
    /// AI server port (Open WebUI connects to it).
    pub llm_port: String,
}

impl Plan {
    pub fn url(&self) -> String {
        let t = self.template;
        match (t.id, t.kind) {
            ("jupyter" | "jupyter-r" | "pytorch-cpu", _) => format!(
                "http://127.0.0.1:{}{}?token={}",
                self.host_port, t.path, self.secret
            ),
            (_, Kind::Web) => format!("http://127.0.0.1:{}{}", self.host_port, t.path),
            (_, Kind::Service) => format!("127.0.0.1:{}", self.host_port),
            (_, Kind::Box) => String::new(),
        }
    }

    pub fn volume(&self) -> String {
        format!("numapilot-{}-data", self.name)
    }

    /// Command that creates it (`ENGINE ...` or `distrobox ...`).
    pub fn argv(&self, engine: &str, uid: u32, gid: u32) -> Vec<String> {
        let t = self.template;
        let s = |x: &str| x.to_string();
        let labels = vec![
            s("--label"),
            format!("{LABEL}=1"),
            s("--label"),
            format!("{LABEL_KIND}={}", t.kind.id()),
            s("--label"),
            format!("{LABEL_URL}={}", self.url()),
            s("--label"),
            format!("{LABEL_TEMPLATE}={}", t.id),
        ];
        if t.kind == Kind::Box {
            let a = vec![
                s("distrobox"),
                s("create"),
                s("--yes"),
                s("--name"),
                self.name.clone(),
                s("--image"),
                s(t.image),
                s("--additional-flags"),
                labels.join(" "),
            ];
            return a;
        }
        let mut a = vec![
            s(engine),
            s("run"),
            s("-d"),
            s("--name"),
            self.name.clone(),
            s("--restart"),
            s("no"),
            s("-p"),
            format!("127.0.0.1:{}:{}", self.host_port, t.port),
        ];
        a.extend(labels);
        if !t.data_at.is_empty() {
            a.extend([s("-v"), format!("{}:{}", self.volume(), t.data_at)]);
        }
        if let Some(f) = &self.folder
            && !t.folder_at.is_empty()
        {
            a.extend([s("-v"), format!("{f}:{}", t.folder_at)]);
        }
        // Screen (X11/Xwayland) for desktop apps opened from the container (Tools window).
        if t.user != User::Root {
            a.extend([s("-v"), s("/tmp/.X11-unix:/tmp/.X11-unix:ro")]);
            // Native Wayland for its apps (Xwayland stays the fallback).
            if let Some(w) = crate::datasci::wayland_socket() {
                a.extend([s("-v"), crate::datasci::wayland_mount(&w)]);
            }
        }
        let podman = engine.ends_with("podman");
        match t.user {
            User::Jovyan => {
                a.extend([s("-e"), format!("JUPYTER_TOKEN={}", self.secret)]);
                if podman {
                    a.extend([s("--userns"), s("keep-id:uid=1000,gid=100")]);
                } else if uid != 1000 && uid != 0 {
                    a.extend([
                        s("--user"),
                        s("root"),
                        s("-e"),
                        format!("NB_UID={uid}"),
                        s("-e"),
                        format!("NB_GID={gid}"),
                        s("-e"),
                        s("CHOWN_HOME=yes"),
                    ]);
                }
            }
            User::Coder => {
                a.extend([s("-e"), format!("PASSWORD={}", self.secret)]);
                if podman {
                    a.extend([s("--userns"), s("keep-id:uid=1000,gid=1000")]);
                } else if uid != 0 {
                    a.extend([s("--user"), format!("{uid}:{gid}")]);
                }
            }
            User::Root => {}
        }
        match t.id {
            "open-webui" => {
                let host = if podman {
                    "host.containers.internal"
                } else {
                    a.extend([s("--add-host"), s("host.docker.internal:host-gateway")]);
                    "host.docker.internal"
                };
                a.extend([
                    s("-e"),
                    format!("OPENAI_API_BASE_URL=http://{host}:{}/v1", self.llm_port),
                    s("-e"),
                    s("OPENAI_API_KEY=none"),
                    s("-e"),
                    s("ENABLE_OLLAMA_API=false"),
                    s("-e"),
                    s("WEBUI_AUTH=false"),
                ]);
            }
            "postgres" => {
                a.extend([s("-e"), format!("POSTGRES_PASSWORD={}", self.secret)]);
            }
            _ => {}
        }
        a.push(s(t.image));
        a
    }
}

pub fn new_secret() -> String {
    use std::io::Read;
    let mut b = [0u8; 12];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        let _ = f.read_exact(&mut b);
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn secrets_path() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".config"))
        .join("numapilot/box-secrets.env")
}

/// Password/token saved for a container made by the wizard.
pub fn secret_of(name: &str) -> Option<String> {
    std::fs::read_to_string(secrets_path())
        .ok()?
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{name}=")).map(str::to_string))
}

fn save_secret(name: &str, secret: &str) -> Result<(), String> {
    let p = secrets_path();
    let mut lines: Vec<String> = std::fs::read_to_string(&p)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with(&format!("{name}=")))
        .map(String::from)
        .collect();
    lines.push(format!("{name}={secret}"));
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
    use std::os::unix::fs::PermissionsExt;
    let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    Ok(())
}

fn run(log: &mut dyn FnMut(&str), argv: &[String], hide: &str) -> Result<(), String> {
    let shown = if hide.is_empty() {
        argv.join(" ")
    } else {
        argv.join(" ").replace(hide, "***")
    };
    log(&format!("$ {shown}"));
    let st = Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("{}: {e}", argv[0]))?;
    if st.success() {
        Ok(())
    } else {
        Err(crate::tf!("failed: {}", "falhou: {}", shown))
    }
}

/// Creates the container (and saves its nickname and password).
pub fn create(plan: &Plan, nick: &str, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    if !valid_name(&plan.name) {
        return Err(crate::i18n::tr(
            "invalid name: use letters, digits, '.', '_' or '-', starting with a letter or digit",
        )
        .into());
    }
    if plan.template.kind == Kind::Box && !crate::containers::which("distrobox") {
        return Err(crate::i18n::tr("distrobox is not installed: sudo pacman -S distrobox").into());
    }
    if let Some(f) = &plan.folder {
        std::fs::create_dir_all(f).map_err(|e| format!("{f}: {e}"))?;
    }
    let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
    log(&crate::tf!(
        "Creating {} ({}); the first time downloads the image (can take minutes)",
        "Criando {} ({}); na primeira vez baixa a imagem (pode levar minutos)",
        plan.name,
        plan.template.image
    ));
    run(log, &plan.argv(&engine, uid, gid), &plan.secret)?;
    if !plan.secret.is_empty() {
        save_secret(&plan.name, &plan.secret)?;
    }
    if !nick.trim().is_empty() {
        crate::launchers::set_name(&format!("c:{}", plan.name), nick)?;
    }
    if crate::launchers::refresh_if_present() {
        log(crate::i18n::tr("Menu shortcuts updated"));
    }
    if plan.template.kind == Kind::Box {
        log(&crate::tf!(
            "Ready: open it with distrobox enter {} (or the menu shortcut)",
            "Pronto: abra com distrobox enter {} (ou pelo atalho do menu)",
            plan.name
        ));
    } else {
        log(&crate::tf!("Ready: {}", "Pronto: {}", plan.url()));
    }
    Ok(())
}

/// A container made by the wizard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    pub name: String,
    pub kind: Kind,
    pub url: String,
    pub template: String,
}

pub fn apps_from(list: &[crate::containers::Container]) -> Vec<App> {
    list.iter()
        .filter(|c| c.labels.get(LABEL).map(String::as_str) == Some("1"))
        .filter_map(|c| {
            Some(App {
                name: c.name.clone(),
                kind: Kind::from_id(c.labels.get(LABEL_KIND)?)?,
                url: c.labels.get(LABEL_URL).cloned().unwrap_or_default(),
                template: c.labels.get(LABEL_TEMPLATE).cloned().unwrap_or_default(),
            })
        })
        .collect()
}

pub fn apps() -> Vec<App> {
    let st = crate::labcfg::LabSettings::load();
    let list =
        crate::containers::list(&st.get("LAB_NAME"), &st.get("LLM_NAME")).unwrap_or_default();
    apps_from(&list)
}

/// Port in "http://127.0.0.1:PORT/..." or "127.0.0.1:PORT".
pub fn port_of(url: &str) -> Option<u16> {
    let rest = url.split("://").last()?;
    let hostport = rest.split('/').next()?;
    hostport.rsplit(':').next()?.parse().ok()
}

/// Removes a wizard container (its data volume stays unless `data` is true).
pub fn remove(name: &str, data: bool, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let engine = crate::containers::engine().ok_or(crate::i18n::tr("no podman/docker"))?;
    let app = apps()
        .into_iter()
        .find(|a| a.name == name)
        .ok_or(crate::tf!(
            "{} was not made by numapilot's wizard",
            "{} não foi criado pelo assistente do numapilot",
            name
        ))?;
    if app.kind == Kind::Box && crate::containers::which("distrobox") {
        run(
            log,
            &[
                "distrobox".into(),
                "rm".into(),
                "--force".into(),
                name.into(),
            ],
            "",
        )?;
    } else {
        run(
            log,
            &[engine.clone(), "rm".into(), "-f".into(), name.into()],
            "",
        )?;
    }
    // distrobox boxes keep their files in the PC's home: no data volume.
    if data && app.kind != Kind::Box {
        let _ = run(
            log,
            &[
                engine,
                "volume".into(),
                "rm".into(),
                format!("numapilot-{name}-data"),
            ],
            "",
        );
    }
    let _ = crate::launchers::set_name(&format!("c:{name}"), "");
    crate::ctapps::forget_container(name);
    crate::launchers::refresh_if_present();
    Ok(())
}

/// Plain-language guide shown in the wizard (English; Portuguese pair in i18n_pt.rs).
pub const GUIDE: &[&str] = &[
    "An image is a ready-made system with programs (like an installer). A container is a copy of an image running on your PC, isolated from the rest of the system.",
    "Turning a container off does not erase it; removing it does. Your files stay safe in the shared folder (on the PC) and in its data volume.",
    "The page of a container opens only on this PC (127.0.0.1), in its own port. The shortcuts in the menu turn the container on and off for you.",
    "Programs installed inside a container disappear when it is recreated. To keep them, use a distrobox box or ask the template's own package manager (conda, pip) to install into the shared folder.",
];

pub fn plan(template: &'static Template, name: &str, folder: Option<&Path>) -> Plan {
    Plan {
        template,
        name: name.to_string(),
        folder: folder.map(|f| f.to_string_lossy().into_owned()),
        host_port: if template.host_port > 0 {
            free_port(template.host_port)
        } else {
            0
        },
        secret: match template.user {
            User::Jovyan | User::Coder => new_secret(),
            User::Root if template.id == "postgres" => new_secret(),
            User::Root => String::new(),
        },
        llm_port: crate::labcfg::LabSettings::load().get("LLM_PORT"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn template_texts_have_a_portuguese_pair() {
        let missing: Vec<&str> = TEMPLATES
            .iter()
            .flat_map(|t| [t.name, t.about])
            .chain(GUIDE.iter().copied())
            .filter(|t| !crate::i18n::has_pair(t))
            .collect();
        assert!(missing.is_empty(), "no Portuguese pair for: {missing:#?}");
    }

    fn p(id: &str) -> Plan {
        Plan {
            template: template(id).unwrap(),
            name: "aulas".into(),
            folder: Some("/home/lucas/aulas".into()),
            host_port: 8891,
            secret: "s3".into(),
            llm_port: "8080".into(),
        }
    }

    #[test]
    fn jupyter_local_only_with_folder_labels_and_token() {
        let a = p("jupyter").argv("podman", 1000, 1000).join(" ");
        assert!(a.starts_with("podman run -d --name aulas --restart no -p 127.0.0.1:8891:8888"));
        assert!(a.contains("--label numapilot.app=1"));
        assert!(a.contains("--label numapilot.app.kind=web"));
        assert!(a.contains("numapilot.app.url=http://127.0.0.1:8891/lab?token=s3"));
        assert!(a.contains("-v /home/lucas/aulas:/home/jovyan/work"));
        assert!(a.contains("-v numapilot-aulas-data:/home/jovyan"));
        assert!(a.contains("--userns keep-id:uid=1000,gid=100"));
        assert!(a.ends_with("quay.io/jupyter/scipy-notebook:latest"));
    }

    #[test]
    fn open_webui_points_at_the_ai_server() {
        let a = p("open-webui").argv("docker", 1000, 1000).join(" ");
        assert!(a.contains("OPENAI_API_BASE_URL=http://host.docker.internal:8080/v1"));
        assert!(a.contains("--add-host host.docker.internal:host-gateway"));
        assert!(!a.contains("/home/lucas/aulas"));
    }

    #[test]
    fn distrobox_box() {
        let a = p("ubuntu").argv("podman", 1000, 1000);
        assert_eq!(a[0..3], ["distrobox", "create", "--yes"]);
        assert!(
            a.join(" ")
                .contains("--additional-flags --label numapilot.app=1")
        );
    }

    #[test]
    fn names_ports_and_labels() {
        assert!(valid_name("aulas-de-r") && !valid_name("-x") && !valid_name("a b"));
        assert_eq!(
            suggest_name("Aulas de R", template("jupyter-r").unwrap()),
            "aulas-de-r"
        );
        assert_eq!(
            suggest_name("!!", template("jupyter").unwrap()),
            "np-jupyter"
        );
        assert_eq!(port_of("http://127.0.0.1:8891/lab?token=x"), Some(8891));
        assert_eq!(port_of("127.0.0.1:5432"), Some(5432));
        let mut c = crate::containers::Container {
            id: "1".into(),
            name: "aulas".into(),
            image: "x".into(),
            running: false,
            status: String::new(),
            kind: crate::containers::Kind::Other,
            ports: vec![],
            labels: Default::default(),
        };
        assert!(apps_from(std::slice::from_ref(&c)).is_empty());
        c.labels.insert(LABEL.into(), "1".into());
        c.labels.insert(LABEL_KIND.into(), "service".into());
        c.labels.insert(LABEL_URL.into(), "127.0.0.1:5432".into());
        assert_eq!(apps_from(&[c])[0].kind, Kind::Service);
    }
}
