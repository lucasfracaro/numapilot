//! AI agent of the AI server tab: Hermes Agent (Nous Research, MIT,
//! https://github.com/NousResearch/hermes-agent) running on one of this PC's own LLMs.
//!
//! Like the other parts of the lab it only runs while its button is on: the gateway (web page,
//! scheduled jobs, messaging bots) is a transient systemd user unit, never enabled, so the PC
//! always starts with it off. Turning it on first turns on the chosen model (the llama.cpp AI
//! server or one of the local servers) if it is off, asks that server which model it serves and
//! points Hermes at it as a "custom" OpenAI-compatible endpoint (`hermes config set`, so the
//! user's own ~/.hermes/config.yaml keeps everything else).
//!
//! Our choices are saved in ~/.config/gfx906-lab/agent.toml.

use crate::labcfg::{LabSettings, cfg_dir, home};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// systemd user unit of the gateway.
pub const UNIT: &str = "numapilot-agent-hermes";
/// Port of the gateway's web page (Hermes' own default for new installs).
pub const DEFAULT_PORT: u16 = 9120;
/// Official installer (Linux, macOS, WSL2), run in a terminal so its questions can be answered.
pub const INSTALL_URL: &str = "https://hermes-agent.nousresearch.com/install.sh";
pub const HOME_PAGE: &str = "https://hermes-agent.nousresearch.com/docs/";
/// How long turning it on waits for the model to load.
const MODEL_WAIT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgentCfg {
    /// Which LLM it uses: `llm` (llama.cpp AI server) or `srv:<slug>` (a local server).
    #[serde(default)]
    pub source: String,
    /// Model id sent to the server; empty = the first one the server lists.
    #[serde(default)]
    pub model: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

impl Default for AgentCfg {
    fn default() -> Self {
        AgentCfg {
            source: String::new(),
            model: String::new(),
            port: DEFAULT_PORT,
        }
    }
}

pub fn path() -> PathBuf {
    cfg_dir().join("agent.toml")
}

pub fn from_str(s: &str) -> AgentCfg {
    let mut c: AgentCfg = toml::from_str(s).unwrap_or_default();
    if c.port < 1024 {
        c.port = DEFAULT_PORT;
    }
    c
}

pub fn to_string(c: &AgentCfg) -> String {
    format!(
        "# AI agent (numapilot, AI server tab). Only started by hand.\n{}",
        toml::to_string(c).unwrap_or_default()
    )
}

pub fn load() -> AgentCfg {
    std::fs::read_to_string(path())
        .map(|s| from_str(&s))
        .unwrap_or_default()
}

pub fn save(c: &AgentCfg) -> std::io::Result<()> {
    std::fs::create_dir_all(cfg_dir())?;
    std::fs::write(path(), to_string(c))
}

/// A local LLM the agent can use.
#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub key: String,
    pub label: String,
    pub port: u16,
    /// Command that turns it on (it keeps running by itself afterwards).
    pub up: Vec<String>,
}

impl Source {
    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }
}

fn gfx906() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("gfx906-rocm")))
        .filter(|p| p.is_file())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "gfx906-rocm".into())
}

/// The LLMs of this PC: the llama.cpp AI server (when a model is chosen for it) and every local
/// server.
pub fn sources_from(lab: &LabSettings, local: &[crate::localsrv::LocalServer]) -> Vec<Source> {
    let mut v = Vec::new();
    let model = lab.get("LLM_MODEL");
    if let Ok(port) = lab.get("LLM_PORT").trim().parse::<u16>()
        && !model.trim().is_empty()
    {
        v.push(Source {
            key: "llm".into(),
            label: format!("llama.cpp ({})", model.trim()),
            port,
            up: vec![gfx906(), "llm".into(), "up".into()],
        });
    }
    for s in local {
        v.push(Source {
            key: format!("srv:{}", crate::launchers::slug(&s.name)),
            label: s.name.clone(),
            port: s.port,
            up: s.up_argv(local),
        });
    }
    v
}

pub fn sources() -> Vec<Source> {
    sources_from(
        &LabSettings::load(),
        &crate::localsrv::load().unwrap_or_default(),
    )
}

/// The chosen source, or the first one when none was chosen (or it was deleted).
pub fn pick<'a>(cfg: &AgentCfg, list: &'a [Source]) -> Option<&'a Source> {
    list.iter().find(|s| s.key == cfg.source).or(list.first())
}

/// The `hermes` program: on the PATH or where the official installer puts it.
pub fn hermes_bin() -> Option<PathBuf> {
    let local = home().join(".local/bin/hermes");
    std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p)
                .map(|d| d.join("hermes"))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into_iter()
        .chain([local, home().join(".hermes/hermes-agent/venv/bin/hermes")])
        .find(|p| p.is_file())
}

