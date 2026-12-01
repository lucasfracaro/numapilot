//! Menu shortcuts for the AI and lab tools: one `.desktop` file per tool that exists on this PC,
//! grouped in a "numapilot AI" submenu of the application menu (KDE, GNOME... through the XDG
//! menu spec: `~/.config/menus/applications-merged/numapilot-ai.menu`).
//!
//! Each shortcut runs `numapilot-gui --open TOOL`, which turns the tool on when it is off and then
//! opens it, so a shortcut keeps working after tokens, ports or folders change.

use std::path::{Path, PathBuf};

pub const CATEGORY: &str = "X-Numapilot-AI";
const PREFIX: &str = "numapilot-ai-";
const MENU_FILE: &str = "numapilot-ai.menu";
const DIR_FILE: &str = "numapilot-ai.directory";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// Argument of `numapilot-gui --open` (also the file name: numapilot-ai-<id>.desktop).
    pub id: String,
    pub name: String,
    pub name_pt: String,
    pub comment: String,
    pub comment_pt: String,
    pub icon: String,
    /// Container it runs in (key of `container_name`); None = not in a container.
    pub backend: Option<String>,
}

fn tool(id: &str, backend: &str, name: (&str, &str), comment: (&str, &str), icon: &str) -> Tool {
    Tool {
        id: id.into(),
        name: name.0.into(),
        name_pt: name.1.into(),
        comment: comment.0.into(),
        comment_pt: comment.1.into(),
        icon: icon.into(),
        backend: Some(backend.into()),
    }
}

/// What exists on this PC (filled by `detect`, or by hand in tests).
#[derive(Debug, Clone, Default)]
pub struct Found {
    pub lab: bool,
    pub lab_pycharm: bool,
    pub vscode_app: bool,
    pub llm: bool,
    pub datasci: bool,
    pub n8n: bool,
    pub nod: bool,
    /// Names of the saved CPU AI models (AI server tab).
    pub ai_apps: Vec<String>,
    /// Containers made by the "New container" wizard.
    pub boxes: Vec<crate::boxes::App>,
    /// Apps of containers chosen in the Tools window (only the ones with `menu`).
    pub pinned: Vec<crate::ctapps::Pinned>,
}

