//! Everything installed on this PC, from every source, under the name people know it by
//! ("Firefox", "Visual Studio Code"), not the package or executable name: menu shortcuts of
//! packages, AUR, Flatpak, Snap and AppImages, Steam games, and the tools with no menu entry
//! (packages installed on purpose, npm, pipx, cargo, community programs).
//!
//! The same app installed from two sources (pacman and Flatpak, say) is one entry with both
//! sources, and removal goes through the source that really owns it (`origin::uninstall_plan`).
//! The last scan is kept in `~/.cache/numapilot/installed.json` so the list shows up at once
//! and is refreshed in the background (idea from Linux Toys' installed snapshot).
//!
//! Also here: leftover menu shortcuts whose program is gone (`orphan_shortcuts`), data of
//! uninstalled Flatpak apps (`flatpak_leftovers`) and the packages that others depend on to
//! keep working (`provider_blocker`).

use crate::origin::Source;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Kind {
    /// Has a menu entry (or is an AppImage).
    App,
    /// Steam game.
    Game,
    /// No menu entry: command line tools, libraries, runtimes.
    Tool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Origin {
    pub source: Source,
    pub version: Option<String>,
    /// Bytes on disk, when the source tells.
    pub size: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Name shown in the menu (in the system language).
    pub name: String,
    /// "Web browser", "Text editor"...
    pub generic: Option<String>,
    /// Comment or package description.
    pub summary: Option<String>,
    pub icon: Option<String>,
    pub kind: Kind,
    pub sources: Vec<Origin>,
    pub desktop: Option<PathBuf>,
    pub exec: Option<String>,
    /// Package names, ids, executable and keywords, lowercased, for the search.
    pub search: String,
}

impl Entry {
    /// Largest size among the sources (two sources = two copies, the largest counts).
    pub fn size(&self) -> Option<u64> {
        self.sources.iter().filter_map(|o| o.size).max()
    }

    /// Short names of the sources: "pacman", "AUR", "Flatpak"...
    pub fn labels(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = self.sources.iter().map(|o| label(&o.source)).collect();
        v.dedup();
        v
    }

    pub fn version(&self) -> Option<&str> {
        self.sources.iter().find_map(|o| o.version.as_deref())
    }
}

/// Short name of a source, for the filter and the source column.
pub fn label(s: &Source) -> &'static str {
    match s {
        Source::Pacman { aur: false, .. } => "pacman",
        Source::Pacman { aur: true, .. } => "AUR",
        Source::Flatpak { .. } => "Flatpak",
        Source::Snap { .. } => "Snap",
        Source::Steam { .. } => "Steam",
        Source::Launcher { launcher, .. } => match launcher.as_str() {
            "Heroic" => "Heroic",
            "Lutris" => "Lutris",
            "Bottles" => "Bottles",
            _ => crate::t2!("launcher", "lançador"),
        },
        Source::Uv { .. } => "uv",
        Source::PipUser { .. } => "pip",
        Source::Container { .. } => "container",
        Source::Npm { .. } => "npm",
        Source::Pipx { .. } => "pipx",
        Source::Cargo { .. } => "cargo",
        Source::Numapilot { .. } => "numapilot",
        Source::Manual { paths, .. }
            if paths
                .first()
                .is_some_and(|p| p.to_string_lossy().to_lowercase().ends_with(".appimage")) =>
        {
            "AppImage"
        }
        Source::Manual { .. } => crate::t2!("file", "arquivo"),
        Source::Unknown => "?",
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Snapshot {
    /// Unix time of the scan.
    pub at: u64,
    pub entries: Vec<Entry>,
}

/// "1.4 GB" / "350 MB" / "12 kB"
pub fn fmt_size(b: u64) -> String {
    let f = b as f64;
    if f >= 1073741824.0 {
        format!("{:.1} GB", f / 1073741824.0)
    } else if f >= 1048576.0 {
        format!("{:.0} MB", f / 1048576.0)
    } else {
        format!("{:.0} kB", f / 1024.0)
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn cache_file() -> PathBuf {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".cache"))
        .join("numapilot/installed.json")
}

/// The last scan, at once (no program is run).
pub fn load_cached() -> Option<Snapshot> {
    serde_json::from_str(&std::fs::read_to_string(cache_file()).ok()?).ok()
}

fn save(s: &Snapshot) {
    let f = cache_file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Ok(t) = serde_json::to_string(s) {
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(tmp, f);
        }
    }
}

/// Output of a command in the C locale (stable texts and numbers), or None if it failed.
fn run_c(cmd: &str, args: &[&str]) -> Option<String> {
    let o = Command::new(cmd)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    o.status
        .success()
        .then(|| String::from_utf8_lossy(&o.stdout).to_string())
}

// ---------------------------------------------------------------- pacman

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PkgInfo {
    pub version: String,
    pub description: String,
    pub size: u64,
    pub explicit: bool,
}

/// "1.50 MiB" → bytes (pacman and flatpak sizes).
pub fn parse_size(s: &str) -> Option<u64> {
    let mut it = s.split_whitespace();
    let n: f64 = it.next()?.replace(',', ".").parse().ok()?;
    let mult = match it.next().unwrap_or("B").trim_end_matches('/') {
        "B" | "bytes" => 1.0,
        "KiB" => 1024.0,
        "MiB" => 1048576.0,
        "GiB" => 1073741824.0,
        "TiB" => 1099511627776.0,
        "kB" | "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        _ => return None,
    };
    Some((n * mult) as u64)
}

/// `LC_ALL=C pacman -Qi` (all the installed packages) → name → info.
pub fn parse_pacman_qi(text: &str) -> BTreeMap<String, PkgInfo> {
    let mut out = BTreeMap::new();
    let mut name = String::new();
    let mut info = PkgInfo::default();
    let mut key = String::new();
    let flush = |name: &mut String, info: &mut PkgInfo, out: &mut BTreeMap<String, PkgInfo>| {
        if !name.is_empty() {
            out.insert(std::mem::take(name), std::mem::take(info));
        }
    };
    for l in text.lines() {
        if l.trim().is_empty() {
            flush(&mut name, &mut info, &mut out);
            continue;
        }
        let (k, v) = match l.split_once(" : ") {
            Some((k, v)) if !l.starts_with(' ') => (k.trim().to_string(), v.trim()),
            _ => {
                // continuation line of a long field
                if key == "Description" {
                    info.description.push(' ');
                    info.description.push_str(l.trim());
                }
                continue;
            }
        };
        key = k;
        match key.as_str() {
            "Name" => {
                flush(&mut name, &mut info, &mut out);
                name = v.to_string();
            }
            "Version" => info.version = v.to_string(),
            "Description" => info.description = v.to_string(),
            "Installed Size" => info.size = parse_size(v).unwrap_or(0),
            "Install Reason" => info.explicit = v.starts_with("Explicitly"),
            _ => {}
        }
    }
    flush(&mut name, &mut info, &mut out);
    out
}

/// `LC_ALL=C pacman -Qo FILE...` → file → package.
pub fn parse_pacman_qo(text: &str) -> BTreeMap<PathBuf, String> {
    text.lines()
        .filter_map(|l| {
            let (f, rest) = l.split_once(" is owned by ")?;
            Some((
                PathBuf::from(f),
                rest.split_whitespace().next()?.to_string(),
            ))
        })
        .collect()
}

fn pacman_owners(files: &[PathBuf]) -> BTreeMap<PathBuf, String> {
    let mut out = BTreeMap::new();
    if files.is_empty() || !crate::containers::which("pacman") {
        return out;
    }
    for chunk in files.chunks(400) {
        let mut c = Command::new("pacman");
        c.arg("-Qo")
            .args(chunk)
            .env("LC_ALL", "C")
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        // exits 1 when some file has no owner: the others are still in stdout
        if let Ok(o) = c.output() {
            out.extend(parse_pacman_qo(&String::from_utf8_lossy(&o.stdout)));
        }
    }
    out
}

struct Pacman {
    info: BTreeMap<String, PkgInfo>,
    foreign: BTreeSet<String>,
}

impl Pacman {
    fn load() -> Pacman {
        let info = run_c("pacman", &["-Qi"])
            .map(|t| parse_pacman_qi(&t))
            .unwrap_or_default();
        let foreign = run_c("pacman", &["-Qqm"])
            .map(|t| t.lines().map(|l| l.trim().to_string()).collect())
            .unwrap_or_default();
        Pacman { info, foreign }
    }

    fn origin(&self, pkg: &str) -> Origin {
        let i = self.info.get(pkg);
        Origin {
            source: Source::Pacman {
                pkg: pkg.to_string(),
                aur: self.foreign.contains(pkg),
                version: i.map(|i| i.version.clone()).unwrap_or_default(),
            },
            version: i.map(|i| i.version.clone()),
            size: i.map(|i| i.size).filter(|s| *s > 0),
        }
    }
}

// ---------------------------------------------------------------- Flatpak and Snap

#[derive(Debug, Clone, PartialEq)]
pub struct FlatpakApp {
    pub id: String,
    pub name: String,
    pub version: String,
    pub user: bool,
    pub size: Option<u64>,
}

/// `flatpak list --app --columns=application,name,version,installation,size`
pub fn parse_flatpak_list(text: &str) -> Vec<FlatpakApp> {
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let id = f.first()?.trim();
            if id.is_empty() || !id.contains('.') {
                return None;
            }
            Some(FlatpakApp {
                id: id.to_string(),
                name: f.get(1).map(|s| s.trim()).unwrap_or(id).to_string(),
                version: f.get(2).map(|s| s.trim()).unwrap_or("").to_string(),
                user: f.get(3).is_some_and(|s| s.trim() == "user"),
                size: f.get(4).and_then(|s| parse_size(s.trim())),
            })
        })
        .collect()
}