/// Shell script (for a terminal) that installs or updates Hermes Agent with its official
/// installer. Setup questions are skipped: numapilot points it at the local model.
pub fn install_script() -> String {
    format!(
        "set -e\nif command -v hermes >/dev/null 2>&1 || [ -x \"$HOME/.local/bin/hermes\" ]; then\n  \
         PATH=\"$HOME/.local/bin:$PATH\" hermes update\nelse\n  \
         curl -fsSL {INSTALL_URL} | bash -s -- --skip-setup\nfi\n\
         echo; echo 'Ready: Hermes Agent installed. Turn it on in numapilot (AI server tab).'\n"
    )
}

/// `hermes config set` calls that point Hermes at the local server.
pub fn config_argvs(hermes: &str, base_url: &str, model: &str) -> Vec<Vec<String>> {
    // provider first: setting it drops a base_url left over from another provider
    [
        ("model.provider", "custom"),
        ("model.base_url", base_url),
        ("model.default", model),
    ]
    .iter()
    .map(|(k, v)| {
        vec![
            hermes.to_string(),
            "config".into(),
            "set".into(),
            k.to_string(),
            v.to_string(),
        ]
    })
    .collect()
}

/// Command that runs the gateway as a transient user unit (never enabled).
pub fn gateway_argv(hermes: &str, port: u16) -> Vec<String> {
    let path = format!(
        "PATH={}:{}",
        home().join(".local/bin").display(),
        std::env::var("PATH").unwrap_or_else(|_| "/usr/local/bin:/usr/bin".into())
    );
    [
        "systemd-run",
        "--user",
        &format!("--unit={UNIT}"),
        "--collect",
        "--description=numapilot AI agent: Hermes Agent",
        "-p",
        "TimeoutStopSec=30",
        // in-chat restarts and updates exit 75 and expect the supervisor to start it again;
        // 78 = its port is taken for good
        "-p",
        "Restart=on-failure",
        "-p",
        "RestartPreventExitStatus=78",
        &format!("--setenv={path}"),
        hermes,
        "gateway",
        "run",
        "--external-supervisor",
        "--listen",
        &format!("127.0.0.1:{port}"),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

pub fn down_argv() -> Vec<String> {
    ["systemctl", "--user", "stop", &format!("{UNIT}.service")]
        .iter()
        .map(|s| s.to_string())
        .collect()
}

pub fn log_argv() -> Vec<String> {
    [
        "journalctl",
        "--user",
        "-u",
        &format!("{UNIT}.service"),
        "-n",
        "100",
        "--no-pager",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

pub fn url(cfg: &AgentCfg) -> String {
    format!("http://127.0.0.1:{}", cfg.port)
}

/// The gateway unit is on (or starting/stopping).
pub fn running() -> bool {
    std::process::Command::new("systemctl")
        .args(["--user", "is-active", &format!("{UNIT}.service")])
        .output()
        .map(|o| {
            matches!(
                String::from_utf8_lossy(&o.stdout).trim(),
                "active" | "activating" | "deactivating"
            )
        })
        .unwrap_or(false)
}

/// Model ids in an OpenAI `/v1/models` answer.
pub fn model_ids(json: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(json).unwrap_or_default();
    let list = v
        .get("data")
        .or_else(|| v.get("models"))
        .and_then(|d| d.as_array())
        .cloned()
        .unwrap_or_default();
    list.iter()
        .filter_map(|m| {
            m.get("id")
                .or_else(|| m.get("model"))
                .or_else(|| m.get("name"))
                .and_then(|x| x.as_str())
                .map(str::to_string)
        })
        .collect()
}

/// GET /v1/models on 127.0.0.1:port (plain HTTP/1.0, no client library).
pub fn list_models(port: u16) -> Option<Vec<String>> {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut s = std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(300)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    write!(
        s,
        "GET /v1/models HTTP/1.0\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json\r\n\r\n"
    )
    .ok()?;
    let mut buf = String::new();
    s.read_to_string(&mut buf).ok()?;
    let (head, body) = buf.split_once("\r\n\r\n")?;
    if !head.starts_with("HTTP/1.") || !head.split(' ').nth(1).is_some_and(|c| c == "200") {
        return None;
    }
    let ids = model_ids(body);
    (!ids.is_empty()).then_some(ids)
}

fn run(argv: &[String]) -> Result<(), String> {
    let o = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("{}: {e}", argv[0]))?;
    if o.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
        let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
        Err(if err.is_empty() { out } else { err })
    }
}

/// Turns the agent on: the model first (waits for it to load), then Hermes pointed at it, then
/// the gateway. `say` gets progress lines. Blocking: call it from a thread.
pub fn up(cfg: &AgentCfg, say: &mut dyn FnMut(String)) -> Result<(), String> {
    let hermes = hermes_bin().ok_or_else(|| {
        crate::i18n::tr(
            "Hermes Agent is not installed (Install button or numapilot agent install).",
        )
        .to_string()
    })?;
    let hermes = hermes.to_string_lossy().to_string();
    let list = sources();
    let src = pick(cfg, &list).ok_or_else(|| {
        crate::i18n::tr(
            "No local LLM to use: add a local server or choose a model for the llama.cpp AI server.",
        )
        .to_string()
    })?;
    let mut ids = list_models(src.port);
    if ids.is_none() {
        say(crate::tf!("Turning on {}...", "Ligando o {}...", src.label));
        run(&src.up)?;
        let t = Instant::now();
        while ids.is_none() && t.elapsed() < MODEL_WAIT {
            std::thread::sleep(Duration::from_secs(2));
            ids = list_models(src.port);
        }
    }
    let ids = ids.ok_or_else(|| {
        crate::tf!(
            "{} did not answer on port {} (see its log).",
            "O {} não respondeu na porta {} (veja o log dele).",
            src.label,
            src.port
        )
    })?;
    let model = if cfg.model.trim().is_empty() {
        ids[0].clone()
    } else {
        cfg.model.trim().to_string()
    };
    say(crate::tf!(
        "Hermes Agent → {model} ({})",
        "Hermes Agent → {model} ({})",
        src.label
    ));
    for a in config_argvs(&hermes, &src.base_url(), &model) {
        run(&a)?;
    }
    if !running() {
        run(&gateway_argv(&hermes, cfg.port))?;
    }
    Ok(())
}

/// Turns the agent off. The model stays on (it has its own button).
pub fn down() -> Result<(), String> {
    if running() { run(&down_argv()) } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localsrv::LocalServer;

    fn lab(model: &str) -> LabSettings {
        let mut l = LabSettings {
            values: Default::default(),
        };
        l.set("LLM_PORT", "8080");
        l.set("LLM_MODEL", model);
        l
    }

    fn srv(name: &str, port: u16) -> LocalServer {
        LocalServer {
            name: name.into(),
            command: "exec strata serve".into(),
            port,
            about: String::new(),
            exclusive: true,
        }
    }

    #[test]
    fn sources_are_the_llm_server_and_the_local_servers() {
        let local = [srv("Qwen4 (Strata)", 8000), srv("ComfyUI", 8188)];
        let v = sources_from(&lab("qwen.gguf"), &local);
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].key, "llm");
        assert_eq!(v[0].up[1..], ["llm", "up"]);
        assert_eq!(v[1].key, "srv:qwen4-strata");
        assert_eq!(v[1].base_url(), "http://127.0.0.1:8000/v1");
        // turning a local server on goes through its own on/off (exclusive ones go off first)
        assert_eq!(v[1].up, local[0].up_argv(&local));
        // no model chosen for llama.cpp: not offered
        assert_eq!(sources_from(&lab(""), &local).len(), 2);
        let mut cfg = AgentCfg {
            source: "srv:comfyui".into(),
            ..Default::default()
        };
        assert_eq!(pick(&cfg, &v).unwrap().port, 8188);
        cfg.source = "srv:gone".into();
        assert_eq!(pick(&cfg, &v).unwrap().key, "llm");
    }

    #[test]
    fn gateway_is_a_transient_unit_never_enabled() {
        let v = gateway_argv("/home/x/.local/bin/hermes", 9120);
        assert_eq!(v[0], "systemd-run");
        assert!(v.contains(&format!("--unit={UNIT}")));
        assert!(v.contains(&"--collect".to_string()));
        assert!(!v.iter().any(|x| x == "enable" || x == "install"));
        assert!(v.ends_with(&[
            "gateway".into(),
            "run".into(),
            "--external-supervisor".into(),
            "--listen".into(),
            "127.0.0.1:9120".into()
        ]));
        assert_eq!(down_argv().last().unwrap(), &format!("{UNIT}.service"));
    }

    #[test]
    fn hermes_points_at_the_local_endpoint() {
        let v = config_argvs("hermes", "http://127.0.0.1:8080/v1", "qwen4");
        assert_eq!(v.len(), 3);
        assert_eq!(v[0][3..], ["model.provider", "custom"]);
        assert_eq!(v[1][4], "http://127.0.0.1:8080/v1");
        assert_eq!(v[2][3..], ["model.default", "qwen4"]);
    }

    #[test]
    fn model_ids_from_openai_and_llama_cpp_answers() {
        assert_eq!(
            model_ids(r#"{"object":"list","data":[{"id":"Qwen4-35B-A3B"},{"id":"b"}]}"#),
            ["Qwen4-35B-A3B", "b"]
        );
        assert_eq!(
            model_ids(r#"{"models":[{"name":"m.gguf","model":"m.gguf"}]}"#),
            ["m.gguf"]
        );
        assert!(model_ids("not json").is_empty());
    }

    #[test]
    fn model_list_from_a_real_socket() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut c, _) = l.accept().unwrap();
            let mut b = [0u8; 512];
            let _ = c.read(&mut b);
            let _ = c.write_all(
                b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"data\":[{\"id\":\"qwen4\"}]}",
            );
        });
        assert_eq!(list_models(port).unwrap(), ["qwen4"]);
    }

    #[test]
    fn saved_choices_round_trip() {
        let c = AgentCfg {
            source: "llm".into(),
            model: String::new(),
            port: 9200,
        };
        assert_eq!(from_str(&to_string(&c)), c);
        assert_eq!(from_str("port = 80").port, DEFAULT_PORT);
        assert_eq!(from_str("broken [").port, DEFAULT_PORT);
        assert!(install_script().contains("--skip-setup"));
    }
}