/// File-name-safe id for a saved AI model.
pub fn slug(name: &str) -> String {
    let s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    s.split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Containers that can get a name of their own (key, what it is).
pub const BACKENDS: &[(&str, &str)] = &[
    ("lab", "GPU lab"),
    ("llm", "AI server"),
    ("datasci", "Data science"),
    ("automation", "n8n + Nod"),
];

pub fn tools(f: &Found) -> Vec<Tool> {
    let mut v = Vec::new();
    if f.llm {
        v.push(tool(
            "ai-chat",
            "llm",
            ("AI chat", "Chat de IA"),
            (
                "Chat with the model of the AI server (llama.cpp); turns it on if needed",
                "Conversar com o modelo do servidor de IA (llama.cpp); liga se precisar",
            ),
            "internet-chat",
        ));
    }
    if f.lab {
        v.push(tool(
            "lab-jupyter",
            "lab",
            ("JupyterLab", "JupyterLab"),
            (
                "JupyterLab of the lab with PyTorch on the GPUs",
                "JupyterLab do laboratório com PyTorch nas GPUs",
            ),
            "applications-science",
        ));
        v.push(tool(
            "lab-vscode-web",
            "lab",
            ("VS Code in the browser", "VS Code no navegador"),
            (
                "code-server of the lab; the password is copied",
                "code-server do laboratório; a senha é copiada",
            ),
            "applications-development-web",
        ));
        if f.vscode_app {
            v.push(tool(
                "lab-vscode",
                "lab",
                ("VS Code", "VS Code"),
                (
                    "The PC's VS Code connected to the lab by SSH",
                    "O VS Code do PC ligado ao laboratório por SSH",
                ),
                "code",
            ));
        }
        if f.lab_pycharm {
            v.push(tool(
                "lab-pycharm",
                "lab",
                ("PyCharm", "PyCharm"),
                (
                    "PyCharm installed in the lab",
                    "PyCharm instalado no laboratório",
                ),
                "pycharm",
            ));
        }
        v.push(tool(
            "lab-terminal",
            "lab",
            ("Terminal", "Terminal"),
            (
                "Terminal inside the lab container",
                "Terminal dentro do container do laboratório",
            ),
            "utilities-terminal",
        ));
    }
    if f.datasci {
        v.push(tool(
            "datasci",
            "datasci",
            ("JupyterLab", "JupyterLab"),
            (
                "Jupyter + conda container with the course folder",
                "Container Jupyter + conda com a pasta do curso",
            ),
            "applications-science",
        ));
        v.push(tool(
            "datasci-spyder",
            "datasci",
            ("Spyder", "Spyder"),
            (
                "Spyder from the data science container, in the course folder",
                "Spyder do container de ciência de dados, na pasta do curso",
            ),
            "spyder",
        ));
        v.push(tool(
            "datasci-terminal",
            "datasci",
            ("Terminal (conda)", "Terminal (conda)"),
            (
                "Terminal in the data science container for conda and mamba",
                "Terminal no container de ciência de dados para conda e mamba",
            ),
            "utilities-terminal",
        ));
    }
    if f.n8n {
        v.push(tool(
            "n8n",
            "automation",
            ("n8n", "n8n"),
            ("Workflow automation", "Automação de fluxos"),
            "applications-system",
        ));
    }
    if f.nod {
        v.push(tool(
            "nod",
            "automation",
            ("Nod", "Nod"),
            (
                "n8n's AI agent; the access token is copied",
                "Agente de IA do n8n; o token de acesso é copiado",
            ),
            "internet-chat",
        ));
    }
    for b in &f.boxes {
        let t = crate::boxes::template(&b.template);
        let short = t.map(|t| t.short).unwrap_or("Terminal");
        let short_pt = t.map(|t| t.short_pt).unwrap_or("Terminal");
        let (comment, comment_pt, icon) = match b.kind {
            crate::boxes::Kind::Web => (
                "Container made in numapilot; turns on, opens and turns off by itself",
                "Container criado no numapilot; liga, abre e desliga sozinho",
                "applications-internet",
            ),
            _ => (
                "Terminal of a container made in numapilot",
                "Terminal de um container criado no numapilot",
                "utilities-terminal",
            ),
        };
        v.push(tool(
            &format!("box-{}", b.name),
            &format!("c:{}", b.name),
            (short, short_pt),
            (comment, comment_pt),
            icon,
        ));
    }
    for p in f.pinned.iter().filter(|p| p.menu) {
        v.push(Tool {
            id: p.tool_id(),
            name: p.app.name.clone(),
            name_pt: p.app.name.clone(),
            comment: "App of a container, opened on this screen (Tools window in numapilot)".into(),
            comment_pt:
                "Programa de um container, aberto nesta tela (janela Ferramentas no numapilot)"
                    .into(),
            icon: crate::ctapps::host_icon(&p.app),
            backend: Some(crate::ctapps::name_key(&p.container)),
        });
    }
    for name in &f.ai_apps {
        v.push(Tool {
            id: format!("app-{}", slug(name)),
            name: name.clone(),
            name_pt: name.clone(),
            comment: "AI model on the CPU (AI server tab)".into(),
            comment_pt: "Modelo de IA na CPU (aba Servidor de IA)".into(),
            icon: "applications-science".into(),
            backend: None,
        });
    }
    v
}

// ---------- container names ----------

fn names_path() -> PathBuf {
    config_home().join("numapilot/container-names.env")
}

/// Real container name (the default name shown in the shortcuts).
pub fn default_name(key: &str) -> String {
    let st = crate::labcfg::LabSettings::load();
    match key {
        "lab" => st.get("LAB_NAME"),
        "llm" => st.get("LLM_NAME"),
        "datasci" => crate::datasci::NAME.into(),
        "automation" => crate::automation::N8N_NAME.into(),
        k => k.strip_prefix("c:").unwrap_or(k).into(),
    }
}

/// Names given by the user (key → name).
pub fn saved_names() -> std::collections::BTreeMap<String, String> {
    std::fs::read_to_string(names_path())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            let (k, v) = (k.trim(), v.trim());
            (!k.is_empty() && !k.starts_with('#') && !v.is_empty())
                .then(|| (k.to_string(), v.to_string()))
        })
        .collect()
}