/// Installed Flatpak apps; None if Flatpak could not be asked (not installed = empty list).
pub fn flatpak_apps() -> Option<Vec<FlatpakApp>> {
    if !crate::containers::which("flatpak") {
        return Some(vec![]);
    }
    run_c(
        "flatpak",
        &[
            "list",
            "--app",
            "--columns=application,name,version,installation,size",
        ],
    )
    .map(|t| parse_flatpak_list(&t))
}

/// `snap list` → (name, version)
pub fn parse_snap_list(text: &str) -> Vec<(String, String)> {
    text.lines()
        .skip(1)
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            Some((f.next()?.to_string(), f.next().unwrap_or("").to_string()))
        })
        .collect()
}

fn snaps() -> Option<Vec<(String, String)>> {
    if !crate::containers::which("snap") {
        return Some(vec![]);
    }
    run_c("snap", &["list"]).map(|t| parse_snap_list(&t))
}

/// Snaps that are platform pieces, not apps.
fn snap_runtime(name: &str) -> bool {
    matches!(name, "snapd" | "bare" | "gtk-common-themes")
        || name.starts_with("core")
        || name.starts_with("gnome-")
        || name.starts_with("kde-frameworks")
        || name.starts_with("mesa-")
}

// ---------------------------------------------------------------- names

/// "Foo_Bar-1.2.3-x86_64.AppImage" → "Foo Bar"
pub fn appimage_name(file: &str) -> String {
    let base = crate::util::basename(file);
    let stem = if base.to_lowercase().ends_with(".appimage") {
        &base[..base.len() - ".appimage".len()]
    } else {
        base
    };
    let mut words: Vec<&str> = vec![];
    for w in stem.split(['-', '_', ' ']) {
        let lw = w.to_lowercase();
        let version = lw
            .trim_start_matches('v')
            .starts_with(|c: char| c.is_ascii_digit());
        let arch = matches!(
            lw.as_str(),
            "x86" | "64" | "x86_64" | "amd64" | "x64" | "linux" | "aarch64" | "arm64" | "appimage"
        );
        if !words.is_empty() && (version || arch) {
            break;
        }
        if !w.is_empty() {
            words.push(w);
        }
    }
    if words.is_empty() {
        return stem.to_string();
    }
    words.join(" ")
}

/// Menu name without the packaging suffixes that launchers such as EmuDeck add
/// ("RPCS3 AppImage", "Ryujinx Binary").
pub fn display_name(name: &str) -> String {
    let mut n = name.trim().to_string();
    for suffix in [" AppImage", " Binary", " (AppImage)", " (numapilot)"] {
        if n.len() > suffix.len() && n.to_lowercase().ends_with(&suffix.to_lowercase()) {
            n.truncate(n.len() - suffix.len());
        }
    }
    n.trim().to_string()
}

/// How much a name looks like a product name: capitals and spaces, no underscores.
fn name_score(n: &str) -> i32 {
    let mut sc = 0;
    if n.chars().next().is_some_and(char::is_uppercase) {
        sc += 2;
    }
    if n.contains(' ') {
        sc += 1;
    }
    if n.contains('_') || n.contains('(') {
        sc -= 2;
    }
    sc
}

/// Name for matching the same app across shortcuts and files: lowercase letters and digits,
/// without "AppImage", "Qt" and the like ("PCSX2 Qt" = "pcsx2-v2.2.0.AppImage").
pub fn match_name(name: &str) -> String {
    let n = display_name(name).to_lowercase();
    let words: Vec<&str> = n
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !matches!(*w, "qt" | "appimage" | "binary" | "emu"))
        .collect();
    words.concat()
}

/// Field in the system language (Key[pt_BR], Key[pt]) or the plain one.
fn local_field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let lang = std::env::var("LC_MESSAGES")
        .ok()
        .filter(|l| !l.is_empty())
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default();
    let full = lang.split('.').next().unwrap_or("");
    let short = full.split('_').next().unwrap_or("");
    [full, short]
        .iter()
        .filter(|l| !l.is_empty() && **l != "C")
        .find_map(|l| crate::apps::dget(text, &format!("{key}[{l}]")))
        .or_else(|| crate::apps::dget(text, key))
        .filter(|v| !v.is_empty())
}

