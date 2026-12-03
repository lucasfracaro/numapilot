//! Steam: lists the installed games and puts `numapilot run -- %command%` in the launch
//! options of all of them (editing localconfig.vdf with Steam closed, with a backup).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

// ---------------- VDF (text KeyValues) ----------------

#[derive(Debug, Clone, PartialEq)]
pub enum Vdf {
    Str(String),
    Obj(Vec<(String, Vdf)>),
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = s.chars().peekable();
    while let Some(&c) = it.peek() {
        match c {
            '"' => {
                it.next();
                let mut t = String::new();
                while let Some(c) = it.next() {
                    match c {
                        '\\' => {
                            if let Some(n) = it.next() {
                                t.push(match n {
                                    'n' => '\n',
                                    't' => '\t',
                                    o => o,
                                });
                            }
                        }
                        '"' => break,
                        o => t.push(o),
                    }
                }
                out.push(format!("\"{t}"));
            }
            '{' | '}' => {
                out.push(c.to_string());
                it.next();
            }
            '/' => {
                // comment to the end of the line
                for c in it.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            c if c.is_whitespace() => {
                it.next();
            }
            _ => {
                let mut t = String::from("\"");
                while let Some(&c) = it.peek() {
                    if c.is_whitespace() || c == '{' || c == '}' || c == '"' {
                        break;
                    }
                    t.push(c);
                    it.next();
                }
                out.push(t);
            }
        }
    }
    out
}

fn parse_obj(t: &[String], i: &mut usize) -> Vec<(String, Vdf)> {
    let mut v = Vec::new();
    while *i < t.len() {
        if t[*i] == "}" {
            *i += 1;
            break;
        }
        // Tokens start with one '"' marker; the value itself may start with a quote ("\"x\"").
        let key = t[*i].strip_prefix('"').unwrap_or(&t[*i]).to_string();
        *i += 1;
        if *i >= t.len() {
            break;
        }
        if t[*i] == "{" {
            *i += 1;
            v.push((key, Vdf::Obj(parse_obj(t, i))));
        } else {
            v.push((
                key,
                Vdf::Str(t[*i].strip_prefix('"').unwrap_or(&t[*i]).to_string()),
            ));
            *i += 1;
        }
    }
    v
}

pub fn parse(s: &str) -> Vdf {
    let t = tokens(s);
    let mut i = 0;
    Vdf::Obj(parse_obj(&t, &mut i))
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn write_obj(v: &[(String, Vdf)], depth: usize, out: &mut String) {
    let ind = "\t".repeat(depth);
    for (k, val) in v {
        match val {
            Vdf::Str(s) => out.push_str(&format!("{ind}\"{}\"\t\t\"{}\"\n", esc(k), esc(s))),
            Vdf::Obj(o) => {
                out.push_str(&format!("{ind}\"{}\"\n{ind}{{\n", esc(k)));
                write_obj(o, depth + 1, out);
                out.push_str(&format!("{ind}}}\n"));
            }
        }
    }
}

pub fn to_string(v: &Vdf) -> String {
    let mut s = String::new();
    if let Vdf::Obj(o) = v {
        write_obj(o, 0, &mut s);
    }
    s
}

impl Vdf {
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Obj(o) => o
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn get_mut(&mut self, key: &str) -> Option<&mut Vdf> {
        match self {
            Vdf::Obj(o) => o
                .iter_mut()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            _ => None,
        }
    }
    /// Gets (or creates) a child object.
    pub fn child(&mut self, key: &str) -> &mut Vdf {
        if self.get(key).is_none()
            && let Vdf::Obj(o) = self
        {
            o.push((key.to_string(), Vdf::Obj(vec![])));
        }
        self.get_mut(key).unwrap()
    }
    pub fn str(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(Vdf::Str(s)) => Some(s),
            _ => None,
        }
    }
    pub fn set_str(&mut self, key: &str, val: &str) {
        if let Some(Vdf::Str(s)) = self.get_mut(key) {
            *s = val.to_string();
        } else if let Vdf::Obj(o) = self {
            o.retain(|(k, _)| !k.eq_ignore_ascii_case(key));
            o.push((key.to_string(), Vdf::Str(val.to_string())));
        }
    }
    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Obj(o) => o,
            _ => &[],
        }
    }
}

