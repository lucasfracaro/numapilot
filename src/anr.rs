//! ANR FG (Apex Neural Rendering, github.com/apex-compute/ANR): neural frame generation that
//! takes the place of DLSS Frame Generation inside the game.
//!
//! ANR FG is a closed beta: an `nvngx_dlssg.dll` that OptiScaler loads in place of NVIDIA's (its
//! `FGNvngxReplacement` setting, a folder under `OptiScaler/custom/`). So it works only in games
//! that offer DLSS Frame Generation (they hand it depth and motion vectors), through Proton, and
//! it runs on the card that renders the game (Vulkan compute on the game's own device), never on
//! a second card like the presentation chain in `crate::present`.
//!
//! The OptiScaler numapilot installs for FSR 4 (10.0.0-pre1) predates custom replacements, so
//! numapilot installs ANR's own package ("full": Apex's OptiScaler build + ANR FG). Nothing is
//! shipped with numapilot: the package is downloaded from Apex's GitHub release with a fixed
//! SHA-256 into `~/.local/share/numapilot/anr/` and copied into the game's folder with the same
//! manifest as `crate::upscale`, so `remove` takes exactly that back out.
//!
//! The games numapilot installed it in are listed in `~/.config/numapilot/anr-games.txt`.

use crate::fsr4::Pinned;
use crate::topo::Gpu;
use crate::upscale::{self, Installed};
use std::path::{Path, PathBuf};

/// ANR FG beta release numapilot installs.
pub const VERSION: &str = "V.B20";
pub const PACKAGE: Pinned = Pinned {
    url: "https://github.com/apex-compute/ANR/releases/download/FG-V.B20/anr-fg-V.B20-full.zip",
    sha256: "999e8b08ac177749880d75018bbe02f6d184730bbd3bb13b68633860bf491598",
};
pub const RELEASES_URL: &str = "https://github.com/apex-compute/ANR/releases";
/// Folder (under OptiScaler/custom) with ANR FG's DLL and settings.
pub const CUSTOM: &str = "OptiScaler/custom/Apex Neural Rendering FG";
/// Names OptiScaler can load as (ANR's installer accepts these three).
pub const PROXIES: [&str; 3] = ["dxgi.dll", "winmm.dll", "version.dll"];

fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("numapilot/anr")
}

fn list_file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("numapilot/anr-games.txt")
}

/// Folder of the extracted package (its `game/` is what goes into the game's folder).
pub fn package_dir() -> PathBuf {
    data_dir().join(format!("anr-fg-{VERSION}"))
}

fn package_ready(root: &Path) -> bool {
    root.join("game/dxgi.dll").is_file()
        && root.join("game/OptiScaler.ini").is_file()
        && root
            .join("game")
            .join(CUSTOM)
            .join("dlssg/nvngx_dlssg.dll")
            .is_file()
}

/// Downloads and extracts the pinned package once. Returns its `game/` folder.
pub fn fetch(log: &mut dyn FnMut(&str)) -> Result<PathBuf, String> {
    let root = package_dir();
    if package_ready(&root) {
        return Ok(root.join("game"));
    }
    log(&crate::tf!(
        "downloading ANR FG {} (Apex Compute's GitHub release)",
        "baixando o ANR FG {} (release da Apex Compute no GitHub)",
        VERSION
    ));
    let arc = data_dir().join(format!("anr-fg-{VERSION}-full.zip"));
    crate::fsr4::download(&PACKAGE, &arc)?;
    let tmp = data_dir().join("tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    let r = crate::fsr4::extract(&arc, &tmp);
    let _ = std::fs::remove_file(&arc);
    r?;
    if !package_ready(&tmp) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(crate::t2!(
            "the ANR FG package does not have the expected files",
            "o pacote do ANR FG não tem os arquivos esperados"
        )
        .into());
    }
    let _ = std::fs::remove_dir_all(&root);
    std::fs::rename(&tmp, &root).map_err(|e| e.to_string())?;
    Ok(root.join("game"))
}

// ---------------- which cards ----------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    /// In ANR's list of supported cards.
    Official,
    /// Not in the list, but has what its portable path needs (FP16): should run, not tested.
    Untested,
    /// ANR does not run there.
    No,
}