/// Desktop Entry field codes (%U, %f...) are not part of the command.
fn strip_field_codes(exec: &str) -> String {
    let mut out = String::new();
    let mut it = exec.chars().peekable();
    while let Some(c) = it.next() {
        if c == '%' {
            match it.peek() {
                Some('%') => {
                    out.push('%');
                    it.next();
                }
                Some(_) => {
                    it.next();
                }
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "numapilot run [options] -- program args" → "program args"
fn strip_numapilot(exec: &str) -> String {
    let first = exec.split_whitespace().next().unwrap_or("");
    if crate::util::basename(first.trim_matches('"')) == "numapilot"
        && let Some((_, rest)) = exec.split_once(" -- ")
    {
        return rest.to_string();
    }
    exec.to_string()
}

// ---------------------------------------------------------------- scan

struct Desk {
    file: PathBuf,
    name: String,
    generic: Option<String>,
    summary: Option<String>,
    icon: Option<String>,
    keywords: String,
    exec: String,
    flatpak: Option<String>,
    snap: Option<String>,
    appimage: Option<PathBuf>,
    /// Exported from a distrobox: (container, program).
    container: Option<(String, String)>,
}

/// "distrobox-enter -n box -- /usr/bin/gimp %U" → ("box", "gimp")
pub fn distrobox_export(exec: &str) -> Option<(String, String)> {
    let toks = crate::origin::split_command(exec);
    let i = toks.iter().position(|t| {
        let b = crate::util::basename(t);
        b == "distrobox-enter" || b == "distrobox"
    })?;
    let rest = &toks[i + 1..];
    let mut name = None;
    let mut it = rest.iter();
    while let Some(t) = it.next() {
        match t.as_str() {
            "-n" | "--name" => name = it.next().cloned(),
            "--" => break,
            _ => {}
        }
    }
    let app = it
        .find(|t| !t.starts_with('-'))
        .map(|t| crate::util::basename(t).to_string())?;
    Some((name?, app))
}

fn read_desktops() -> Vec<Desk> {
    let mut seen = BTreeSet::new();
    let mut v = vec![];
    let h = home();
    for dir in crate::desktop::search_dirs() {
        let ds = dir.to_string_lossy().to_string();
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            if p.extension().is_none_or(|x| x != "desktop") {
                continue;
            }
            let f = p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            // the first in the list wins (the user's hides the system's)
            if !seen.insert(f.clone()) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(&p) else {
                continue;
            };
            let d = |k| crate::apps::dget(&t, k);
            if d("NoDisplay") == Some("true")
                || d("Hidden") == Some("true")
                || d("Type").is_some_and(|x| x != "Application")
            {
                continue;
            }
            // numapilot's own launchers (saved choices, AI tools, containers): Shortcuts tab
            // numapilot's container and AI launchers ("numapilot-gui --open box-x")
            if d("X-Numapilot-Exec").is_none()
                && d("Exec").is_some_and(|e| {
                    let first = e.split_whitespace().next().unwrap_or("");
                    crate::util::basename(first.trim_matches('"')).starts_with("numapilot")
                        && e.contains("--open")
                })
            {
                continue;
            }
            let Some(exec) = d("X-Numapilot-Exec").or_else(|| d("Exec")) else {
                continue;
            };
            let exec = strip_field_codes(&strip_numapilot(exec));
            // Steam games with a menu shortcut come in through the Steam list
            if exec.contains("steam://rungameid/") {
                continue;
            }
            let stem = f.trim_end_matches(".desktop").to_string();
            let flatpak = d("X-Flatpak").map(String::from).or_else(|| {
                (ds.contains("/flatpak/exports/")).then(|| {
                    crate::origin::program_of(&exec)
                        .filter(|(k, _)| k == "flatpak")
                        .map(|(_, id)| id)
                        .unwrap_or_else(|| stem.clone())
                })
            });
            let snap = d("X-SnapInstanceName").map(String::from).or_else(|| {
                ds.contains("snapd")
                    .then(|| stem.split('_').next().unwrap_or(&stem).to_string())
            });
            let appimage = crate::origin::program_of(&exec)
                .map(|(_, p)| PathBuf::from(p))
                .filter(|p| p.to_string_lossy().to_lowercase().ends_with(".appimage"))
                .map(|p| {
                    if p.is_absolute() {
                        p
                    } else {
                        crate::origin::which(&p.to_string_lossy()).unwrap_or_else(|| h.join(p))
                    }
                });
            let raw = local_field(&t, "Name").unwrap_or(&stem);
            // AppImage tools write the app's real name apart ("lichii" → "Lichii")
            let raw = match d("X-AppImage-Name").filter(|n| !n.is_empty()) {
                Some(n) if !raw.chars().any(char::is_uppercase) => n,
                _ => raw,
            };
            let name = display_name(raw);
            let container = distrobox_export(&exec);
            v.push(Desk {
                file: p.clone(),
                generic: local_field(&t, "GenericName")
                    .filter(|g| *g != name)
                    .map(String::from),
                summary: local_field(&t, "Comment").map(String::from),
                icon: d("Icon").map(String::from),
                // the plain (English) names too: a search works in either language
                keywords: [
                    local_field(&t, "Keywords"),
                    d("Keywords"),
                    d("Name"),
                    d("GenericName"),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(";"),
                name,
                exec,
                container,
                flatpak,
                snap,
                appimage,
            });
        }
    }
    v
}

/// AppImages in the usual folders.
pub fn appimage_dirs() -> Vec<PathBuf> {
    let h = home();
    [
        "AppImages",
        "Applications",
        "Aplicativos",
        ".local/bin",
        "Downloads",
        "Applications/AppImages",
    ]
    .iter()
    .map(|d| h.join(d))
    .collect()
}

/// AppImages anywhere in the home folder (up to 4 levels, hidden and heavy folders skipped)
/// and in /opt, besides the usual folders.
fn loose_appimages() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![];
    let mut budget: u32 = 40_000;
    walk_appimages(&home(), 0, 4, &mut budget, &mut v);
    walk_appimages(Path::new("/opt"), 0, 2, &mut budget, &mut v);
    for d in appimage_dirs() {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_name()
                .to_string_lossy()
                .to_lowercase()
                .ends_with(".appimage")
                && p.is_file()
            {
                v.push(p);
            }
        }
    }
    v.sort();
    v.dedup();
    v
}

fn walk_appimages(dir: &Path, depth: u32, max: u32, budget: &mut u32, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let n = e.file_name().to_string_lossy().to_string();
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_dir() {
            let skip = n.starts_with('.')
                || matches!(
                    n.as_str(),
                    "node_modules"
                        | "steamapps"
                        | "Steam"
                        | "compatdata"
                        | "shadercache"
                        | "venv"
                        | "target"
                        | "drive_c"
                        | "site-packages"
                        | "__pycache__"
                );
            if !skip && depth < max {
                walk_appimages(&e.path(), depth + 1, max, budget, out);
            }
        } else if ft.is_file() && n.to_lowercase().ends_with(".appimage") {
            out.push(e.path());
        }
    }
}

fn file_size(p: &Path) -> Option<u64> {
    std::fs::metadata(p)
        .ok()
        .map(|m| m.len())
        .filter(|s| *s > 0)
}

fn search_blob(parts: &[&str]) -> String {
    parts
        .iter()
        .filter(|p| !p.is_empty())
        .map(|p| p.to_lowercase())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Source of a program outside the package manager (npm, pipx, cargo, community, file).
fn source_of_file(real: &Path, h: &Path) -> Source {
    if let Some(s) = crate::origin::source_from_path(real, h) {
        return s;
    }
    if real.starts_with(h.join(".cargo/bin")) {
        return Source::Cargo {
            krate: crate::util::basename(&real.to_string_lossy()).to_string(),
        };
    }
    Source::Manual {
        paths: vec![real.to_path_buf()],
        root: !real.starts_with(h),
    }
}

/// Merge entries of the same app installed from different sources (same name, same kind).
pub fn merge(entries: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = vec![];
    for e in entries {
        // several shortcuts of the same AppImage or file (one made by numapilot, one by the
        // app itself...): one entry, under the best-looking name
        if let [one] = e.sources.as_slice()
            && matches!(one.source, Source::Manual { .. })
            && let Some(prev) = out
                .iter_mut()
                .find(|p| p.kind == e.kind && p.sources.iter().any(|o| o.source == one.source))
        {
            if name_score(&e.name) > name_score(&prev.name) {
                prev.name = e.name.clone();
            }
            prev.search = format!("{}\n{}", prev.search, e.search);
            if prev.summary.is_none() {
                prev.summary = e.summary;
            }
            continue;
        }
        let key = match_name(&e.name);
        if let Some(prev) = out.iter_mut().find(|p| {
            p.kind == e.kind
                && !key.is_empty()
                && match_name(&p.name) == key
                && e.sources.iter().all(|s| {
                    p.sources.iter().all(|ps| {
                        std::mem::discriminant(&ps.source) != std::mem::discriminant(&s.source)
                    })
                })
        }) {
            prev.sources.extend(e.sources);
            prev.search = format!("{}\n{}", prev.search, e.search);
            if prev.summary.is_none() {
                prev.summary = e.summary;
            }
            continue;
        }
        out.push(e);
    }
    out
}

/// Scans every source (takes ~1 s) and saves the result for the next time.
pub fn scan() -> Snapshot {
    let h = home();
    let pac = Pacman::load();
    let flat = flatpak_apps().unwrap_or_default();
    let snap_list = snaps().unwrap_or_default();
    // shortcuts whose program is gone are not installed apps (the upkeep panel lists them)
    let flat_ids: BTreeSet<String> = flat.iter().map(|f| f.id.clone()).collect();
    let snap_ids: BTreeSet<String> = snap_list.iter().map(|s| s.0.clone()).collect();
    let user_dir = crate::desktop::user_dir();
    let desks: Vec<Desk> = read_desktops()
        .into_iter()
        .filter(|d| {
            !d.file.starts_with(&user_dir)
                || orphan_reason(&d.file, Some(&flat_ids), Some(&snap_ids)).is_none()
        })
        .collect();

    // who owns each shortcut: the .desktop file itself, else the program it starts
    let mut ask: Vec<PathBuf> = desks
        .iter()
        .filter(|d| {
            d.flatpak.is_none() && d.snap.is_none() && d.appimage.is_none() && d.container.is_none()
        })
        .filter(|d| !d.file.starts_with(&h))
        .map(|d| d.file.clone())
        .collect();
    let mut exe_of: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();
    for d in &desks {
        if d.flatpak.is_some() || d.snap.is_some() || d.appimage.is_some() || d.container.is_some()
        {
            continue;
        }
        if let Some((_, prog)) = crate::origin::program_of(&d.exec)
            && let Some(link) = crate::origin::which(&prog)
        {
            let real = std::fs::canonicalize(&link).unwrap_or(link);
            ask.push(real.clone());
            exe_of.insert(d.file.clone(), real);
        }
    }
    ask.sort();
    ask.dedup();
    let owner = pacman_owners(&ask);

    let mut entries = vec![];
    let mut used_pkgs: BTreeSet<String> = BTreeSet::new();
    let mut used_flatpaks: BTreeSet<String> = BTreeSet::new();
    let mut used_snaps: BTreeSet<String> = BTreeSet::new();
    let mut used_appimages: BTreeSet<PathBuf> = BTreeSet::new();
    for d in desks {
        let exe = exe_of.get(&d.file);
        let mut ids: Vec<String> = vec![];
        let origin = if let Some((name, app)) = &d.container {
            ids.push(name.clone());
            Origin {
                source: Source::Container {
                    engine: "distrobox".into(),
                    name: name.clone(),
                    export: Some(app.clone()),
                },
                version: None,
                size: None,
            }
        } else if let Some(id) = &d.flatpak {
            used_flatpaks.insert(id.clone());
            ids.push(id.clone());
            let f = flat.iter().find(|f| &f.id == id);
            Origin {
                source: Source::Flatpak {
                    id: id.clone(),
                    user: f
                        .map(|f| f.user)
                        .unwrap_or_else(|| h.join(".local/share/flatpak/app").join(id).exists()),
                },
                version: f.map(|f| f.version.clone()).filter(|v| !v.is_empty()),
                size: f.and_then(|f| f.size),
            }
        } else if let Some(name) = &d.snap {
            used_snaps.insert(name.clone());
            ids.push(name.clone());
            Origin {
                source: Source::Snap { name: name.clone() },
                version: snap_list.iter().find(|s| &s.0 == name).map(|s| s.1.clone()),
                size: None,
            }
        } else if let Some(p) = &d.appimage {
            used_appimages.insert(p.clone());
            Origin {
                source: Source::Manual {
                    paths: vec![p.clone()],
                    root: !p.starts_with(&h),
                },
                version: None,
                size: file_size(p),
            }
        } else if let Some(pkg) = owner
            .get(&d.file)
            .or_else(|| exe.and_then(|e| owner.get(e)))
        {
            used_pkgs.insert(pkg.clone());
            ids.push(pkg.clone());
            pac.origin(pkg)
        } else if let Some(real) = exe {
            Origin {
                source: source_of_file(real, &h),
                version: None,
                size: file_size(real),
            }
        } else {
            Origin {
                source: Source::Unknown,
                version: None,
                size: None,
            }
        };
        let summary = d.summary.clone().or_else(|| match &origin.source {
            Source::Pacman { pkg, .. } => pac
                .info
                .get(pkg)
                .map(|i| i.description.clone())
                .filter(|s| !s.is_empty()),
            _ => None,
        });
        let exe_name = crate::origin::program_of(&d.exec)
            .map(|(_, p)| crate::util::basename(&p).to_string())
            .unwrap_or_default();
        let file_stem = d
            .file
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let search = search_blob(&[
            &d.name,
            d.generic.as_deref().unwrap_or(""),
            summary.as_deref().unwrap_or(""),
            &d.keywords,
            &exe_name,
            &file_stem,
            &ids.join(" "),
            label(&origin.source),
        ]);
        entries.push(Entry {
            name: d.name,
            generic: d.generic,
            summary,
            icon: d.icon,
            kind: Kind::App,
            sources: vec![origin],
            desktop: Some(d.file),
            exec: Some(d.exec),
            search,
        });
    }

    // Flatpak apps with no menu entry
    for f in flat.iter().filter(|f| !used_flatpaks.contains(&f.id)) {
        entries.push(Entry {
            name: f.name.clone(),
            generic: None,
            summary: None,
            icon: None,
            kind: Kind::App,
            sources: vec![Origin {
                source: Source::Flatpak {
                    id: f.id.clone(),
                    user: f.user,
                },
                version: Some(f.version.clone()).filter(|v| !v.is_empty()),
                size: f.size,
            }],
            desktop: None,
            exec: Some(format!("flatpak run {}", f.id)),
            search: search_blob(&[&f.name, &f.id, "flatpak"]),
        });
    }
    // snaps with no menu entry
    for (name, ver) in snap_list.iter().filter(|s| !used_snaps.contains(&s.0)) {
        entries.push(Entry {
            name: name.clone(),
            generic: None,
            summary: None,
            icon: None,
            kind: if snap_runtime(name) {
                Kind::Tool
            } else {
                Kind::App
            },
            sources: vec![Origin {
                source: Source::Snap { name: name.clone() },
                version: Some(ver.clone()),
                size: None,
            }],
            desktop: None,
            exec: None,
            search: search_blob(&[name, "snap"]),
        });
    }
    // AppImages not integrated into the menu
    for p in loose_appimages() {
        if used_appimages.contains(&p) {
            continue;
        }
        let file = p.to_string_lossy().to_string();
        let name = appimage_name(&file);
        // started by a menu shortcut through a launcher script (EmuDeck): the same app
        let key = match_name(&name);
        let origin = Origin {
            source: Source::Manual {
                paths: vec![p.clone()],
                root: false,
            },
            version: None,
            size: file_size(&p),
        };
        if !key.is_empty()
            && let Some(e) = entries.iter_mut().find(|e| {
                e.kind == Kind::App
                    && match_name(&e.name) == key
                    && e.sources.iter().all(|o| o.source != origin.source)
            })
        {
            if matches!(e.sources.as_slice(), [o] if matches!(o.source, Source::Manual { .. } | Source::Unknown))
            {
                // the shortcut's own "source" was the launcher script: the AppImage is the app
                e.sources = vec![origin];
            } else {
                e.sources.push(origin);
            }
            continue;
        }
        entries.push(Entry {
            search: search_blob(&[&name, crate::util::basename(&file), "appimage"]),
            name,
            generic: None,
            summary: None,
            icon: None,
            kind: Kind::App,
            sources: vec![Origin {
                source: Source::Manual {
                    paths: vec![p.clone()],
                    root: !p.starts_with(home()),
                },
                version: None,
                size: file_size(&p),
            }],
            desktop: None,
            exec: Some(file),
        });
    }
    // games of other launchers, containers
    entries.extend(launcher_games(&h));
    entries.extend(containers());
    // Steam games
    for (id, name) in crate::steam::installed_games() {
        entries.push(Entry {
            search: search_blob(&[&name, &id, "steam"]),
            name,
            generic: None,
            summary: None,
            icon: None,
            kind: Kind::Game,
            sources: vec![Origin {
                source: Source::Steam { appid: id.clone() },
                version: None,
                size: crate::steam::game_size(&id),
            }],
            desktop: None,
            exec: Some(format!("steam steam://rungameid/{id}")),
        });
    }
    // packages installed on purpose that have no menu entry
    for (pkg, i) in pac
        .info
        .iter()
        .filter(|(p, i)| i.explicit && !used_pkgs.contains(*p))
    {
        entries.push(Entry {
            name: pkg.clone(),
            generic: None,
            summary: Some(i.description.clone()).filter(|s| !s.is_empty()),
            icon: None,
            kind: Kind::Tool,
            sources: vec![pac.origin(pkg)],
            desktop: None,
            exec: None,
            search: search_blob(&[
                pkg,
                &i.description,
                if pac.foreign.contains(pkg) {
                    "aur"
                } else {
                    "pacman"
                },
            ]),
        });
    }
    for (src, name) in user_tools(&h) {
        let l = label(&src);
        entries.push(Entry {
            search: search_blob(&[&name, l]),
            name,
            generic: None,
            summary: None,
            icon: None,
            kind: Kind::Tool,
            sources: vec![Origin {
                size: match &src {
                    Source::Numapilot { dir } => {
                        Some(crate::origin::dir_size(dir, &mut 20_000)).filter(|s| *s > 0)
                    }
                    _ => None,
                },
                source: src,
                version: None,
            }],
            desktop: None,
            exec: None,
        });
    }

    let mut entries = merge(entries);
    entries.sort_by(|a, b| {
        a.kind
            .cmp(&b.kind)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let s = Snapshot { at: now, entries };
    save(&s);
    s
}

/// npm, pipx and cargo packages and community programs of this user.
fn user_tools(h: &Path) -> Vec<(Source, String)> {
    let mut v = vec![];
    if crate::containers::which("npm")
        && let Some(t) = run_c("npm", &["ls", "-g", "--depth=0", "--parseable"])
    {
        for l in t.lines().skip(1) {
            if let Some(rest) = l.split("/node_modules/").last() {
                let pkg = rest.trim().to_string();
                if !pkg.is_empty() && !matches!(pkg.as_str(), "npm" | "corepack") {
                    v.push((Source::Npm { pkg: pkg.clone() }, pkg));
                }
            }
        }
    }
    if crate::containers::which("pipx")
        && let Some(t) = run_c("pipx", &["list", "--short"])
    {
        for l in t.lines() {
            if let Some(pkg) = l.split_whitespace().next() {
                v.push((Source::Pipx { pkg: pkg.into() }, pkg.into()));
            }
        }
    }
    if crate::containers::which("uv")
        && let Some(t) = run_c("uv", &["tool", "list"])
    {
        for (tool, _) in parse_uv_tools(&t) {
            v.push((Source::Uv { tool: tool.clone() }, tool));
        }
    }
    if let Some(t) = run_c(
        "python3",
        &[
            "-m",
            "pip",
            "list",
            "--user",
            "--format=json",
            "--disable-pip-version-check",
        ],
    ) && let Ok(serde_json::Value::Array(a)) = serde_json::from_str(&t)
    {
        for p in a {
            if let Some(n) = p["name"].as_str() {
                v.push((Source::PipUser { pkg: n.into() }, n.into()));
            }
        }
    }
    if h.join(".cargo/bin").is_dir()
        && crate::containers::which("cargo")
        && let Some(t) = run_c("cargo", &["install", "--list"])
    {
        for l in t.lines().filter(|l| !l.starts_with(' ')) {
            if let Some(krate) = l.split_whitespace().next() {
                v.push((
                    Source::Cargo {
                        krate: krate.into(),
                    },
                    krate.into(),
                ));
            }
        }
    }
    let com = h.join(".local/share/numapilot/comunidade");
    for e in std::fs::read_dir(com).into_iter().flatten().flatten() {
        if e.path().is_dir() {
            let n = e.file_name().to_string_lossy().to_string();
            v.push((Source::Numapilot { dir: e.path() }, n));
        }
    }
    v
}

/// Search by name, generic name, description, keywords, package, id, executable or source
/// (every word has to match; case-insensitive).
pub fn matches(e: &Entry, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.split_whitespace().all(|w| e.search.contains(w))
}

/// What `origin::uninstall_plan` needs for one source of an entry.
pub fn trace_of(e: &Entry, o: &Origin) -> crate::origin::Trace {
    let h = home();
    let mut names: Vec<String> = vec![e.name.to_lowercase().replace(' ', "-")];
    match &o.source {
        Source::Pacman { pkg, .. } => names.push(pkg.clone()),
        Source::Flatpak { id, .. } => names.push(id.clone()),
        Source::Npm { pkg } => names.push(pkg.trim_start_matches('@').replace('/', "-")),
        Source::Pipx { pkg } => names.push(pkg.clone()),
        Source::Cargo { krate } => names.push(krate.clone()),
        Source::Snap { name } => names.push(name.clone()),
        _ => {}
    }
    if let Some((_, p)) = e.exec.as_deref().and_then(crate::origin::program_of) {
        names.push(
            crate::util::basename(&p)
                .trim_end_matches(".AppImage")
                .to_lowercase(),
        );
    }
    names.sort();
    names.dedup();
    let exe = match &o.source {
        Source::Manual { paths, .. } => paths.first().cloned(),
        _ => None,
    };
    // a shortcut made by hand for a loose file (not owned by a package) goes with it
    let file = e.desktop.clone().filter(|d| {
        d.starts_with(&h) && matches!(o.source, Source::Manual { .. } | Source::Numapilot { .. })
    });
    crate::origin::Trace {
        file,
        file_pkg: None,
        app_dir: exe
            .as_deref()
            .and_then(|x| crate::origin::app_dir_of(x, &h)),
        exe,
        description: e.summary.clone(),
        size: o.size,
        configs: if matches!(o.source, Source::Steam { .. }) {
            vec![]
        } else {
            crate::origin::config_dirs(&names, &h)
        },
        source: o.source.clone(),
    }
}

// ---------------------------------------------------------------- leftovers

#[derive(Debug, Clone, PartialEq)]
pub struct Orphan {
    pub file: PathBuf,
    pub name: String,
    pub reason: String,
}

/// An `.AppImage` path that disappeared but has a sibling of the same app (renamed by an
/// update, "Foo-1.2" → "Foo-1.3"): the shortcut is not an orphan.
fn appimage_sibling(missing: &Path) -> bool {
    let n = missing
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    if !n.to_lowercase().ends_with(".appimage") {
        return false;
    }
    let want = appimage_name(&n).to_lowercase();
    let Some(dir) = missing.parent() else {
        return false;
    };
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let f = e.file_name().to_string_lossy().to_string();
            f.to_lowercase().ends_with(".appimage") && appimage_name(&f).to_lowercase() == want
        })
}

/// Why a user's .desktop shortcut no longer opens anything, or None if it does (or it cannot
/// be told safely: wrappers such as `env`, `sh -c` and `wine` are left alone).
pub fn orphan_reason(
    file: &Path,
    flatpaks: Option<&BTreeSet<String>>,
    snaps: Option<&BTreeSet<String>>,
) -> Option<String> {
    let meta = std::fs::symlink_metadata(file).ok()?;
    if meta.file_type().is_symlink() && !file.exists() {
        return Some(crate::i18n::tr("broken link").into());
    }
    let t = std::fs::read_to_string(file).ok()?;
    let d = |k| crate::apps::dget(&t, k);
    if d("Type").is_some_and(|x| x != "Application") {
        return None;
    }
    if let Some(te) = d("TryExec").filter(|x| !x.is_empty()) {
        let p = Path::new(te);
        if p.is_absolute() {
            if !p.exists() && !appimage_sibling(p) {
                return Some(crate::tf!("{te} no longer exists", "{te} não existe mais"));
            }
        } else if crate::origin::which(te).is_none() {
            return Some(crate::tf!(
                "the program {te} is not installed",
                "o programa {te} não está instalado"
            ));
        }
    }
    let exec = strip_field_codes(&strip_numapilot(
        d("X-Numapilot-Exec").or_else(|| d("Exec"))?,
    ));
    let toks = crate::origin::split_command(&exec);
    let first = toks.first()?.clone();
    let base = crate::util::basename(&first).to_string();
    if base == "flatpak" {
        if let Some((_, id)) = crate::origin::program_of(&exec)
            && let Some(set) = flatpaks
            && !set.contains(&id)
        {
            return Some(crate::tf!(
                "the Flatpak {id} was uninstalled",
                "o Flatpak {id} foi desinstalado"
            ));
        }
        return None;
    }
    if base == "snap" && toks.get(1).is_some_and(|a| a == "run") {
        if let Some(name) = toks
            .get(2)
            .map(|n| n.split('.').next().unwrap_or(n).to_string())
            && let Some(set) = snaps
            && !set.contains(&name)
        {
            return Some(crate::tf!(
                "the Snap {name} was removed",
                "o Snap {name} foi removido"
            ));
        }
        return None;
    }
    if matches!(base.as_str(), "env" | "sh" | "bash" | "zsh" | "wine") {
        return None;
    }
    let p = Path::new(&first);
    if p.is_absolute() && !p.exists() && !appimage_sibling(p) {
        return Some(crate::tf!(
            "{first} no longer exists",
            "{first} não existe mais"
        ));
    }
    None
}

fn installed_sets() -> (Option<BTreeSet<String>>, Option<BTreeSet<String>>) {
    let flat = flatpak_apps().map(|v| v.into_iter().map(|f| f.id).collect());
    let snap = snaps().map(|v| v.into_iter().map(|s| s.0).collect());
    (flat, snap)
}

/// Shortcuts in ~/.local/share/applications whose program is gone (Flatpak or Snap
/// uninstalled, file deleted). The system's own folders are never touched.
pub fn orphan_shortcuts() -> Vec<Orphan> {
    let (flat, snap) = installed_sets();
    let mut v = vec![];
    let dir = crate::desktop::user_dir();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return v;
    };
    let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    files.sort();
    for f in files {
        if f.extension().is_none_or(|x| x != "desktop") {
            continue;
        }
        if let Some(reason) = orphan_reason(&f, flat.as_ref(), snap.as_ref()) {
            let name = std::fs::read_to_string(&f)
                .ok()
                .and_then(|t| local_field(&t, "Name").map(String::from))
                .unwrap_or_else(|| {
                    f.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string()
                });
            v.push(Orphan {
                file: f,
                name,
                reason,
            });
        }
    }
    v
}

/// Deletes the given orphan shortcuts (only files inside the user's applications folder).
pub fn clean_orphans(list: &[Orphan]) -> Result<usize, String> {
    let dir = crate::desktop::user_dir();
    let mut n = 0;
    for o in list {
        if o.file.parent() != Some(dir.as_path()) {
            continue;
        }
        std::fs::remove_file(&o.file).map_err(|e| format!("{}: {e}", o.file.display()))?;
        crate::log::info(&format!(
            "removed orphan shortcut {} ({})",
            o.file.display(),
            o.reason
        ));
        n += 1;
    }
    if n > 0 && crate::containers::which("update-desktop-database") {
        let _ = Command::new("update-desktop-database").arg(&dir).output();
    }
    Ok(n)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Leftover {
    pub id: String,
    pub dir: PathBuf,
    pub size: u64,
}

/// Data folders (~/.var/app/ID) of Flatpak apps that are no longer installed.
/// Empty when Flatpak could not be asked (never guesses).
pub fn flatpak_leftovers() -> Vec<Leftover> {
    let base = home().join(".var/app");
    let Ok(rd) = std::fs::read_dir(&base) else {
        return vec![];
    };
    let Some(apps) = flatpak_apps() else {
        return vec![];
    };
    let installed: BTreeSet<String> = apps.into_iter().map(|f| f.id).collect();
    let mut v: Vec<Leftover> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|id| id.contains('.') && !installed.contains(id))
        .map(|id| {
            let dir = base.join(&id);
            Leftover {
                size: crate::origin::dir_size(&dir, &mut 50_000),
                id,
                dir,
            }
        })
        .collect();
    v.sort_by_key(|l| std::cmp::Reverse(l.size));
    v
}

/// Deletes leftover data folders (only directly inside ~/.var/app, and only if the app is
/// still not installed).
pub fn remove_leftovers(ids: &[String]) -> Result<usize, String> {
    let base = home().join(".var/app");
    let installed: BTreeSet<String> = flatpak_apps()
        .ok_or_else(|| crate::i18n::tr("could not ask Flatpak what is installed").to_string())?
        .into_iter()
        .map(|f| f.id)
        .collect();
    let mut n = 0;
    for id in ids {
        if id.is_empty() || id.contains('/') || id.starts_with('.') || installed.contains(id) {
            continue;
        }
        let d = base.join(id);
        if d.is_dir() {
            std::fs::remove_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
            crate::log::info(&format!("removed leftover Flatpak data {}", d.display()));
            n += 1;
        }
    }
    Ok(n)
}

// ---------------------------------------------------------------- providers

/// Why removing this package would leave other installed things stranded (the Flatpak or
/// Snap runtime with apps still installed, the only AUR helper with AUR packages), if so.
pub fn provider_blocker(pkg: &str) -> Option<String> {
    match pkg {
        "flatpak" => {
            let n = flatpak_apps().map(|v| v.len()).unwrap_or(0);
            (n > 0).then(|| {
                crate::tf!(
                    "{n} Flatpak apps are still installed: remove them first",
                    "ainda há {n} apps Flatpak instalados: remova eles antes"
                )
            })
        }
        "snapd" => {
            let n = snaps()
                .map(|v| v.iter().filter(|s| !snap_runtime(&s.0)).count())
                .unwrap_or(0);
            (n > 0).then(|| {
                crate::tf!(
                    "{n} Snaps are still installed: remove them first",
                    "ainda há {n} Snaps instalados: remova eles antes"
                )
            })
        }
        _ => {
            let helper = ["paru", "yay"]
                .into_iter()
                .find(|h| pkg == *h || pkg.starts_with(&format!("{h}-")))?;
            let other = if helper == "paru" { "yay" } else { "paru" };
            if crate::containers::which(other) {
                return None;
            }
            let n = run_c("pacman", &["-Qqm"])
                .map(|t| {
                    t.lines()
                        .filter(|l| !l.trim().is_empty() && !l.starts_with(helper))
                        .count()
                })
                .unwrap_or(0);
            (n > 0).then(|| {
                crate::tf!(
                    "it is the only AUR helper and {n} AUR packages would get no more updates",
                    "é o único ajudante do AUR e {n} pacotes do AUR ficariam sem atualização"
                )
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("1.50 MiB"), Some(1572864));
        assert_eq!(parse_size("12.0 kB"), Some(12000));
        assert_eq!(parse_size("2,5 GB"), Some(2_500_000_000));
        assert_eq!(parse_size("0.00 B"), Some(0));
        assert_eq!(parse_size("lots"), None);
    }

    #[test]
    fn pacman_info() {
        let t = "Name            : firefox\nVersion         : 140.0-1\nDescription     : Fast, Private & Safe Web Browser\n\
                 Installed Size  : 250.10 MiB\nInstall Reason  : Explicitly installed\n\n\
                 Name            : nss\nVersion         : 3.1-1\nDescription     : Network Security\n\
                 Installed Size  : 4.00 MiB\nInstall Reason  : Installed as a dependency for another package\n";
        let m = parse_pacman_qi(t);
        assert_eq!(m.len(), 2);
        assert!(m["firefox"].explicit);
        assert!(!m["nss"].explicit);
        assert_eq!(m["firefox"].version, "140.0-1");
        assert_eq!(m["nss"].size, 4 * 1048576);
        let o = parse_pacman_qo(
            "/usr/share/applications/firefox.desktop is owned by firefox 140.0-1\n",
        );
        assert_eq!(
            o.get(Path::new("/usr/share/applications/firefox.desktop"))
                .map(String::as_str),
            Some("firefox")
        );
    }

    #[test]
    fn flatpak_and_snap() {
        let f = parse_flatpak_list(
            "org.mozilla.firefox\tFirefox\t140.0\tsystem\t280.1 MB\ncom.x.Y\tY\t\tuser\t1.0 GB\n",
        );
        assert_eq!(f.len(), 2);
        assert!(!f[0].user && f[1].user);
        assert_eq!(f[0].size, Some(280_100_000));
        let s = parse_snap_list("Name Version Rev\ncore22 2024 1\nspotify 1.2 80\n");
        assert_eq!(s.len(), 2);
        assert_eq!(s[1], ("spotify".into(), "1.2".into()));
    }

    #[test]
    fn appimage_names() {
        assert_eq!(
            appimage_name("/x/LM-Studio-0.3.5-x86_64.AppImage"),
            "LM Studio"
        );
        assert_eq!(appimage_name("Obsidian-1.7.7.AppImage"), "Obsidian");
        assert_eq!(appimage_name("cursor_v1.2_x64.appimage"), "cursor");
        assert_eq!(appimage_name("Foo.AppImage"), "Foo");
    }

    #[test]
    fn shortcuts_of_the_same_file_are_one_entry() {
        let f = || Source::Manual {
            paths: vec![PathBuf::from("/h/AppImages/longshot_launcher.appimage")],
            root: false,
        };
        let v = merge(vec![
            entry("longshot_launcher", f()),
            entry("Longshot Launcher", f()),
            entry("Longshot", f()),
        ]);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].name, "Longshot Launcher");
        assert_eq!(
            display_name("longshot_launcher (numapilot)"),
            "longshot_launcher"
        );
    }

    #[test]
    fn launcher_names() {
        assert_eq!(display_name("RPCS3 AppImage"), "RPCS3");
        assert_eq!(display_name("Ryujinx Binary"), "Ryujinx");
        assert_eq!(display_name("AppImage"), "AppImage");
        assert_eq!(
            match_name("PCSX2 Qt"),
            match_name(&appimage_name("pcsx2-v2.2.0-linux.AppImage"))
        );
        assert_eq!(match_name("ES-DE AppImage"), match_name("ES DE"));
        assert_ne!(match_name("Cemu"), match_name("Cemu (Proton)"));
    }

    #[test]
    fn field_codes() {
        assert_eq!(strip_field_codes("/usr/bin/x %U --y"), "/usr/bin/x --y");
        assert_eq!(strip_field_codes("echo 100%%"), "echo 100%");
    }

    fn entry(name: &str, src: Source) -> Entry {
        Entry {
            name: name.into(),
            generic: None,
            summary: None,
            icon: None,
            kind: Kind::App,
            sources: vec![Origin {
                source: src,
                version: None,
                size: None,
            }],
            desktop: None,
            exec: None,
            search: name.to_lowercase(),
        }
    }

    #[test]
    fn same_app_two_sources_is_one_entry() {
        let pac = Source::Pacman {
            pkg: "firefox".into(),
            aur: false,
            version: "1".into(),
        };
        let flat = Source::Flatpak {
            id: "org.mozilla.firefox".into(),
            user: false,
        };
        let v = merge(vec![
            entry("Firefox", pac.clone()),
            entry("firefox", flat),
            // two shortcuts of the same package stay two entries
            entry("Firefox", pac),
        ]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].labels(), vec!["pacman", "Flatpak"]);
        assert!(matches(&v[0], "FIRE"));
        assert!(!matches(&v[0], "fire chrome"));
    }

    #[test]
    fn orphan_shortcuts_are_found_conservatively() {
        let d = std::env::temp_dir().join(format!("np-orphan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let w = |n: &str, body: &str| {
            let p = d.join(n);
            std::fs::write(
                &p,
                format!("[Desktop Entry]\nType=Application\nName=X\n{body}\n"),
            )
            .unwrap();
            p
        };
        let flat: BTreeSet<String> = ["org.ok.App".to_string()].into();
        let snap: BTreeSet<String> = BTreeSet::new();
        let r = |p: &Path| orphan_reason(p, Some(&flat), Some(&snap));
        assert!(r(&w("a.desktop", "Exec=/nope/missing %U")).is_some());
        assert!(r(&w("b.desktop", "Exec=flatpak run org.gone.App")).is_some());
        assert!(r(&w("c.desktop", "Exec=flatpak run org.ok.App")).is_none());
        assert!(r(&w("d.desktop", "Exec=sh -c '/nope/x'")).is_none());
        assert!(r(&w("e.desktop", "Exec=snap run spotify")).is_some());
        assert!(r(&w("f.desktop", "Exec=/bin/sh")).is_none());
        // AppImage renamed by an update: a sibling of the same app keeps the shortcut
        std::fs::write(d.join("Foo-1.3-x86_64.AppImage"), "").unwrap();
        let old = d.join("Foo-1.2-x86_64.AppImage");
        assert!(r(&w("g.desktop", &format!("Exec={}", old.display()))).is_none());
        assert!(
            r(&w(
                "h.desktop",
                &format!("Exec={}", d.join("Bar-1.AppImage").display())
            ))
            .is_some()
        );
        // without knowing what Flatpak has, a Flatpak shortcut is never called an orphan
        assert!(orphan_reason(&d.join("b.desktop"), None, None).is_none());
        let _ = std::fs::remove_dir_all(&d);
    }
}

// ---------------------------------------------------------------- other launchers

/// `uv tool list` → (tool, version)
pub fn parse_uv_tools(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter(|l| !l.starts_with('-') && !l.starts_with(' ') && !l.trim().is_empty())
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            let name = it.next()?.to_string();
            let ver = it.next().unwrap_or("").trim_start_matches('v').to_string();
            (!name.contains(':')).then_some((name, ver))
        })
        .collect()
}