// ---------------- Steam ----------------

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

pub fn roots() -> Vec<PathBuf> {
    let h = home();
    let mut v: Vec<PathBuf> = [
        ".local/share/Steam",
        ".steam/steam",
        ".steam/root",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam",
    ]
    .iter()
    .map(|p| h.join(p))
    .filter(|p| p.join("steamapps").is_dir() || p.join("userdata").is_dir())
    .filter_map(|p| p.canonicalize().ok())
    .collect();
    v.sort();
    v.dedup();
    v
}

pub fn libraries() -> Vec<PathBuf> {
    let mut libs = Vec::new();
    for r in roots() {
        libs.push(r.join("steamapps"));
        if let Ok(s) = std::fs::read_to_string(r.join("steamapps/libraryfolders.vdf")) {
            let v = parse(&s);
            if let Some(lf) = v.get("libraryfolders") {
                for (_, lib) in lf.entries() {
                    if let Some(p) = lib.str("path") {
                        libs.push(Path::new(p).join("steamapps"));
                    }
                }
            }
        }
    }
    libs.retain(|p| p.is_dir());
    libs.sort();
    libs.dedup();
    libs
}

fn is_tool(name: &str) -> bool {
    [
        "Proton",
        "Steam Linux Runtime",
        "Steamworks Common",
        "SteamVR",
    ]
    .iter()
    .any(|t| name.contains(t))
}

/// Name of an installed Steam game, from a list read again at most once a minute (for labels
/// shown every refresh).
pub fn game_name(appid: &str) -> Option<String> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    type Cache = Option<(Instant, std::collections::HashMap<String, String>)>;
    static CACHE: Mutex<Cache> = Mutex::new(None);
    let mut c = CACHE.lock().ok()?;
    let stale = c
        .as_ref()
        .is_none_or(|(t, m)| !m.contains_key(appid) && t.elapsed() > Duration::from_secs(60));
    if stale {
        *c = Some((Instant::now(), installed_games().into_iter().collect()));
    }
    c.as_ref().and_then(|(_, m)| m.get(appid).cloned())
}

/// Wine/Proton's own programs, which run next to every game (never the game's name).
pub const WINE_HELPERS: [&str; 12] = [
    "xalia.exe",
    "explorer.exe",
    "services.exe",
    "winedevice.exe",
    "rpcss.exe",
    "svchost.exe",
    "plugplay.exe",
    "tabtip.exe",
    "steam.exe",
    "conhost.exe",
    "start.exe",
    "crs-handler.exe",
];

/// (appid, name) of the installed games (without Proton/runtimes).
pub fn installed_games() -> Vec<(String, String)> {
    let mut v = Vec::new();
    for lib in libraries() {
        let Ok(rd) = std::fs::read_dir(&lib) else {
            continue;
        };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(s) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let m = parse(&s);
            let Some(st) = m.get("AppState") else {
                continue;
            };
            if let (Some(id), Some(name)) = (st.str("appid"), st.str("name"))
                && !is_tool(name)
            {
                v.push((id.to_string(), name.to_string()));
            }
        }
    }
    v.sort_by_key(|a| a.1.to_lowercase());
    v.dedup_by(|a, b| a.0 == b.0);
    v
}

/// Size on disk of an installed game (SizeOnDisk of its appmanifest).
pub fn game_size(appid: &str) -> Option<u64> {
    for lib in libraries() {
        if let Ok(s) = std::fs::read_to_string(lib.join(format!("appmanifest_{appid}.acf"))) {
            let m = parse(&s);
            return m
                .get("AppState")?
                .str("SizeOnDisk")?
                .parse::<u64>()
                .ok()
                .filter(|s| *s > 0);
        }
    }
    None
}