/// Name shown between parentheses in the shortcuts of this container.
pub fn container_name(key: &str) -> String {
    saved_names()
        .remove(key)
        .unwrap_or_else(|| default_name(key))
}

/// Saves a name ("" = back to the real container name) and renames the shortcuts already made.
pub fn set_name(key: &str, name: &str) -> Result<usize, String> {
    let mut m = saved_names();
    let clean: String = name
        .chars()
        .filter(|c| !c.is_control() && *c != '=')
        .collect::<String>()
        .trim()
        .to_string();
    if clean.is_empty() || clean == default_name(key) {
        m.remove(key);
    } else {
        m.insert(key.into(), clean);
    }
    let text: String = m.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    write(&names_path(), &text)?;
    rename_existing()
}

/// Display name of a shortcut: "JupyterLab (my container)".
pub fn shown(base: &str, container: Option<&str>) -> String {
    match container {
        Some(c) if !c.is_empty() => format!("{base} ({c})"),
        _ => base.to_string(),
    }
}

/// Rewrites the names of the shortcuts already in the menu with the current container names.
pub fn rename_existing() -> Result<usize, String> {
    let mut n = 0;
    for p in existing() {
        let Ok(text) = std::fs::read_to_string(&p) else {
            continue;
        };
        let get = |k: &str| {
            text.lines()
                .find_map(|l| l.strip_prefix(&format!("{k}=")).map(str::to_string))
        };
        let (Some(base), Some(key)) = (get("X-Numapilot-Base-Name"), get("X-Numapilot-Backend"))
        else {
            continue;
        };
        let base_pt = get("X-Numapilot-Base-Name-pt").unwrap_or_else(|| base.clone());
        let c = container_name(&key);
        let out: String = text
            .lines()
            .map(|l| {
                if l.starts_with("Name=") {
                    format!("Name={}\n", shown(&base, Some(&c)))
                } else if l.starts_with("Name[pt_BR]=") {
                    format!("Name[pt_BR]={}\n", shown(&base_pt, Some(&c)))
                } else {
                    format!("{l}\n")
                }
            })
            .collect();
        if out != text {
            write(&p, &out)?;
            n += 1;
        }
    }
    if n > 0 {
        refresh_menu();
    }
    Ok(n)
}

/// Quotes one argument for a .desktop Exec line.
pub fn exec_quote(s: &str) -> String {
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

pub fn desktop_entry(t: &Tool, gui: &str, container: Option<&str>) -> String {
    let mut s = format!(
        "[Desktop Entry]\nType=Application\nName={}\nName[pt_BR]={}\nComment={}\nComment[pt_BR]={}\nExec={} --open {}\nIcon={}\nTerminal=false\nCategories={CATEGORY};\nX-Numapilot-Launcher=true\n",
        shown(&t.name, container),
        shown(&t.name_pt, container),
        t.comment,
        t.comment_pt,
        exec_quote(gui),
        t.id,
        t.icon
    );
    if let Some(b) = &t.backend {
        s.push_str(&format!(
            "X-Numapilot-Backend={b}\nX-Numapilot-Base-Name={}\nX-Numapilot-Base-Name-pt={}\n",
            t.name, t.name_pt
        ));
    }
    s
}

pub fn menu_xml() -> String {
    format!(
        "<!DOCTYPE Menu PUBLIC \"-//freedesktop//DTD Menu 1.0//EN\"\n \"http://www.freedesktop.org/standards/menu-spec/menu-1.0.dtd\">\n<!-- Written by numapilot (menu shortcuts of the AI tools) -->\n<Menu>\n  <Name>Applications</Name>\n  <Menu>\n    <Name>numapilot-ai</Name>\n    <Directory>{DIR_FILE}</Directory>\n    <Include>\n      <Category>{CATEGORY}</Category>\n    </Include>\n  </Menu>\n</Menu>\n"
    )
}

pub fn directory_entry() -> String {
    "[Desktop Entry]\nType=Directory\nName=numapilot AI\nName[pt_BR]=numapilot IA\nIcon=preferences-system-performance\n".into()
}

fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".local/share"))
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| crate::labcfg::home().join(".config"))
}