fn read_json(p: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(p).ok()?).ok()
}

/// Heroic's folder (native or Flatpak) and the command that opens it.
fn heroic_roots(h: &Path) -> Vec<(PathBuf, String)> {
    let mut v = vec![];
    let native = h.join(".config/heroic");
    if native.is_dir() {
        v.push((native, "heroic || xdg-open heroic://".to_string()));
    }
    let flat = h.join(".var/app/com.heroicgameslauncher.hgl/config/heroic");
    if flat.is_dir() {
        v.push((flat, "flatpak run com.heroicgameslauncher.hgl".to_string()));
    }
    v
}

/// Games installed by Heroic: (id, title, folder, size) from Legendary (Epic), GOG and Nile
/// (Amazon) lists.
pub fn heroic_games_in(root: &Path) -> Vec<(String, String, Option<PathBuf>, Option<u64>)> {
    let mut v = vec![];
    // Epic (Legendary): {"AppName": {"title", "install_path", "install_size"}}
    if let Some(serde_json::Value::Object(m)) =
        read_json(&root.join("legendaryConfig/legendary/installed.json"))
    {
        for (id, g) in m {
            let title = g["title"].as_str().unwrap_or(&id).to_string();
            v.push((
                id.clone(),
                title,
                g["install_path"].as_str().map(PathBuf::from),
                g["install_size"].as_u64(),
            ));
        }
    }
    // titles of the GOG and Amazon libraries, when cached
    let mut titles: BTreeMap<String, String> = BTreeMap::new();
    for f in [
        "store_cache/gog_library.json",
        "gog_store/library.json",
        "store_cache/nile_library.json",
    ] {
        if let Some(j) = read_json(&root.join(f)) {
            let list = j["games"]
                .as_array()
                .or(j.as_array())
                .cloned()
                .unwrap_or_default();
            for g in list {
                if let (Some(id), Some(t)) = (
                    g["app_name"].as_str().or(g["appName"].as_str()),
                    g["title"].as_str(),
                ) {
                    titles.insert(id.to_string(), t.to_string());
                }
            }
        }
    }
    let title_of = |id: &str, dir: Option<&PathBuf>| {
        titles.get(id).cloned().unwrap_or_else(|| {
            dir.and_then(|d| d.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| id.to_string())
        })
    };
    // GOG: {"installed": [{"appName", "install_path"}]}
    if let Some(j) = read_json(&root.join("gog_store/installed.json")) {
        for g in j["installed"].as_array().cloned().unwrap_or_default() {
            if let Some(id) = g["appName"].as_str() {
                let dir = g["install_path"].as_str().map(PathBuf::from);
                v.push((id.into(), title_of(id, dir.as_ref()), dir, None));
            }
        }
    }
    // Amazon (Nile): [{"id", "path"}]
    if let Some(serde_json::Value::Array(a)) =
        read_json(&root.join("nile_config/nile/installed.json"))
    {
        for g in a {
            if let Some(id) = g["id"].as_str() {
                let dir = g["path"].as_str().map(PathBuf::from);
                v.push((id.into(), title_of(id, dir.as_ref()), dir, None));
            }
        }
    }
    v
}