/// Whether ANR FG runs on a card, and why.
pub fn support(g: &Gpu) -> (Support, String) {
    let s = |en: &str, pt: &str| -> String {
        if crate::i18n::portuguese() {
            pt.into()
        } else {
            en.into()
        }
    };
    match g.vendor {
        0x10de if g.device >= 0x1e00 => (
            Support::Official,
            s(
                "NVIDIA RTX 20 or newer / GTX 16: supported by ANR",
                "NVIDIA RTX 20 ou mais nova / GTX 16: suportada pelo ANR",
            ),
        ),
        0x10de => (
            Support::No,
            s(
                "NVIDIA older than GTX 16: not supported by ANR",
                "NVIDIA mais antiga que a GTX 16: o ANR não suporta",
            ),
        ),
        0x8086 if matches!(g.device, 0x5690..=0x56bf | 0x4f80..=0x4f8f | 0xe200..=0xe2ff) => (
            Support::Official,
            s(
                "Intel Arc A/B: supported by ANR (XMX units)",
                "Intel Arc A/B: suportada pelo ANR (unidades XMX)",
            ),
        ),
        0x8086 => (
            Support::Untested,
            s(
                "Intel graphics outside Arc A/B: not in ANR's list, not tested",
                "gráfico Intel fora da Arc A/B: fora da lista do ANR, não testado",
            ),
        ),
        0x1002 => {
            let gfx = crate::fsr4::gfx_of(g)
                .unwrap_or_default()
                .to_ascii_lowercase();
            if gfx.starts_with("gfx12") {
                (
                    Support::Official,
                    s(
                        "RDNA 4: supported and measured by Apex (matrix units; about 2x faster on the RX 9060 XT under Linux since B06)",
                        "RDNA 4: suportada e medida pela Apex (unidades de matriz; cerca de 2× mais rápida na RX 9060 XT no Linux desde a B06)",
                    ),
                )
            } else if gfx == "gfx1013" {
                (
                    Support::Untested,
                    s(
                        "BC-250: not in ANR's table; RDNA with waves of 32 like the Steam Deck (which is supported), FP16 and INT8 dot product: the portable path should run. Watch the 512 MB of VRAM the BIOS gives it",
                        "BC-250: fora da tabela do ANR; RDNA com waves de 32 como o Steam Deck (que é suportado), FP16 e produto INT8: o caminho portable deve rodar. Cuidado com os 512 MB de VRAM da BIOS",
                    ),
                )
            } else if gfx.starts_with("gfx11") || gfx.starts_with("gfx10") {
                (
                    Support::Official,
                    s(
                        "RDNA 1/2/3 (and Steam Deck): supported by ANR",
                        "RDNA 1/2/3 (e Steam Deck): suportada pelo ANR",
                    ),
                )
            } else if gfx == "gfx906" || gfx == "gfx908" || gfx.starts_with("gfx90a") {
                (
                    Support::Untested,
                    s(
                        "Vega 20 / MI50: not in ANR's list, but Apex measured Vega 10 (GCN 5, portable path first) and Vega 20 has FP16 and the INT8 dot product: should run on the game's card, not tested",
                        "Vega 20 / MI50: fora da lista do ANR, mas a Apex mediu a Vega 10 (GCN 5, caminho portable primeiro) e a Vega 20 tem FP16 e produto INT8: deve rodar na placa do jogo, não testado",
                    ),
                )
            } else if gfx.starts_with("gfx90") {
                (
                    Support::Untested,
                    s(
                        "Vega 10: measured by Apex (portable path), though not in its public list",
                        "Vega 10: medida pela Apex (caminho portable), mas fora da lista pública",
                    ),
                )
            } else if gfx.starts_with("gfx8") {
                (
                    Support::No,
                    s(
                        "Polaris (GCN 4): not supported by ANR (RX 5000 and newer)",
                        "Polaris (GCN 4): o ANR não suporta (RX 5000 em diante)",
                    ),
                )
            } else {
                (
                    Support::Untested,
                    s(
                        "AMD card numapilot does not know: not tested",
                        "placa AMD que o numapilot não conhece: não testado",
                    ),
                )
            }
        }
        _ => (Support::No, s("not supported by ANR", "o ANR não suporta")),
    }
}

// ---------------- the game's folder ----------------