pub fn find_localconfigs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    for r in roots() {
        if let Ok(rd) = std::fs::read_dir(r.join("userdata")) {
            for e in rd.flatten() {
                let p = e.path().join("config/localconfig.vdf");
                if p.is_file() {
                    v.push(p);
                }
            }
        }
    }
    // The most recently used account first.
    v.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    v
}

fn apps_mut(root: &mut Vdf) -> &mut Vdf {
    root.child("UserLocalConfigStore")
        .child("Software")
        .child("Valve")
        .child("Steam")
        .child("apps")
}

pub fn read_launch_options(path: &Path) -> Option<HashMap<String, String>> {
    let s = std::fs::read_to_string(path).ok()?;
    let v = parse(&s);
    let apps = v
        .get("UserLocalConfigStore")?
        .get("Software")?
        .get("Valve")?
        .get("Steam")?
        .get("apps")?;
    Some(
        apps.entries()
            .iter()
            .filter_map(|(id, a)| a.str("LaunchOptions").map(|o| (id.clone(), o.to_string())))
            .collect(),
    )
}

pub const WRAP: &str = "numapilot run --";

pub fn has_numapilot(opt: &str) -> bool {
    opt.contains("numapilot run")
}

/// Puts numapilot before %command%, keeping what the user already had.
pub fn wrap_option(opt: &str) -> String {
    let o = opt.trim();
    if has_numapilot(o) {
        o.to_string()
    } else if o.is_empty() {
        format!("{WRAP} %command%")
    } else if o.contains("%command%") {
        o.replacen("%command%", &format!("{WRAP} %command%"), 1)
    } else {
        // Only game arguments (no %command%): Steam puts them at the end.
        format!("{WRAP} %command% {o}")
    }
}

/// Launch options to paste in Steam for a game: what it already has, with numapilot in front
/// of %command% and, when `gpu` is given, that card forced (`numapilot run --gpu CARD`). A
/// `--gpu` already there is replaced. Without `gpu` the saved profile decides the card.
pub fn command_for(opt: &str, gpu: Option<&str>) -> String {
    let o = wrap_option(opt);
    // drop a card chosen before
    let mut words: Vec<&str> = o.split(' ').collect();
    if gpu.is_some() {
        // card variables set by hand before numapilot would fight the card it picks
        let run = words
            .iter()
            .position(|w| *w == "%command%")
            .unwrap_or(words.len());
        let mut i = 0;
        let mut end = run;
        while i < end {
            if CARD_VARS.iter().any(|v| words[i].starts_with(v)) {
                words.remove(i);
                end -= 1;
            } else {
                i += 1;
            }
        }
    }
    if let Some(i) = words.iter().position(|w| *w == "run")
        && i > 0
        && words[i - 1].ends_with("numapilot")
    {
        while let Some(j) = words.iter().skip(i).position(|w| *w == "--") {
            let end = i + j;
            if let Some(k) = words[i..end].iter().position(|w| *w == "--gpu") {
                let k = i + k;
                words.drain(k..(k + 2).min(end));
            } else {
                break;
            }
        }
        // a forced card is for the game's graphics (an MI50 alone would mean ROCm compute)
        if !words.contains(&"--use") && gpu.is_some() {
            words.insert(i + 1, "graphics");
            words.insert(i + 1, "--use");
        }
        if let Some(g) = gpu {
            words.insert(i + 1, g);
            words.insert(i + 1, "--gpu");
        }
    }
    words.join(" ")
}

/// Environment variables that pick the card; `numapilot run --gpu` sets them itself.
const CARD_VARS: [&str; 4] = [
    "DRI_PRIME=",
    "MESA_VK_DEVICE_SELECT=",
    "DXVK_FILTER_DEVICE_NAME=",
    "VKD3D_FILTER_DEVICE_NAME=",
];