/// Lutris games marked installed: (slug, name, folder), from its database (sqlite3).
fn lutris_games(h: &Path) -> Vec<(String, String, Option<PathBuf>, String)> {
    let mut v = vec![];
    for (db, open) in [
        (h.join(".local/share/lutris/pga.db"), "lutris"),
        (
            h.join(".var/app/net.lutris.Lutris/data/lutris/pga.db"),
            "flatpak run net.lutris.Lutris",
        ),
    ] {
        if !db.is_file() || !crate::containers::which("sqlite3") {
            continue;
        }
        let Some(t) = run_c(
            "sqlite3",
            &[
                "-readonly",
                "-json",
                &db.to_string_lossy(),
                "select slug, name, directory from games where installed = 1",
            ],
        ) else {
            continue;
        };
        if let Ok(serde_json::Value::Array(a)) = serde_json::from_str(&t) {
            for g in a {
                if let (Some(slug), Some(name)) = (g["slug"].as_str(), g["name"].as_str()) {
                    let dir = g["directory"]
                        .as_str()
                        .filter(|d| !d.is_empty())
                        .map(PathBuf::from);
                    v.push((slug.into(), name.into(), dir, open.to_string()));
                }
            }
        }
    }
    v
}

/// Bottles (Wine prefixes): (name, folder, programs inside, command that opens Bottles).
fn bottles(h: &Path) -> Vec<(String, PathBuf, Vec<String>, String)> {
    let mut v = vec![];
    for (base, open) in [
        (h.join(".local/share/bottles/bottles"), "bottles"),
        (
            h.join(".var/app/com.usebottles.bottles/data/bottles/bottles"),
            "flatpak run com.usebottles.bottles",
        ),
    ] {
        for e in std::fs::read_dir(&base).into_iter().flatten().flatten() {
            let dir = e.path();
            let Ok(y) = std::fs::read_to_string(dir.join("bottle.yml")) else {
                continue;
            };
            let name = y
                .lines()
                .find_map(|l| l.strip_prefix("Name:"))
                .map(|n| n.trim().trim_matches('\'').trim_matches('"').to_string())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| e.file_name().to_string_lossy().to_string());
            let programs: Vec<String> = y
                .lines()
                .filter_map(|l| l.trim().strip_prefix("name:"))
                .map(|n| n.trim().trim_matches('\'').trim_matches('"').to_string())
                .filter(|n| !n.is_empty())
                .collect();
            v.push((name, dir, programs, open.to_string()));
        }
    }
    v
}