/// The game's executable folder from what the user gave: a Steam appid, an .exe or a folder.
pub fn resolve(target: &str) -> Result<PathBuf, String> {
    let t = target.trim().trim_start_matches("file://");
    if !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()) {
        let root = upscale::steam_game_root(t).ok_or(crate::t2!(
            "game not found in the Steam libraries",
            "jogo não encontrado nas bibliotecas da Steam"
        ))?;
        return upscale::exe_dir(&root).ok_or_else(|| {
            crate::t2!(
                "could not find the game's executable",
                "não achei o executável do jogo"
            )
            .into()
        });
    }
    let p = PathBuf::from(t);
    if p.is_file() {
        if !is_exe(&p) {
            return Err(crate::tf!(
                "{} is not a Windows game (.exe)",
                "{} não é um jogo do Windows (.exe)",
                p.display()
            ));
        }
        return p
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| t.to_string());
    }
    if p.is_dir() {
        if !exes(&p).is_empty() {
            return Ok(p);
        }
        return upscale::exe_dir(&p)
            .ok_or_else(|| crate::tf!("no .exe in {}", "nenhum .exe em {}", p.display()));
    }
    Err(crate::tf!(
        "{} does not exist",
        "{} não existe",
        p.display()
    ))
}

fn is_exe(p: &Path) -> bool {
    p.extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("exe"))
}

/// The .exe files right in `dir`.
fn exes(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_file() && is_exe(p))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// The name OptiScaler should load as: winmm.dll in a Vulkan game that never loads DXGI (its
/// largest .exe names vulkan-1.dll and none of dxgi.dll, d3d11.dll, d3d12.dll, in ASCII or
/// UTF-16), else dxgi.dll. The same test as ANR's own installer.
pub fn detect_proxy(dir: &Path) -> &'static str {
    let Some(exe) = exes(dir)
        .into_iter()
        .max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
    else {
        return "dxgi.dll";
    };
    let Ok(bytes) = std::fs::read(&exe) else {
        return "dxgi.dll";
    };
    let text: Vec<u8> = bytes
        .into_iter()
        .filter(|b| *b != 0)
        .map(|b| b.to_ascii_lowercase())
        .collect();
    let has = |n: &str| text.windows(n.len()).any(|w| w == n.as_bytes());
    if has("vulkan-1.dll") && !has("dxgi.dll") && !has("d3d12.dll") && !has("d3d11.dll") {
        "winmm.dll"
    } else {
        "dxgi.dll"
    }
}

/// An .exe of `dir` that is running now (Proton runs the game with its .exe on the command
/// line), other than this process.
pub fn running_exe(dir: &Path) -> Option<String> {
    let names: Vec<String> = exes(dir)
        .iter()
        .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .collect();
    if names.is_empty() {
        return None;
    }
    let me = std::process::id().to_string();
    for e in std::fs::read_dir("/proc").ok()?.flatten() {
        let pid = e.file_name().to_string_lossy().to_string();
        if pid == me || !pid.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let Ok(c) = std::fs::read(e.path().join("cmdline")) else {
            continue;
        };
        let c = String::from_utf8_lossy(&c).to_lowercase();
        // the arguments one by one, by their last path part (a path that only passes through the
        // folder, like an editor with the folder open, does not count)
        for a in c.split('\0') {
            let base = a.rsplit(['/', '\\']).next().unwrap_or(a);
            if let Some(n) = names.iter().find(|n| base == n.as_str()) {
                return Some(n.clone());
            }
        }
    }
    None
}

