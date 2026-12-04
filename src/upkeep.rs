//! System upkeep (ideas from Linux Toys' system update, done the careful way): a pacman lock
//! left behind, a reboot pending after a kernel update, packages nothing needs anymore,
//! Flatpak updates per installation, plus the leftovers from `installed` (menu shortcuts of
//! removed programs, data of uninstalled Flatpak apps).
//!
//! Nothing here changes the system by itself: each fix is a script for the terminal, where
//! pacman asks before removing anything (never `--noconfirm`, never `--overwrite`).

use std::path::{Path, PathBuf};
use std::process::Command;

pub const PACMAN_LOCK: &str = "/var/lib/pacman/db.lck";

/// Programs that hold the pacman database while they work.
const PACKAGE_MANAGERS: &[&str] = &[
    "pacman",
    "paru",
    "yay",
    "pamac",
    "pamac-daemon",
    "packagekitd",
    "makepkg",
    "pikaur",
    "aura",
];

#[derive(Debug, Clone, PartialEq)]
pub enum Lock {
    Free,
    /// Someone is installing or updating right now.
    Busy(String),
    /// The lock file is there but no package manager is running (a crash or a power cut).
    Stale,
}

fn proc_dir() -> PathBuf {
    std::env::var_os("NUMAPILOT_PROC")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/proc"))
}

/// The package manager running now, if any.
pub fn package_manager_running(proc: &Path) -> Option<String> {
    for e in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        if !e
            .file_name()
            .to_string_lossy()
            .bytes()
            .all(|b| b.is_ascii_digit())
        {
            continue;
        }
        let comm = crate::util::read_trim(e.path().join("comm")).unwrap_or_default();
        if PACKAGE_MANAGERS.contains(&comm.as_str()) {
            return Some(comm);
        }
    }
    None
}

pub fn lock_state(lock: &Path, proc: &Path) -> Lock {
    if !lock.exists() {
        return Lock::Free;
    }
    match package_manager_running(proc) {
        Some(p) => Lock::Busy(p),
        None => Lock::Stale,
    }
}

pub fn pacman_lock() -> Lock {
    if !crate::containers::which("pacman") {
        return Lock::Free;
    }
    lock_state(Path::new(PACMAN_LOCK), &proc_dir())
}

/// Running kernel and the ones installed, when the running one is gone from `modules`
/// (Arch removes the old kernel's modules on update: until a reboot, new USB devices,
/// file systems and so on may not load).
pub fn kernel_replaced(modules: &Path, running: &str) -> Option<(String, Vec<String>)> {
    if running.is_empty() || !modules.is_dir() || modules.join(running).is_dir() {
        return None;
    }
    let mut all: Vec<String> = std::fs::read_dir(modules)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("vmlinuz").exists() || e.path().join("modules.dep").exists())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    all.sort();
    // the same flavor as the running one ("7.3.6-1-cachyos" → "7.3.7-1-cachyos", not the LTS)
    let flavor = |r: &str| r.splitn(3, '-').nth(2).unwrap_or("").to_string();
    let same: Vec<String> = all
        .iter()
        .filter(|r| flavor(r) == flavor(running))
        .cloned()
        .collect();
    Some((
        running.to_string(),
        if same.is_empty() { all } else { same },
    ))
}

/// Why a reboot is pending, if it is.
pub fn reboot_pending() -> Option<String> {
    let running = crate::util::read_trim("/proc/sys/kernel/osrelease").unwrap_or_default();
    let (run, inst) = kernel_replaced(Path::new("/usr/lib/modules"), &running)?;
    Some(crate::tf!(
        "the kernel was updated: running {run}, installed {}",
        "o kernel foi atualizado: rodando {run}, instalado {}",
        if inst.is_empty() {
            "?".to_string()
        } else {
            inst.join(", ")
        }
    ))
}