fn launcher_entry(
    launcher: &str,
    id: String,
    name: String,
    open: String,
    size: Option<u64>,
    summary: Option<String>,
) -> Entry {
    Entry {
        search: search_blob(&[&name, &id, launcher, summary.as_deref().unwrap_or("")]),
        name,
        generic: None,
        summary,
        icon: None,
        kind: Kind::Game,
        sources: vec![Origin {
            source: Source::Launcher {
                launcher: launcher.into(),
                id,
                open,
            },
            version: None,
            size,
        }],
        desktop: None,
        exec: None,
    }
}

/// Hydra's database folders (native/AppImage and Flatpak) and the command that opens it.
fn hydra_roots(h: &Path) -> Vec<(PathBuf, String)> {
    let mut v = vec![];
    for name in ["hydralauncher", "Hydra"] {
        let db = h.join(".config").join(name).join("hydra-db");
        if db.is_dir() {
            v.push((db, "hydralauncher || xdg-open hydralauncher://".to_string()));
        }
    }
    let flat = h.join(".var/app/gg.hydralauncher.hydra/config/hydralauncher/hydra-db");
    if flat.is_dir() {
        v.push((flat, "flatpak run gg.hydralauncher.hydra".to_string()));
    }
    v
}

/// Games of Hydra's library that are on the disk: (shop:id, title, folder). The library
/// (classic-level) keeps them under `!games!SHOP:ID` and the downloads under `!downloads!SHOP:ID`.
/// Games Hydra only imported from Steam or Epic are left out: they show up from those.
pub fn hydra_games_in(db: &Path) -> Vec<(String, String, Option<PathBuf>)> {
    let all = crate::leveldb::read_all(db);
    let json = |k: &[u8]| -> Option<serde_json::Value> { serde_json::from_slice(all.get(k)?).ok() };
    let mut v = vec![];
    for (k, raw) in all.range(b"!games!".to_vec()..b"!games\"".to_vec()) {
        let Ok(g) = serde_json::from_slice::<serde_json::Value>(raw) else {
            continue;
        };
        if g["isDeleted"].as_bool() == Some(true) {
            continue;
        }
        let id = String::from_utf8_lossy(&k[b"!games!".len()..]).to_string();
        let mut dl_key = b"!downloads!".to_vec();
        dl_key.extend_from_slice(id.as_bytes());
        let folder = json(&dl_key).and_then(|d| {
            let base = d["downloadPath"].as_str()?;
            let name = d["folderName"].as_str().filter(|n| !n.is_empty())?;
            Some(Path::new(base).join(name)).filter(|p| p.exists())
        });
        let exe = g["executablePath"]
            .as_str()
            .filter(|p| !p.is_empty())
            .map(PathBuf::from)
            .filter(|p| p.exists());
        if folder.is_none() && exe.is_none() {
            continue;
        }
        if folder.is_none() && matches!(g["source"].as_str(), Some("steam" | "epic")) {
            continue;
        }
        let dir = folder.or_else(|| exe.and_then(|e| e.parent().map(Path::to_path_buf)));
        let title = g["title"].as_str().unwrap_or(&id).to_string();
        v.push((id, title, dir));
    }
    v
}