/// Installs ANR FG (with ANR's OptiScaler) in the game's executable folder. `proxy` = the name
/// OptiScaler loads as (default: an earlier install's, else `detect_proxy`). Returns the proxy.
pub fn install(
    dir: &Path,
    proxy: Option<&str>,
    log: &mut dyn FnMut(&str),
) -> Result<String, String> {
    if exes(dir).is_empty() {
        return Err(crate::tf!(
            "no .exe in {}",
            "nenhum .exe em {}",
            dir.display()
        ));
    }
    if let Some(n) = running_exe(dir) {
        return Err(crate::tf!(
            "close the game first ({} is running); nothing changed",
            "feche o jogo antes ({} está rodando); nada mudou",
            n
        ));
    }
    let mut keep_cfg = None;
    let mut earlier = None;
    match upscale::installed(dir) {
        Some(m) if m.anr.is_some() => {
            // reinstall: keep the user's nr_fg.ini and the earlier name
            keep_cfg = std::fs::read(dir.join(CUSTOM).join("dlssg/nr_fg.ini")).ok();
            earlier = m.anr.clone();
            remove_files(dir)?;
        }
        Some(m) => {
            // numapilot's own OptiScaler (FSR 4 / upscaling): its build has no slot for ANR FG, so
            // it goes and ANR's OptiScaler takes its place
            log(&crate::tf!(
                "removing numapilot's OptiScaler {}{} from the folder (ANR FG brings its own OptiScaler)",
                "tirando da pasta o OptiScaler {}{} do numapilot (o ANR FG traz o próprio OptiScaler)",
                m.version,
                m.fsr4
                    .as_deref()
                    .map(|r| format!(" + FSR 4 INT8 ({r})"))
                    .unwrap_or_default()
            ));
            upscale::remove(dir)?;
            // logs and caches OptiScaler wrote while the game ran (its folder came with the package)
            let _ = std::fs::remove_dir_all(dir.join("OptiScaler"));
            let _ = std::fs::remove_file(dir.join("OptiScaler.log"));
        }
        None => {
            if dir.join("OptiScaler").exists() || dir.join("OptiScaler.ini").exists() {
                return Err(crate::t2!(
                    "another OptiScaler is in this folder (not installed by numapilot): remove it first, or use ANR's add-on package by hand",
                    "outro OptiScaler está nesta pasta (não foi o numapilot que instalou): remova antes, ou use à mão o pacote add-on do ANR"
                )
                .into());
            }
        }
    }
    let proxy = proxy
        .map(str::to_ascii_lowercase)
        .or(earlier)
        .unwrap_or_else(|| detect_proxy(dir).to_string());
    if !PROXIES.contains(&proxy.as_str()) {
        return Err(crate::tf!(
            "OptiScaler loads as dxgi.dll, winmm.dll or version.dll, not {}",
            "o OptiScaler carrega como dxgi.dll, winmm.dll ou version.dll, não {}",
            proxy
        ));
    }
    if proxy != "dxgi.dll" && dir.join(&proxy).exists() {
        return Err(crate::tf!(
            "the game already has a {}: choose another name (--proxy)",
            "o jogo já tem um {}: escolha outro nome (--proxy)",
            proxy
        ));
    }
    let src = fetch(log)?;
    let had_dxgi = proxy == "dxgi.dll" && dir.join("dxgi.dll").exists();
    if had_dxgi {
        std::fs::rename(dir.join("dxgi.dll"), dir.join("dxgi-original.dll"))
            .map_err(|e| e.to_string())?;
    }
    let mut files = vec![];
    let res = copy_tree(&src, dir, &proxy, &mut files);
    let m = Installed {
        version: format!("ANR FG {VERSION}"),
        dir: dir.to_path_buf(),
        files,
        had_dxgi,
        fsr4: None,
        anr: Some(proxy.clone()),
    };
    // the manifest also after a failed copy, so remove can clean up what got there
    upscale::save_manifest(dir, &m)?;
    res?;
    if let Some(c) = keep_cfg {
        let _ = std::fs::write(dir.join(CUSTOM).join("dlssg/nr_fg.ini"), c);
    }
    remember(dir, true);
    Ok(proxy)
}

/// Copies the package's `game/` into `dir` (its dxgi.dll as `proxy`), never over the game's own
/// files.
fn copy_tree(src: &Path, dir: &Path, proxy: &str, files: &mut Vec<String>) -> Result<(), String> {
    let mut stack = vec![src.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            let rel = p
                .strip_prefix(src)
                .map_err(|e| e.to_string())?
                .to_path_buf();
            if p.is_dir() {
                std::fs::create_dir_all(dir.join(&rel)).map_err(|e| e.to_string())?;
                stack.push(p);
                continue;
            }
            let n = rel.to_string_lossy().to_string();
            let target = if n.eq_ignore_ascii_case("dxgi.dll") {
                proxy.to_string()
            } else {
                n
            };
            if target != proxy && dir.join(&target).exists() {
                continue;
            }
            std::fs::copy(&p, dir.join(&target)).map_err(|e| format!("{target}: {e}"))?;
            files.push(target);
        }
    }
    Ok(())
}

/// Takes ANR FG and its OptiScaler out of the folder (and off the list).
pub fn remove(dir: &Path) -> Result<(), String> {
    remove_files(dir)?;
    remember(dir, false);
    Ok(())
}