pub fn apps_dir() -> PathBuf {
    data_home().join("applications")
}

fn menu_path() -> PathBuf {
    config_home()
        .join("menus/applications-merged")
        .join(MENU_FILE)
}

fn directory_path() -> PathBuf {
    data_home().join("desktop-directories").join(DIR_FILE)
}

/// Shortcuts written by numapilot (file names).
pub fn existing() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(apps_dir())
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(".desktop"))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn refresh_menu() {
    for bin in ["kbuildsycoca6", "kbuildsycoca5"] {
        if crate::containers::which(bin) {
            let _ = std::process::Command::new(bin)
                .arg("--noincremental")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
            break;
        }
    }
    if crate::containers::which("update-desktop-database") {
        let _ = std::process::Command::new("update-desktop-database")
            .arg(apps_dir())
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Writes `text` unless the file already has it (true = written).
fn write_if_changed(path: &Path, text: &str) -> Result<bool, String> {
    if std::fs::read_to_string(path).is_ok_and(|t| t == text) {
        return Ok(false);
    }
    write(path, text).map(|_| true)
}

/// Brings the shortcut files in line with `tools`: writes only what changed and removes the
/// shortcuts of tools no longer here. Returns the wanted files and how many changed.
fn apply(tools: &[Tool], gui: &str) -> Result<(Vec<PathBuf>, usize), String> {
    let wanted: Vec<PathBuf> = tools
        .iter()
        .map(|t| apps_dir().join(format!("{PREFIX}{}.desktop", t.id)))
        .collect();
    let mut changed = 0;
    for old in existing() {
        if !wanted.contains(&old) && std::fs::remove_file(old).is_ok() {
            changed += 1;
        }
    }
    for (t, p) in tools.iter().zip(&wanted) {
        let c = t.backend.as_deref().map(container_name);
        changed += usize::from(write_if_changed(p, &desktop_entry(t, gui, c.as_deref()))?);
    }
    changed += usize::from(write_if_changed(&directory_path(), &directory_entry())?);
    changed += usize::from(write_if_changed(&menu_path(), &menu_xml())?);
    Ok((wanted, changed))
}

/// Writes one shortcut per tool (and removes the ones of tools no longer here).
pub fn create(tools: &[Tool], gui: &str) -> Result<Vec<PathBuf>, String> {
    let (wanted, _) = apply(tools, gui)?;
    refresh_menu();
    Ok(wanted)
}

/// numapilot-gui next to the running binary, else the one in PATH.
pub fn gui_bin() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("numapilot-gui")))
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "numapilot-gui".into())
}

/// Rewrites the shortcuts if they were created before (a container came or went, a nickname,
/// a chosen app or a saved AI model changed). Only the files that differ are written, and the
/// menu is only read again when something changed. True = something changed.
pub fn refresh_if_present() -> bool {
    if existing().is_empty() {
        return false;
    }
    match apply(&tools(&detect()), &gui_bin()) {
        Ok((_, n)) if n > 0 => {
            refresh_menu();
            true
        }
        _ => false,
    }
}

/// Everything the shortcuts depend on, besides the tools themselves: nicknames, apps chosen in
/// the Tools window, saved AI models, the lab settings that name or add tools, n8n's Nod, the
/// PC's VS Code and the containers that exist (`containers`: their names). When it changes,
/// `refresh_if_present` brings the menu up to date.
pub fn inputs_signature(containers: &[String]) -> String {
    let read = |p: PathBuf| std::fs::read_to_string(p).unwrap_or_default();
    let st = crate::labcfg::LabSettings::load();
    let mut names = containers.to_vec();
    names.sort();
    let vscode = ["code", "codium", "code-oss"]
        .iter()
        .any(|b| crate::containers::which(b));
    format!(
        "{}\x1f{}\x1f{}\x1f{}|{}|{}\x1f{}|{vscode}\x1f{}",
        read(names_path()),
        read(crate::ctapps::pins_path()),
        read(crate::aiapps::apps_path()),
        st.get("LAB_NAME"),
        st.get("LLM_NAME"),
        st.get("LAB_PYCHARM"),
        crate::automation::nod_compose_dir().join(".env").is_file(),
        names.join("\n"),
    )
}

