//! Local AI servers that are a command of this PC (AI server tab, "Local servers"): an engine
//! outside the llama.cpp container, such as Strata or ComfyUI. Each saved entry is a button that
//! turns it on as a transient systemd user unit and off again. Transient units do not survive a
//! reboot and are never enabled, so the PC always starts with all of them off.
//!
//! Saved in ~/.config/gfx906-lab/local-servers.toml.

use crate::labcfg::cfg_dir;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LocalServer {
    pub name: String,
    /// Shell command that stays in the foreground while the server runs.
    pub command: String,
    /// Port that answers once it is ready.
    pub port: u16,
    /// What it is, in the user's own words (shown next to the button).
    #[serde(default)]
    pub about: String,
    /// Fills the card: turning it on first turns off the other ones marked like this.
    #[serde(default)]
    pub exclusive: bool,
}

impl LocalServer {
    /// systemd user unit name.
    pub fn unit(&self) -> String {
        format!("numapilot-srv-{}", crate::launchers::slug(&self.name))
    }

    /// Commands that turn it on, in order: the other exclusive servers go off first, so the
    /// card's memory is free when this one loads.
    pub fn up_argvs(&self, all: &[LocalServer]) -> Vec<Vec<String>> {
        let mut v = Vec::new();
        if self.exclusive {
            for o in all
                .iter()
                .filter(|o| o.exclusive && o.unit() != self.unit())
            {
                v.push(o.down_argv());
            }
        }
        v.push(
            [
                "systemd-run",
                "--user",
                &format!("--unit={}", self.unit()),
                "--collect",
                &format!("--description=numapilot AI: {}", self.name),
                "-p",
                "TimeoutStopSec=30",
                "sh",
                "-c",
                &self.command,
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        );
        v
    }

    /// The same as one command, for the interface's job panel.
    pub fn up_argv(&self, all: &[LocalServer]) -> Vec<String> {
        let mut cmds = self.up_argvs(all);
        let last = cmds.pop().unwrap_or_default();
        if cmds.is_empty() {
            return last;
        }
        let units: Vec<String> = cmds.iter().filter_map(|c| c.last().cloned()).collect();
        // units that are not loaded make `systemctl stop` fail: that is the normal case
        let mut v: Vec<String> = vec![
            "sh".into(),
            "-c".into(),
            format!(
                "systemctl --user stop {} 2>/dev/null; exec \"$@\"",
                units.join(" ")
            ),
            "sh".into(),
        ];
        v.extend(last);
        v
    }

    pub fn down_argv(&self) -> Vec<String> {
        vec![
            "systemctl".into(),
            "--user".into(),
            "stop".into(),
            format!("{}.service", self.unit()),
        ]
    }

    pub fn log_argv(&self) -> Vec<String> {
        vec![
            "journalctl".into(),
            "--user".into(),
            "-u".into(),
            format!("{}.service", self.unit()),
            "-n".into(),
            "100".into(),
            "--no-pager".into(),
        ]
    }

    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    pub fn check(&self) -> Result<(), String> {
        if crate::launchers::slug(&self.name).is_empty() || self.command.trim().is_empty() {
            return Err(crate::i18n::tr("a local server needs a name and a command").into());
        }
        if self.port < 1024 {
            return Err(crate::i18n::tr("choose a port from 1024 up").into());
        }
        Ok(())
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct File {
    #[serde(default, rename = "server")]
    servers: Vec<LocalServer>,
}

pub fn path() -> PathBuf {
    cfg_dir().join("local-servers.toml")
}

pub fn from_str(s: &str) -> Result<Vec<LocalServer>, String> {
    toml::from_str::<File>(s)
        .map(|f| {
            f.servers
                .into_iter()
                .filter(|s| s.check().is_ok())
                .collect()
        })
        .map_err(|e| e.to_string())
}

pub fn to_string(list: &[LocalServer]) -> String {
    format!(
        "# Local AI servers (numapilot, AI server tab). Only started by hand.\n{}",
        toml::to_string(&File {
            servers: list.to_vec()
        })
        .unwrap_or_default()
    )
}

/// The saved servers; a missing file is an empty list, a broken one an error (so that saving
/// does not erase it).
pub fn load() -> Result<Vec<LocalServer>, String> {
    match std::fs::read_to_string(path()) {
        Ok(s) => from_str(&s).map_err(|e| format!("{}: {e}", path().display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", path().display())),
    }
}

pub fn save(list: &[LocalServer]) -> std::io::Result<()> {
    std::fs::create_dir_all(cfg_dir())?;
    std::fs::write(path(), to_string(list))
}

/// Adds the server, or replaces the one with the same unit name.
pub fn upsert(list: &mut Vec<LocalServer>, s: LocalServer) {
    match list.iter_mut().find(|x| x.unit() == s.unit()) {
        Some(x) => *x = s,
        None => list.push(s),
    }
}

/// Which of them are on (one `systemctl` call).
pub fn running(list: &[LocalServer]) -> Vec<bool> {
    if list.is_empty() {
        return Vec::new();
    }
    let out = std::process::Command::new("systemctl")
        .args(["--user", "is-active"])
        .args(list.iter().map(|s| format!("{}.service", s.unit())))
        .output();
    let text = out
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();
    let mut states = text
        .lines()
        .map(|l| matches!(l.trim(), "active" | "activating" | "deactivating"));
    list.iter()
        .map(|_| states.next().unwrap_or(false))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn srv(name: &str, exclusive: bool) -> LocalServer {
        LocalServer {
            name: name.into(),
            command: "exec engine serve --port 8080".into(),
            port: 8080,
            about: String::new(),
            exclusive,
        }
    }

    #[test]
    fn starts_as_a_transient_unit_never_enabled() {
        let s = srv("Qwen4 (Strata)", false);
        let v = s.up_argv(std::slice::from_ref(&s));
        assert_eq!(v[0], "systemd-run");
        assert!(v.contains(&"--unit=numapilot-srv-qwen4-strata".to_string()));
        assert!(v.contains(&"--collect".to_string()));
        assert!(!v.iter().any(|x| x.contains("enable")));
        assert_eq!(v.last().unwrap(), &s.command);
        assert_eq!(
            s.down_argv().last().unwrap(),
            "numapilot-srv-qwen4-strata.service"
        );
    }

    #[test]
    fn an_exclusive_server_turns_the_other_exclusive_ones_off() {
        let all = [
            srv("Qwen4", true),
            srv("ComfyUI", true),
            srv("Voice", false),
        ];
        let cmds = all[0].up_argvs(&all);
        assert_eq!(cmds.len(), 2);
        assert_eq!(cmds[0], all[1].down_argv());
        let one = all[0].up_argv(&all);
        assert_eq!(one[0], "sh");
        assert!(one[2].contains("stop numapilot-srv-comfyui.service"));
        assert!(!one[2].contains("voice") && !one[2].contains("qwen4"));
        assert!(one.contains(&"systemd-run".to_string()));
        assert_eq!(all[2].up_argvs(&all).len(), 1);
    }

    #[test]
    fn round_trip_replace_and_broken_file() {
        let mut list = vec![srv("Qwen4", true)];
        assert_eq!(from_str(&to_string(&list)).unwrap(), list);
        let mut n = srv("qwen4", true);
        n.port = 9000;
        upsert(&mut list, n);
        assert_eq!((list.len(), list[0].port), (1, 9000));
        assert!(from_str("[[server]\nname").is_err());
        assert!(srv("!!", false).check().is_err());
    }
}