/// Quiver Launcher's data folders: 4.x (`com.quiverlauncher.app`, shared with its Flatpak) and
/// 3.x (`QuiverLauncher`), with the command that opens it.
fn quiver_roots(h: &Path) -> Vec<(PathBuf, String)> {
    let open = "quiver-launcher || flatpak run com.quiverlauncher.QuiverLauncher";
    [
        h.join(".local/share/com.quiverlauncher.app"),
        h.join(".var/app/com.quiverlauncher.QuiverLauncher/data/com.quiverlauncher.app"),
        h.join(".local/share/QuiverLauncher"),
    ]
    .into_iter()
    .filter(|d| d.is_dir())
    .map(|d| (d, open.to_string()))
    .collect()
}

fn quiver_version(dir: &Path) -> Option<String> {
    [".quiver-version", "version.txt"]
        .iter()
        .find_map(|f| std::fs::read_to_string(dir.join(f)).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Apps (game ports, recompilations) installed by Quiver Launcher: (name, folder, version).
/// 4.x marks each installed folder with `.quiver-version` in its apps folder (`apps`, or the one
/// `apps-folder.json` names; console subfolders allowed); 3.x lists them in `apps.json`.
pub fn quiver_apps_in(data: &Path) -> Vec<(String, PathBuf, Option<String>)> {
    let mut v: Vec<(String, PathBuf, Option<String>)> = vec![];
    let apps = read_json(&data.join("apps-folder.json"))
        .and_then(|j| j["path"].as_str().map(PathBuf::from))
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| data.join("apps"));
    fn walk(dir: &Path, depth: u32, out: &mut Vec<(String, PathBuf, Option<String>)>) {
        for e in std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .take(500)
        {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            if p.join(".quiver-version").is_file() {
                let name = e.file_name().to_string_lossy().to_string();
                out.push((name, p.clone(), quiver_version(&p)));
            } else if depth > 0 {
                walk(&p, depth - 1, out);
            }
        }
    }
    walk(&apps, 2, &mut v);
    // 3.x: {"Apps": [{"Name", "InstallPath"?, "FolderName"?}]}, keys in any case
    let lib = ["apps.json", "games.json"]
        .iter()
        .find_map(|f| read_json(&data.join(f)));
    if let Some(lib) = lib {
        let get = |o: &serde_json::Value, k: &str| -> Option<serde_json::Value> {
            o.as_object()?
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(k))
                .map(|(_, v)| v.clone())
        };
        let text = |o: &serde_json::Value, k: &str| -> Option<String> {
            get(o, k)?
                .as_str()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        };
        let settings = read_json(&data.join("settings.json")).unwrap_or_default();
        let resolve = |p: &str| {
            let p = PathBuf::from(p);
            if p.is_absolute() { p } else { data.join(p) }
        };
        let folders: Vec<PathBuf> = text(&settings, "appsPath")
            .map(|p| resolve(&p))
            .into_iter()
            .chain([data.join("Apps")])
            .collect();
        for app in get(&lib, "apps")
            .and_then(|a| a.as_array().cloned())
            .unwrap_or_default()
        {
            let Some(name) = text(&app, "name") else {
                continue;
            };
            let own = text(&app, "installPath").map(|p| resolve(&p));
            let named = text(&app, "folderName")
                .into_iter()
                .flat_map(|f| folders.iter().map(move |d| d.join(&f)));
            let Some(dir) = own.into_iter().chain(named).find(|d| d.is_dir()) else {
                continue;
            };
            if v.iter().any(|(_, d, _)| *d == dir) {
                continue;
            }
            let version = quiver_version(&dir);
            v.push((name, dir, version));
        }
    }
    v
}

/// Games of Heroic (Epic, GOG, Amazon), Lutris, Hydra, Quiver Launcher and the bottles of Bottles.
fn launcher_games(h: &Path) -> Vec<Entry> {
    let mut v = vec![];
    for (root, open) in heroic_roots(h) {
        for (id, title, dir, size) in heroic_games_in(&root) {
            let size = size.filter(|s| *s > 0).or_else(|| {
                dir.as_deref()
                    .map(|d| crate::origin::dir_size(d, &mut 20_000))
                    .filter(|s| *s > 0)
            });
            v.push(launcher_entry(
                "Heroic",
                id,
                title,
                open.clone(),
                size,
                None,
            ));
        }
    }
    for (slug, name, dir, open) in lutris_games(h) {
        let size = dir
            .as_deref()
            .map(|d| crate::origin::dir_size(d, &mut 20_000))
            .filter(|s| *s > 0);
        v.push(launcher_entry("Lutris", slug, name, open, size, None));
    }
    for (db, open) in hydra_roots(h) {
        for (id, title, dir) in hydra_games_in(&db) {
            let size = dir
                .as_deref()
                .map(|d| crate::origin::dir_size(d, &mut 20_000))
                .filter(|s| *s > 0);
            v.push(launcher_entry("Hydra", id, title, open.clone(), size, None));
        }
    }
    for (data, open) in quiver_roots(h) {
        for (name, dir, version) in quiver_apps_in(&data) {
            let size = Some(crate::origin::dir_size(&dir, &mut 20_000)).filter(|s| *s > 0);
            let mut e = launcher_entry(
                "Quiver Launcher",
                dir.to_string_lossy().to_string(),
                name,
                open.clone(),
                size,
                None,
            );
            e.sources[0].version = version;
            v.push(e);
        }
    }
    for (name, dir, programs, open) in bottles(h) {
        let size = Some(crate::origin::dir_size(&dir, &mut 30_000)).filter(|s| *s > 0);
        let summary = (!programs.is_empty()).then(|| programs.join(", "));
        v.push(launcher_entry(
            "Bottles",
            dir.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            name,
            open,
            size,
            summary,
        ));
    }
    v
}

/// Containers of podman/docker (distrobox ones included), as tools.
fn containers() -> Vec<Entry> {
    use crate::containers::Kind as CK;
    let st = crate::labcfg::LabSettings::load();
    let (lab, llm) = (st.get("LAB_NAME"), st.get("LLM_NAME"));
    // podman and docker can both be there, each with its own containers
    let mut list: Vec<(String, crate::containers::Container)> = vec![];
    for eng in ["podman", "docker"] {
        if !crate::containers::which(eng) {
            continue;
        }
        let args: &[&str] = if eng == "podman" {
            &["ps", "-a", "--format", "json"]
        } else {
            &["ps", "-a", "--format", "{{json .}}"]
        };
        if let Some(out) = run_c(eng, args) {
            for c in crate::containers::parse_list(eng, &out, &lab, &llm) {
                list.push((eng.to_string(), c));
            }
        }
    }
    list.into_iter()
        .map(|(eng, c)| {
            let engine = match c.kind {
                CK::Lab | CK::Llm => "numapilot-lab".to_string(),
                _ if c.labels.keys().any(|k| k.starts_with("numapilot.app")) => {
                    "numapilot-box".to_string()
                }
                // other containers numapilot made (data science, automation...): their tabs
                _ if c.labels.keys().any(|k| k.starts_with("numapilot.")) => {
                    "numapilot-lab".to_string()
                }
                CK::Distrobox => "distrobox".to_string(),
                CK::Other => eng,
            };
            let name = c.name.clone();
            Entry {
                search: search_blob(&[&name, &c.image, "container", &engine]),
                summary: Some(c.image.clone()),
                name: crate::tf!("Container {}", "Container {}", c.name),
                generic: None,
                icon: None,
                kind: Kind::Tool,
                sources: vec![Origin {
                    source: Source::Container {
                        engine,
                        name,
                        export: None,
                    },
                    version: None,
                    size: None,
                }],
                desktop: None,
                exec: None,
            }
        })
        .collect()
}