/// Watches `inputs_signature` and updates the shortcuts when it changes (call it from a
/// background loop, never from a frame: the update runs podman/docker).
#[derive(Default)]
pub struct Watch {
    last: Option<String>,
}

impl Watch {
    /// True = the shortcuts were rewritten. The first call only takes note of the state.
    pub fn check(&mut self, containers: &[String]) -> bool {
        let sig = inputs_signature(containers);
        let first = self.last.is_none();
        if self.last.as_deref() == Some(sig.as_str()) {
            return false;
        }
        self.last = Some(sig);
        !first && refresh_if_present()
    }
}

/// Removes every shortcut, the submenu and its folder entry.
pub fn remove() -> usize {
    let list = existing();
    let n = list.len();
    for p in list {
        let _ = std::fs::remove_file(p);
    }
    let _ = std::fs::remove_file(menu_path());
    let _ = std::fs::remove_file(directory_path());
    refresh_menu();
    n
}

/// Looks at what exists on this PC (runs podman/docker and conda: call it outside a frame).
pub fn detect() -> Found {
    let st = crate::labcfg::LabSettings::load();
    let (lab, llm) = (st.get("LAB_NAME"), st.get("LLM_NAME"));
    let containers = crate::containers::list(&lab, &llm).unwrap_or_default();
    let has = |k: crate::containers::Kind| containers.iter().any(|c| c.kind == k);
    let auto = crate::automation::status();
    let created = |s: crate::automation::State| {
        matches!(
            s,
            crate::automation::State::Running | crate::automation::State::Stopped
        )
    };
    Found {
        lab: has(crate::containers::Kind::Lab),
        lab_pycharm: st.get("LAB_PYCHARM").trim().starts_with('1'),
        vscode_app: ["code", "codium", "code-oss"]
            .iter()
            .any(|b| crate::containers::which(b)),
        llm: has(crate::containers::Kind::Llm),
        datasci: matches!(
            crate::datasci::status().state,
            crate::datasci::State::Running | crate::datasci::State::Stopped
        ),
        n8n: created(auto.n8n),
        nod: created(auto.nod),
        boxes: crate::boxes::apps_from(&containers),
        pinned: {
            let names: Vec<&str> = containers.iter().map(|c| c.name.as_str()).collect();
            crate::ctapps::pinned()
                .into_iter()
                .filter(|p| names.contains(&p.container.as_str()))
                .collect()
        },
        ai_apps: crate::aiapps::load_apps()
            .into_iter()
            .map(|a| a.name)
            .collect(),
    }
}