/// Packages installed as a dependency that nothing needs anymore (`pacman -Qdtq`), with the
/// size of each; the system's essential packages are left out.
pub fn orphan_packages() -> Vec<(String, u64)> {
    if !crate::containers::which("pacman") {
        return vec![];
    }
    let Ok(o) = Command::new("pacman")
        .args(["-Qdtq"])
        .env("LC_ALL", "C")
        .output()
    else {
        return vec![];
    };
    // exits 1 when there are none
    let names: Vec<String> = String::from_utf8_lossy(&o.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty() && !crate::origin::essential_pkg(l))
        .collect();
    if names.is_empty() {
        return vec![];
    }
    let info = Command::new("pacman")
        .arg("-Qi")
        .args(&names)
        .env("LC_ALL", "C")
        .output()
        .map(|o| crate::installed::parse_pacman_qi(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();
    names
        .into_iter()
        .map(|n| {
            let s = info.get(&n).map(|i| i.size).unwrap_or(0);
            (n, s)
        })
        .collect()
}

fn q(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Script that removes the orphan packages (pacman lists them and asks before removing).
pub fn remove_orphans_script(pkgs: &[String]) -> String {
    let list: Vec<String> = pkgs.iter().map(|p| q(p)).collect();
    format!("sudo pacman -Rns {}", list.join(" "))
}

/// Script that deletes a stale pacman lock, checking again that nothing is running.
pub fn unlock_script() -> String {
    let names = PACKAGE_MANAGERS.join("|");
    format!(
        "if pgrep -x '{names}' >/dev/null; then echo 'A package manager is running: wait for it to finish.'; exit 1; fi; sudo rm -f {PACMAN_LOCK}"
    )
}

/// Script that updates Flatpak apps and runtimes one installation at a time, naming the refs:
/// a plain `flatpak update` also refreshes every remote's metadata first and fails as a whole
/// when one remote is broken. The metadata is refreshed afterwards, best-effort.
pub fn flatpak_update_script() -> String {
    [
        "for scope in --user --system; do",
        "  refs=$(flatpak $scope list --columns=ref 2>/dev/null)",
        "  [ -n \"$refs\" ] || continue",
        "  echo \"==> flatpak $scope\"",
        "  flatpak $scope update -y --noninteractive $refs || echo \"(failed: flatpak $scope)\"",
        "  for r in $(flatpak $scope remotes --columns=name 2>/dev/null); do flatpak $scope update --appstream \"$r\" >/dev/null 2>&1 || true; done",
        "done",
    ]
    .join("\n")
}

/// Script that removes the Flatpak runtimes nothing uses, per installation (Flatpak lists them
/// and asks before removing).
pub fn unused_runtimes_script() -> String {
    "for scope in --user --system; do echo \"==> flatpak $scope\"; flatpak $scope uninstall --unused || true; done".into()
}

/// Everything the upkeep panel shows (takes a second or two: run it in a thread).
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub lock: Option<Lock>,
    pub reboot: Option<String>,
    pub orphans: Vec<(String, u64)>,
    pub has_flatpak: bool,
    pub shortcuts: Vec<crate::installed::Orphan>,
    pub leftovers: Vec<crate::installed::Leftover>,
    /// Flatpak runtimes no installed app uses (an estimate).
    pub runtimes: Vec<crate::installed::Runtime>,
}

pub fn report() -> Report {
    Report {
        lock: Some(pacman_lock()),
        reboot: reboot_pending(),
        orphans: orphan_packages(),
        has_flatpak: crate::containers::which("flatpak"),
        shortcuts: crate::installed::orphan_shortcuts(),
        leftovers: crate::installed::flatpak_leftovers(),
        runtimes: crate::installed::flatpak_unused_runtimes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("np-upkeep-{n}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn lock() {
        let d = tmp("lock");
        let proc = d.join("proc");
        std::fs::create_dir_all(proc.join("42")).unwrap();
        std::fs::write(proc.join("42/comm"), "bash\n").unwrap();
        let lck = d.join("db.lck");
        assert_eq!(lock_state(&lck, &proc), Lock::Free);
        std::fs::write(&lck, "").unwrap();
        assert_eq!(lock_state(&lck, &proc), Lock::Stale);
        std::fs::create_dir_all(proc.join("77")).unwrap();
        std::fs::write(proc.join("77/comm"), "paru\n").unwrap();
        assert_eq!(lock_state(&lck, &proc), Lock::Busy("paru".into()));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn kernel() {
        let d = tmp("kernel");
        std::fs::create_dir_all(d.join("6.18.1-1-cachyos")).unwrap();
        std::fs::create_dir_all(d.join("6.12.9-1-cachyos-lts")).unwrap();
        std::fs::write(d.join("6.12.9-1-cachyos-lts/vmlinuz"), "").unwrap();
        std::fs::write(d.join("6.18.1-1-cachyos/vmlinuz"), "").unwrap();
        assert_eq!(kernel_replaced(&d, "6.18.1-1-cachyos"), None);
        let (run, inst) = kernel_replaced(&d, "6.17.9-2-cachyos").unwrap();
        assert_eq!(run, "6.17.9-2-cachyos");
        assert_eq!(inst, vec!["6.18.1-1-cachyos".to_string()]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn scripts_ask_before_removing() {
        let s = remove_orphans_script(&["a".into(), "b'c".into()]);
        assert_eq!(s, "sudo pacman -Rns 'a' 'b'\\''c'");
        assert!(!s.contains("noconfirm"));
        assert!(unlock_script().contains("pgrep"));
        assert!(flatpak_update_script().contains("--user --system"));
    }
}