/// Adds `WINEDLLOVERRIDES="dxgi=n,b"` (OptiScaler as dxgi.dll) to launch options that lack it.
pub fn with_dxgi_override(line: &str) -> String {
    if line.contains("dxgi=n") {
        line.to_string()
    } else {
        format!("WINEDLLOVERRIDES=\"dxgi=n,b\" {line}")
    }
}

/// Adds `WINEDLLOVERRIDES="<stem>=n,b"` to launch options (into an existing WINEDLLOVERRIDES
/// when there is one); an empty line becomes `... %command%`.
pub fn with_dll_override(line: &str, stem: &str) -> String {
    let entry = format!("{stem}=n,b");
    if line.contains(&format!("{stem}=n")) {
        return line.to_string();
    }
    if let Some(i) = line.find("WINEDLLOVERRIDES=\"") {
        let at = i + "WINEDLLOVERRIDES=\"".len();
        return format!("{}{entry};{}", &line[..at], &line[at..]);
    }
    let rest = if line.trim().is_empty() {
        "%command%"
    } else {
        line.trim()
    };
    format!("WINEDLLOVERRIDES=\"{entry}\" {rest}")
}

/// Takes `<stem>=n,b` back out of launch options (and WINEDLLOVERRIDES if it is left empty).
pub fn without_dll_override(line: &str, stem: &str) -> String {
    let entry = format!("{stem}=n,b");
    let mut s = line
        .replace(&format!("WINEDLLOVERRIDES=\"{entry}\" "), "")
        .replace(&format!("WINEDLLOVERRIDES=\"{entry}\""), "")
        .replace(&format!("{entry};"), "")
        .replace(&format!(";{entry}"), "");
    s = s.trim().to_string();
    if s == "%command%" { String::new() } else { s }
}

/// Adds (or takes out) the DLL override of game `appid` in every Steam user's launch options.
/// Steam must be closed (it rewrites the file on exit). Returns how many users changed.
pub fn set_dll_override(appid: &str, stem: &str, enable: bool) -> Result<usize, String> {
    if steam_running() {
        return Err(
            crate::i18n::tr("Close Steam first (it rewrites this configuration on exit).").into(),
        );
    }
    let mut changed = 0;
    for path in find_localconfigs() {
        let Ok(s) = std::fs::read_to_string(&path) else {
            continue;
        };
        let mut v = parse(&s);
        let apps = apps_mut(&mut v);
        if !enable && apps.get(appid).is_none() {
            continue;
        }
        let app = apps.child(appid);
        let cur = app.str("LaunchOptions").unwrap_or("").to_string();
        let new = if enable {
            with_dll_override(&cur, stem)
        } else {
            without_dll_override(&cur, stem)
        };
        if new == cur {
            continue;
        }
        let ts = crate::history::now();
        std::fs::write(path.with_extension(format!("vdf.numapilot-bak-{ts}")), &s)
            .map_err(|e| format!("backup: {e}"))?;
        app.set_str("LaunchOptions", &new);
        std::fs::write(&path, to_string(&v)).map_err(|e| e.to_string())?;
        changed += 1;
    }
    Ok(changed)
}

/// The line to paste for the game `appid`, from what Steam has for it now. None = Steam's
/// configuration was not found.
pub fn command_for_game(appid: &str, gpu: Option<&str>) -> Option<String> {
    let lc = find_localconfigs();
    let cur = read_launch_options(lc.first()?)
        .unwrap_or_default()
        .get(appid)
        .cloned()
        .unwrap_or_default();
    Some(command_for_installed(appid, &cur, gpu))
}

/// `command_for`, plus the dxgi override when OptiScaler is installed in the game.
pub fn command_for_installed(appid: &str, opt: &str, gpu: Option<&str>) -> String {
    let line = command_for(opt, gpu);
    let has_opti = crate::upscale::steam_game_root(appid)
        .and_then(|r| crate::upscale::exe_dir(&r))
        .and_then(|d| crate::upscale::installed(&d))
        .is_some();
    if has_opti {
        with_dxgi_override(&line)
    } else {
        line
    }
}