/// Waits until something listens on 127.0.0.1:port (true) or the time runs out.
pub fn wait_port(port: u16, secs: u64) -> bool {
    let end = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    loop {
        if std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(500))
            .is_ok()
        {
            return true;
        }
        if std::time::Instant::now() > end {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_tools_that_exist() {
        assert!(tools(&Found::default()).is_empty());
        let f = Found {
            lab: true,
            llm: true,
            datasci: true,
            ai_apps: vec!["Whisper (speech)".into()],
            ..Default::default()
        };
        let ids: Vec<String> = tools(&f).into_iter().map(|t| t.id).collect();
        assert!(ids.contains(&"ai-chat".into()));
        assert!(ids.contains(&"lab-jupyter".into()));
        assert!(!ids.contains(&"lab-pycharm".into()));
        assert!(!ids.contains(&"lab-vscode".into()));
        assert!(ids.contains(&"datasci".into()));
        assert!(ids.contains(&"datasci-spyder".into()));
        assert!(ids.contains(&"app-whisper-speech".into()));
        assert!(!ids.contains(&"n8n".into()));
    }

    #[test]
    fn shortcut_opens_through_the_gui_in_the_submenu() {
        let t = &tools(&Found {
            llm: true,
            ..Default::default()
        })[0];
        let d = desktop_entry(t, "/usr/local/bin/numapilot-gui", Some("gfx906-llm"));
        assert!(d.contains("Exec=/usr/local/bin/numapilot-gui --open ai-chat\n"));
        assert!(d.contains("Categories=X-Numapilot-AI;\n"));
        assert!(d.contains("Name=AI chat (gfx906-llm)\n"));
        assert!(d.contains("Name[pt_BR]=Chat de IA (gfx906-llm)\n"));
        assert!(d.contains("X-Numapilot-Backend=llm\nX-Numapilot-Base-Name=AI chat\n"));
        let m = menu_xml();
        assert!(m.contains("<Category>X-Numapilot-AI</Category>"));
        assert!(m.contains("<Directory>numapilot-ai.directory</Directory>"));
    }

    #[test]
    fn renaming_a_container_renames_its_shortcuts() {
        let _g = crate::upscale::DATA_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("np-launch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        // SAFETY: tests that change the environment hold the lock above.
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", tmp.join("cfg"));
        }
        let f = Found {
            datasci: true,
            ai_apps: vec!["OCR".into()],
            ..Default::default()
        };
        create(&tools(&f), "/bin/numapilot-gui").unwrap();
        let read = |id: &str| {
            std::fs::read_to_string(apps_dir().join(format!("numapilot-ai-{id}.desktop"))).unwrap()
        };
        assert!(read("datasci").contains("Name=JupyterLab (numapilot-datasci)\n"));
        assert_eq!(set_name("datasci", "MBA").unwrap(), 3);
        assert!(read("datasci").contains("Name=JupyterLab (MBA)\n"));
        assert!(read("datasci-spyder").contains("Name[pt_BR]=Spyder (MBA)\n"));
        assert!(read("app-ocr").contains("Name=OCR\n"));
        // Empty name = the real container name again.
        set_name("datasci", "").unwrap();
        assert!(read("datasci-terminal").contains("Name=Terminal (conda) (numapilot-datasci)\n"));
        assert_eq!(remove(), 4);
        unsafe {
            std::env::remove_var("XDG_DATA_HOME");
            std::env::remove_var("XDG_CONFIG_HOME");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn updates_only_what_changed_and_notices_setting_changes() {
        let _g = crate::upscale::DATA_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let tmp = std::env::temp_dir().join(format!("np-launch-sync-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        // SAFETY: tests that change the environment hold the lock above.
        unsafe {
            std::env::set_var("XDG_DATA_HOME", tmp.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", tmp.join("cfg"));
        }
        let f = Found {
            datasci: true,
            ..Default::default()
        };
        let (_, n) = apply(&tools(&f), "/bin/numapilot-gui").unwrap();
        assert_eq!(n, 5); // 3 shortcuts + submenu + its folder entry
        let (_, n) = apply(&tools(&f), "/bin/numapilot-gui").unwrap();
        assert_eq!(n, 0, "nothing changed, nothing written");
        // a tool that went away: its shortcut goes, the others stay untouched
        let (_, n) = apply(&tools(&Found::default()), "/bin/numapilot-gui").unwrap();
        assert_eq!(n, 3);
        // nickname, chosen apps and containers are part of what is watched
        let c = vec!["numapilot-datasci".to_string()];
        let a = inputs_signature(&c);
        assert_eq!(a, inputs_signature(&c));
        write(&names_path(), "datasci=MBA\n").unwrap();
        let b = inputs_signature(&c);
        assert_ne!(a, b);
        assert_ne!(b, inputs_signature(&[]));
        let mut w = Watch::default();
        assert!(!w.check(&c), "the first look only takes note");
        unsafe {
            std::env::remove_var("XDG_DATA_HOME");
            std::env::remove_var("XDG_CONFIG_HOME");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Whisper (speech)"), "whisper-speech");
        assert_eq!(slug("  OCR  "), "ocr");
    }
}