// ---------------------------------------------------------------- Flatpak runtimes

#[derive(Debug, Clone, PartialEq)]
pub struct Runtime {
    pub id: String,
    pub branch: String,
    pub user: bool,
    pub size: u64,
}

/// Runtimes no installed app uses (an estimate: `flatpak uninstall --unused` decides and asks).
/// `runtimes`: `flatpak list --runtime --columns=application,branch,installation,size`;
/// `app_runtimes`: `flatpak list --app --columns=application,runtime`.
pub fn unused_runtimes(runtimes: &str, app_runtimes: &str) -> Vec<Runtime> {
    let mut used: BTreeSet<(String, String)> = BTreeSet::new();
    let mut apps: Vec<String> = vec![];
    for l in app_runtimes.lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if let Some(a) = f.first().filter(|a| !a.trim().is_empty()) {
            apps.push(a.trim().to_string());
        }
        // org.kde.Platform/x86_64/6.8
        if let Some(r) = f.get(1) {
            let p: Vec<&str> = r.trim().split('/').collect();
            if let (Some(id), Some(br)) = (p.first(), p.get(2)) {
                used.insert((id.to_string(), br.to_string()));
            }
        }
    }
    let mut v = vec![];
    for l in runtimes.lines() {
        let f: Vec<&str> = l.split('\t').map(str::trim).collect();
        let (Some(id), Some(branch)) = (f.first(), f.get(1)) else {
            continue;
        };
        // only base runtimes and SDKs: extensions (plugins, styles, Wine add-ons) are loaded
        // by apps in ways the list does not show, so they are never called unused here
        if id.is_empty() || !(id.ends_with(".Platform") || id.ends_with(".Sdk")) {
            continue;
        }
        let base_used = used
            .iter()
            .any(|(u, b)| (u == id && b == branch) || id.starts_with(&format!("{u}.")));
        // extensions of an app (Locale, Proton for Steam, plugins...)
        let app_ext = apps.iter().any(|a| id.starts_with(&format!("{a}.")));
        // extensions shared by every runtime (GL drivers, codecs, themes) are left alone
        let shared = id.contains(".GL.")
            || id.contains(".GL32.")
            || id.contains("openh264")
            || id.contains("ffmpeg")
            || id.contains("Codecs")
            || id.starts_with("org.gtk.Gtk3theme.")
            || id.ends_with(".Locale") && used.iter().any(|(u, _)| id.starts_with(u.as_str()));
        if base_used || app_ext || shared {
            continue;
        }
        v.push(Runtime {
            id: id.to_string(),
            branch: branch.to_string(),
            user: f.get(2).is_some_and(|s| *s == "user"),
            size: f.get(3).and_then(|s| parse_size(s)).unwrap_or(0),
        });
    }
    v
}

pub fn flatpak_unused_runtimes() -> Vec<Runtime> {
    if !crate::containers::which("flatpak") {
        return vec![];
    }
    let (Some(rt), Some(apps)) = (
        run_c(
            "flatpak",
            &[
                "list",
                "--runtime",
                "--columns=application,branch,installation,size",
            ],
        ),
        run_c(
            "flatpak",
            &["list", "--app", "--columns=application,runtime"],
        ),
    ) else {
        return vec![];
    };
    unused_runtimes(&rt, &apps)
}

#[cfg(test)]
mod more_tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("np-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A LevelDB write-ahead log with one batch of puts.
    fn level_log(seq: u64, puts: &[(String, String)]) -> Vec<u8> {
        let varint = |v: &mut Vec<u8>, mut n: usize| {
            while n >= 0x80 {
                v.push((n as u8) | 0x80);
                n >>= 7;
            }
            v.push(n as u8);
        };
        let mut r = seq.to_le_bytes().to_vec();
        r.extend((puts.len() as u32).to_le_bytes());
        for (k, v) in puts {
            r.push(1);
            varint(&mut r, k.len());
            r.extend(k.as_bytes());
            varint(&mut r, v.len());
            r.extend(v.as_bytes());
        }
        let mut f = vec![0, 0, 0, 0];
        f.extend((r.len() as u16).to_le_bytes());
        f.push(1);
        f.extend(r);
        f
    }

    #[test]
    fn hydra_games_on_disk() {
        let d = tmp("hydra");
        let db = d.join("hydra-db");
        std::fs::create_dir_all(&db).unwrap();
        let games = d.join("Games");
        std::fs::create_dir_all(games.join("Hollow Knight")).unwrap();
        std::fs::create_dir_all(games.join("Celeste")).unwrap();
        std::fs::write(games.join("Celeste/Celeste.exe"), "").unwrap();
        let g = |title: &str, extra: &str| {
            format!(
                r#"{{"title":"{title}","isDeleted":false,"objectId":"1","shop":"steam"{extra}}}"#
            )
        };
        let dl = |folder: &str| {
            format!(
                r#"{{"downloadPath":"{}","folderName":"{folder}","status":"complete"}}"#,
                games.display()
            )
        };
        let exe = games.join("Celeste/Celeste.exe");
        let puts = vec![
            ("!games!steam:367520".into(), g("Hollow Knight", "")),
            ("!downloads!steam:367520".into(), dl("Hollow Knight")),
            (
                "!games!custom:abc".into(),
                g(
                    "Celeste",
                    &format!(r#","executablePath":"{}""#, exe.display()),
                ),
            ),
            // only in the library, nothing on the disk
            ("!games!steam:1".into(), g("Wishlist", "")),
            // imported from Steam: Steam lists it
            (
                "!games!steam:2".into(),
                g(
                    "Imported",
                    &format!(r#","source":"steam","executablePath":"{}""#, exe.display()),
                ),
            ),
            (
                "!games!steam:3".into(),
                g("Gone", "").replace("false", "true"),
            ),
            ("!downloads!steam:3".into(), dl("Hollow Knight")),
        ];
        std::fs::write(db.join("000003.log"), level_log(1, &puts)).unwrap();
        let mut v = hydra_games_in(&db);
        v.sort();
        assert_eq!(
            v,
            vec![
                (
                    "custom:abc".into(),
                    "Celeste".into(),
                    Some(games.join("Celeste"))
                ),
                (
                    "steam:367520".into(),
                    "Hollow Knight".into(),
                    Some(games.join("Hollow Knight"))
                ),
            ]
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn quiver_apps_of_both_versions() {
        let d = tmp("quiver");
        // 4.x: apps/<console>/<app>/.quiver-version
        let sm64 = d.join("apps/N64/sm64ex");
        std::fs::create_dir_all(&sm64).unwrap();
        std::fs::write(sm64.join(".quiver-version"), "v2.1\n").unwrap();
        std::fs::create_dir_all(d.join("apps/not-an-app")).unwrap();
        // 3.x: apps.json with an app in Apps/<FolderName>
        std::fs::create_dir_all(d.join("Apps/Ship")).unwrap();
        std::fs::write(d.join("Apps/Ship/version.txt"), "9.0.0").unwrap();
        std::fs::write(
            d.join("apps.json"),
            r#"{"Apps":[{"Name":"Ship of Harkinian","FolderName":"Ship"},{"Name":"Not installed","FolderName":"Nope"}]}"#,
        )
        .unwrap();
        let mut v = quiver_apps_in(&d);
        v.sort();
        assert_eq!(
            v,
            vec![
                (
                    "Ship of Harkinian".into(),
                    d.join("Apps/Ship"),
                    Some("9.0.0".into())
                ),
                ("sm64ex".into(), sm64.clone(), Some("v2.1".into())),
            ]
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn distrobox_exports() {
        assert_eq!(
            distrobox_export("/usr/bin/distrobox-enter  -n arch  --   /usr/bin/gimp  %U"),
            Some(("arch".into(), "gimp".into()))
        );
        assert_eq!(distrobox_export("/usr/bin/gimp"), None);
    }

    #[test]
    fn uv_tools() {
        let v = parse_uv_tools("ruff v0.6.0\n- ruff\nhttpie v3.2.2\n- http\n- https\n");
        assert_eq!(
            v,
            vec![
                ("ruff".into(), "0.6.0".into()),
                ("httpie".into(), "3.2.2".into())
            ]
        );
    }

    #[test]
    fn heroic_lists() {
        let d = std::env::temp_dir().join(format!("np-heroic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("legendaryConfig/legendary")).unwrap();
        std::fs::create_dir_all(d.join("gog_store")).unwrap();
        std::fs::write(
            d.join("legendaryConfig/legendary/installed.json"),
            r#"{"Fortnite": {"title": "Fortnite", "install_path": "/g/Fortnite", "install_size": 1000}}"#,
        )
        .unwrap();
        std::fs::write(
            d.join("gog_store/installed.json"),
            r#"{"installed": [{"appName": "1207658924", "install_path": "/g/Witcher 3"}]}"#,
        )
        .unwrap();
        let v = heroic_games_in(&d);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].1, "Fortnite");
        assert_eq!(v[0].3, Some(1000));
        assert_eq!(v[1].1, "Witcher 3");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn runtimes_nothing_uses() {
        let rt = "org.kde.Platform\t6.8\tsystem\t1.0 GB\n\
                  org.kde.Platform\t5.15-23.08\tsystem\t900.0 MB\n\
                  org.freedesktop.Platform.GL.default\t24.08\tsystem\t100.0 MB\n\
                  org.mozilla.firefox.Locale\tstable\tsystem\t10.0 MB\n\
                  org.kde.Platform.Locale\t6.8\tsystem\t5.0 MB\n";
        let apps = "org.mozilla.firefox\torg.freedesktop.Platform/x86_64/24.08\n\
                    org.kde.okular\torg.kde.Platform/x86_64/6.8\n";
        let rt = format!("{rt}org.freedesktop.LinuxAudio.Plugins.Calf\t25.08\tsystem\t60.0 MB\n");
        let v = unused_runtimes(&rt, apps);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].branch, "5.15-23.08");
        assert_eq!(v[0].size, 900_000_000);
    }
}