pub fn unwrap_option(opt: &str) -> String {
    let o = opt.replace(&format!("{WRAP} "), "").replace(WRAP, "");
    let o = o.trim().to_string();
    if o == "%command%" {
        String::new()
    } else if let Some(rest) = o.strip_prefix("%command% ") {
        // "%command% -arg" is equivalent to "-arg"
        rest.to_string()
    } else {
        o
    }
}

pub fn steam_running() -> bool {
    std::process::Command::new("pgrep")
        .args(["-x", "steam"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Turns numapilot on (or off) in the launch options of every installed game.
/// Returns how many games changed.
pub fn apply_all(path: &Path, games: &[(String, String)], enable: bool) -> Result<usize, String> {
    if steam_running() {
        return Err(
            crate::i18n::tr("Close Steam first (it rewrites this configuration on exit).").into(),
        );
    }
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let ts = crate::history::now();
    std::fs::write(path.with_extension(format!("vdf.numapilot-bak-{ts}")), &s)
        .map_err(|e| format!("backup: {e}"))?;
    let mut v = parse(&s);
    let apps = apps_mut(&mut v);
    let mut changed = 0;
    for (id, _) in games {
        let app = apps.child(id);
        let cur = app.str("LaunchOptions").unwrap_or("").to_string();
        let new = if enable {
            wrap_option(&cur)
        } else {
            unwrap_option(&cur)
        };
        if new != cur {
            app.set_str("LaunchOptions", &new);
            changed += 1;
        }
    }
    std::fs::write(path, to_string(&v)).map_err(|e| e.to_string())?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forced_card_drops_hand_set_card_variables() {
        let o = "DRI_PRIME=pci-0000_09_00_0 MESA_VK_DEVICE_SELECT=pci-0000_09_00_0 mangohud %command% -skip DRI_PRIME=x";
        assert_eq!(
            command_for(o, Some("gfx906-0")),
            "mangohud numapilot run --gpu gfx906-0 --use graphics -- %command% -skip DRI_PRIME=x"
        );
        // without a forced card the user's choice stays
        assert!(command_for(o, None).starts_with("DRI_PRIME=pci-0000_09_00_0 MESA_VK"));
        assert_eq!(
            with_dxgi_override("numapilot run -- %command%"),
            "WINEDLLOVERRIDES=\"dxgi=n,b\" numapilot run -- %command%"
        );
        assert_eq!(
            with_dxgi_override("WINEDLLOVERRIDES=\"dxgi=n,b\" %command%"),
            "WINEDLLOVERRIDES=\"dxgi=n,b\" %command%"
        );
        assert_eq!(
            with_dll_override("", "winmm"),
            "WINEDLLOVERRIDES=\"winmm=n,b\" %command%"
        );
        assert_eq!(
            with_dll_override(
                "WINEDLLOVERRIDES=\"version=n,b\" mangohud %command%",
                "dxgi"
            ),
            "WINEDLLOVERRIDES=\"dxgi=n,b;version=n,b\" mangohud %command%"
        );
        assert_eq!(
            without_dll_override(
                "WINEDLLOVERRIDES=\"dxgi=n,b;version=n,b\" %command%",
                "dxgi"
            ),
            "WINEDLLOVERRIDES=\"version=n,b\" %command%"
        );
        assert_eq!(
            without_dll_override("WINEDLLOVERRIDES=\"dxgi=n,b\" %command%", "dxgi"),
            ""
        );
        assert_eq!(
            without_dll_override(
                "WINEDLLOVERRIDES=\"dxgi=n,b\" numapilot run -- %command%",
                "dxgi"
            ),
            "numapilot run -- %command%"
        );
    }

    const LC: &str = r#""UserLocalConfigStore"
{
	"Software"
	{
		"Valve"
		{
			"Steam"
			{
				"apps"
				{
					"1245620"
					{
						"LastPlayed"		"1700000000"
						"LaunchOptions"		"PROTON_LOG=1 %command% -dx12"
					}
					"1091500"
					{
						"LaunchOptions"		"-skipStartScreen"
					}
				}
			}
		}
	}
	"friends"
	{
		"x"		"a \"quoted\" value"
	}
}
"#;

    #[test]
    fn vdf_roundtrip_and_options() {
        let v = parse(LC);
        let s = to_string(&v);
        assert_eq!(parse(&s), v, "ida e volta preserva tudo");
        assert_eq!(
            v.get("UserLocalConfigStore")
                .unwrap()
                .get("friends")
                .unwrap()
                .str("x"),
            Some("a \"quoted\" value")
        );
        // A value that starts and ends with a quote (Steam's keyboard_initial_location_*)
        // keeps both after a round trip.
        let q = parse("\"k\"\t\t\"\\\"center-bottom\\\"\"\n");
        assert_eq!(q.str("k"), Some("\"center-bottom\""));
        assert_eq!(to_string(&q), "\"k\"\t\t\"\\\"center-bottom\\\"\"\n");

        assert_eq!(wrap_option(""), "numapilot run -- %command%");
        assert_eq!(
            wrap_option("PROTON_LOG=1 %command% -dx12"),
            "PROTON_LOG=1 numapilot run -- %command% -dx12"
        );
        assert_eq!(
            wrap_option("-skipStartScreen"),
            "numapilot run -- %command% -skipStartScreen"
        );
        assert_eq!(
            wrap_option("numapilot run -- %command%"),
            "numapilot run -- %command%"
        );
        assert_eq!(
            unwrap_option("PROTON_LOG=1 numapilot run -- %command% -dx12"),
            "PROTON_LOG=1 %command% -dx12"
        );
        assert_eq!(unwrap_option("numapilot run -- %command%"), "");
    }

    #[test]
    fn apply_to_file() {
        let d = std::env::temp_dir().join("numapilot-steam-test");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("localconfig.vdf");
        std::fs::write(&p, LC).unwrap();
        let games = vec![
            ("1245620".to_string(), "ELDEN RING".to_string()),
            ("1091500".into(), "Cyberpunk 2077".into()),
            ("999".into(), "Novo".into()),
        ];
        if steam_running() {
            return;
        }
        assert_eq!(apply_all(&p, &games, true).unwrap(), 3);
        let o = read_launch_options(&p).unwrap();
        assert_eq!(
            o["1245620"],
            "PROTON_LOG=1 numapilot run -- %command% -dx12"
        );
        assert_eq!(o["999"], "numapilot run -- %command%");
        assert_eq!(apply_all(&p, &games, true).unwrap(), 0, "idempotente");
        assert_eq!(apply_all(&p, &games, false).unwrap(), 3);
        let o = read_launch_options(&p).unwrap();
        assert_eq!(o["1091500"], "-skipStartScreen");
        assert_eq!(o["999"], "");
        assert!(
            std::fs::read_dir(&d)
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().contains("numapilot-bak"))
        );
    }

    #[test]
    fn command_to_paste() {
        assert_eq!(command_for("", None), "numapilot run -- %command%");
        assert_eq!(
            command_for("", Some("gfx906-1")),
            "numapilot run --gpu gfx906-1 --use graphics -- %command%"
        );
        // keeps the variables and wrappers the game already had
        assert_eq!(
            command_for("RADV_DEBUG=nodcc mangohud %command%", Some("gfx906-0")),
            "RADV_DEBUG=nodcc mangohud numapilot run --gpu gfx906-0 --use graphics -- %command%"
        );
        // a card chosen before is replaced, or removed
        let had = "A=1 numapilot run --gpu gfx906-0 -- mangohud %command% -arg";
        assert_eq!(
            command_for(had, Some("gfx803-0")),
            "A=1 numapilot run --gpu gfx803-0 --use graphics -- mangohud %command% -arg"
        );
        assert_eq!(
            command_for(had, None),
            "A=1 numapilot run -- mangohud %command% -arg"
        );
    }
}