fn remove_files(dir: &Path) -> Result<(), String> {
    match upscale::installed(dir) {
        Some(m) if m.anr.is_some() => {}
        _ => {
            return Err(crate::t2!(
                "ANR FG was not installed by numapilot in this folder",
                "o ANR FG não foi instalado pelo numapilot nesta pasta"
            )
            .into());
        }
    }
    upscale::remove(dir)?;
    // what OptiScaler and ANR wrote while the game ran (logs, caches); the folder did not exist
    // before the install (install refuses a folder that has one)
    let _ = std::fs::remove_dir_all(dir.join("OptiScaler"));
    let _ = std::fs::remove_file(dir.join("OptiScaler.log"));
    Ok(())
}

/// The line for the game's Steam launch options.
pub fn launch_line(proxy: &str) -> String {
    let stem = proxy.trim_end_matches(".dll");
    format!("WINEDLLOVERRIDES=\"{stem}=n,b\" %command%")
}

// ---------------- the list ----------------

#[derive(Debug, Clone)]
pub struct Game {
    pub dir: PathBuf,
    /// The name OptiScaler loads as ("dxgi.dll").
    pub proxy: String,
    pub version: String,
    /// Steam (appid, name), when the folder is in a Steam library.
    pub steam: Option<(String, String)>,
}

impl Game {
    pub fn label(&self) -> String {
        match &self.steam {
            Some((_, n)) => n.clone(),
            None => self
                .dir
                .parent()
                .and_then(|p| p.file_name())
                .or(self.dir.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| self.dir.display().to_string()),
        }
    }
}

fn remember(dir: &Path, add: bool) {
    let f = list_file();
    let mut v: Vec<String> = std::fs::read_to_string(&f)
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let d = dir.to_string_lossy().to_string();
    v.retain(|x| *x != d);
    if add {
        v.push(d);
    }
    if let Some(p) = f.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(&f, v.join("\n") + "\n");
}

/// The games numapilot installed ANR FG in (still there).
pub fn games() -> Vec<Game> {
    let mut v: Vec<Game> = std::fs::read_to_string(list_file())
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let dir = PathBuf::from(l);
            let m = upscale::installed(&dir)?;
            Some(Game {
                proxy: m.anr?,
                version: m.version,
                steam: steam_app_of(&dir),
                dir,
            })
        })
        .collect();
    v.sort_by_key(|g| g.label().to_lowercase());
    v
}

/// Steam (appid, name) of a folder inside a Steam library (`steamapps/common/<installdir>/...`).
pub fn steam_app_of(dir: &Path) -> Option<(String, String)> {
    for lib in crate::steam::libraries() {
        let Ok(rest) = dir.strip_prefix(lib.join("common")) else {
            continue;
        };
        let installdir = rest
            .components()
            .next()?
            .as_os_str()
            .to_string_lossy()
            .to_string();
        for e in std::fs::read_dir(&lib).ok()?.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(s) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let m = crate::steam::parse(&s);
            let Some(st) = m.get("AppState") else {
                continue;
            };
            if st.str("installdir") == Some(installdir.as_str())
                && let Some(id) = st.str("appid")
            {
                let name = st.str("name").unwrap_or(&installdir).to_string();
                return Some((id.to_string(), name));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(vendor: u16, device: u16, gfx: Option<&str>) -> Gpu {
        Gpu {
            alias: "g".into(),
            pci: "0000:01:00.0".into(),
            vendor,
            device,
            name: String::new(),
            numa_node: None,
            card: None,
            render: None,
            display_connected: false,
            gfx: gfx.map(String::from),
            rocr_id: None,
            role: crate::topo::GpuRole::Other,
        }
    }

    #[test]
    fn cards() {
        assert_eq!(
            support(&gpu(0x1002, 0x7590, Some("gfx1200"))).0,
            Support::Official
        );
        assert_eq!(support(&gpu(0x1002, 0x13fe, None)).0, Support::Untested);
        assert_eq!(support(&gpu(0x1002, 0x66a1, None)).0, Support::Untested);
        assert_eq!(support(&gpu(0x1002, 0x67df, None)).0, Support::No);
        assert_eq!(support(&gpu(0x1002, 0x163f, None)).0, Support::Official);
        assert_eq!(support(&gpu(0x10de, 0x2482, None)).0, Support::Official);
        assert_eq!(support(&gpu(0x10de, 0x1b80, None)).0, Support::No);
        assert!(PACKAGE.sha256.len() == 64 && PACKAGE.url.starts_with("https://"));
        assert_eq!(
            launch_line("winmm.dll"),
            "WINEDLLOVERRIDES=\"winmm=n,b\" %command%"
        );
    }

    #[test]
    fn install_and_remove() {
        let _l = crate::upscale::DATA_LOCK
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!("numapilot-anr-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let game = base.join("game/bin");
        std::fs::create_dir_all(&game).unwrap();
        // a Vulkan game: names vulkan-1.dll (UTF-16) and no DXGI
        std::fs::write(
            game.join("Game.exe"),
            b"MZ v\0u\0l\0k\0a\0n\0-\x001\0.\0d\0l\0l\0",
        )
        .unwrap();
        std::fs::write(game.join("small.exe"), b"MZ").unwrap();
        assert_eq!(detect_proxy(&game), "winmm.dll");
        unsafe {
            std::env::set_var("XDG_DATA_HOME", base.join("data"));
            std::env::set_var("XDG_CONFIG_HOME", base.join("config"));
        }
        // the package already downloaded: no network
        let pkg = package_dir().join("game");
        std::fs::create_dir_all(pkg.join(CUSTOM).join("dlssg")).unwrap();
        std::fs::write(pkg.join("dxgi.dll"), b"opti").unwrap();
        std::fs::write(pkg.join("OptiScaler.ini"), b"[FrameGen]\n").unwrap();
        std::fs::write(pkg.join(CUSTOM).join("dlssg/nvngx_dlssg.dll"), b"anr").unwrap();
        std::fs::write(pkg.join(CUSTOM).join("dlssg/nr_fg.ini"), b"path = auto\n").unwrap();

        assert_eq!(install(&game, None, &mut |_| {}).unwrap(), "winmm.dll");
        assert_eq!(std::fs::read(game.join("winmm.dll")).unwrap(), b"opti");
        assert!(!game.join("dxgi.dll").exists());
        assert!(game.join(CUSTOM).join("dlssg/nvngx_dlssg.dll").is_file());
        let g = games();
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].proxy, "winmm.dll");
        assert_eq!(g[0].label(), "game");
        // the user's settings survive a reinstall, and the name stays
        std::fs::write(
            game.join(CUSTOM).join("dlssg/nr_fg.ini"),
            b"path = portable\n",
        )
        .unwrap();
        std::fs::write(game.join(CUSTOM).join("dlssg/nr_fg-1.log"), b"log").unwrap();
        assert_eq!(install(&game, None, &mut |_| {}).unwrap(), "winmm.dll");
        assert_eq!(
            std::fs::read(game.join(CUSTOM).join("dlssg/nr_fg.ini")).unwrap(),
            b"path = portable\n"
        );
        std::fs::write(game.join("OptiScaler.log"), b"log").unwrap();
        remove(&game).unwrap();
        let left: Vec<_> = std::fs::read_dir(&game)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        let mut left = left;
        left.sort();
        assert_eq!(left, vec!["Game.exe".to_string(), "small.exe".to_string()]);
        assert!(games().is_empty());
        // numapilot's FSR 4 OptiScaler: replaced by ANR's
        let fsr = Installed {
            version: "10.0.0-pre1".into(),
            dir: game.clone(),
            files: vec!["dxgi.dll".into(), "OptiScaler.ini".into()],
            had_dxgi: false,
            fsr4: Some("wave64 4.0.2".into()),
            anr: None,
        };
        std::fs::write(game.join("dxgi.dll"), b"old").unwrap();
        std::fs::write(game.join("OptiScaler.ini"), b"[FSR]\n").unwrap();
        std::fs::create_dir_all(game.join("OptiScaler/logs")).unwrap();
        upscale::save_manifest(&game, &fsr).unwrap();
        assert_eq!(install(&game, None, &mut |_| {}).unwrap(), "winmm.dll");
        assert!(!game.join("dxgi.dll").exists());
        assert_eq!(std::fs::read(game.join("winmm.dll")).unwrap(), b"opti");
        let m = upscale::installed(&game).unwrap();
        assert!(m.fsr4.is_none() && m.anr.is_some());
        remove(&game).unwrap();
        // someone else's OptiScaler: refused
        std::fs::create_dir_all(game.join("OptiScaler")).unwrap();
        assert!(install(&game, Some("dxgi.dll"), &mut |_| {}).is_err());
        unsafe {
            std::env::remove_var("XDG_DATA_HOME");
            std::env::remove_var("XDG_CONFIG_HOME");
        }
        let _ = std::fs::remove_dir_all(&base);
    }
}
