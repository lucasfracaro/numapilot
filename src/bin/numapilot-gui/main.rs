//! numapilot-gui: graphical choice of CPU (socket) and GPU per program.
//! The daemon maps the running programs; here you change the hardware of each one.

mod agent;
mod anr;
mod bg;
mod checklist;
mod editor;
mod gpus;
mod i18n;
mod installed;
mod jobs;
mod lab;
mod launch;
mod llm;
mod localsrv;
mod lsfg;
mod machine;
mod map;
mod newbox;
mod prof;
mod programs;
mod services;
mod settings;
mod shortcuts;
mod single;
mod startup;
mod stream;
mod theme;
mod tray;

use eframe::egui::{self, Color32, RichText};
use numapilot::config::Config;
use numapilot::ctl::{self, Request};
use numapilot::daemon::{self, Row};
use numapilot::decide::node_loads;
use numapilot::desktop;
use numapilot::gpuctl::{GpuControl, GpuControls};
use numapilot::labcfg::LabSettings;
use numapilot::procfs;
use numapilot::profiles::{Profile, Profiles};
use numapilot::topo::{GpuRole, Topology};
use std::collections::{BTreeMap, HashMap};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const STEAM_OPTION: &str = "numapilot run -- %command%";

#[derive(Clone, Debug)]
pub(crate) struct Group {
    cpus: String,
    mem: Vec<u64>,
    pub(crate) label: String,
    key: String,
    exe: String,
    pids: Vec<i32>,
    main_pid: i32,
    uid: u32,
    cores: f64,
    nodes: Vec<usize>,
    gpus: Vec<String>,
    origin: String,
    steam: bool,
    /// The program's processes: (pid, name, cores in use).
    pub(crate) procs: Vec<(i32, String, f64)>,
}

/// Menu name of a program by its key ("/usr/bin/code" → "Visual Studio Code"), from the
/// installed menu entries; read in the background and again every 5 minutes. Keys that two
/// different menu entries share are left out (the name would be a guess).
fn menu_name(key: &str) -> Option<String> {
    type Names = (Option<Instant>, HashMap<String, String>);
    static NAMES: std::sync::OnceLock<Arc<Mutex<Names>>> = std::sync::OnceLock::new();
    let names = NAMES.get_or_init(|| Arc::new(Mutex::new((None, HashMap::new()))));
    let mut g = names.lock().ok()?;
    if g.0.is_none_or(|t| t.elapsed() > Duration::from_secs(300)) {
        g.0 = Some(Instant::now());
        let names = names.clone();
        std::thread::spawn(move || {
            let mut map: HashMap<String, String> = HashMap::new();
            let mut shared: std::collections::HashSet<String> = Default::default();
            for a in numapilot::apps::list() {
                if a.source == "Steam" {
                    continue;
                }
                match map.get(&a.key) {
                    Some(n) if !n.eq_ignore_ascii_case(&a.name) => {
                        shared.insert(a.key.clone());
                    }
                    Some(_) => {}
                    None => {
                        map.insert(a.key.clone(), a.name.clone());
                    }
                }
            }
            map.retain(|k, _| !shared.contains(k));
            if let Ok(mut g) = names.lock() {
                g.1 = map;
            }
        });
    }
    g.1.get(key).cloned()
}

fn group_rows(rows: &[Row]) -> Vec<Group> {
    let mut map: BTreeMap<String, Vec<&Row>> = BTreeMap::new();
    for r in rows {
        map.entry(r.key.clone()).or_default().push(r);
    }
    let mut out: Vec<Group> = map
        .into_iter()
        .map(|(key, mut rs)| {
            rs.sort_by(|a, b| {
                b.cores
                    .partial_cmp(&a.cores)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let steam = key.starts_with("steam:");
            let pids: Vec<i32> = rs.iter().map(|r| r.pid).collect();
            let main_pid = rs
                .iter()
                .filter(|r| !pids.contains(&r.ppid))
                .map(|r| r.pid)
                .min()
                .unwrap_or(rs[0].pid);
            let label = if steam {
                // the game's name from Steam; else its .exe, never one of Wine's helpers (xalia.exe
                // used to win because the game's own row read 0 cores)
                let exe = |r: &&&Row| {
                    let c = r.comm.to_lowercase();
                    c.ends_with(".exe") && !numapilot::steam::WINE_HELPERS.contains(&c.as_str())
                };
                numapilot::steam::game_name(&key["steam:".len()..])
                    .or_else(|| rs.iter().find(exe).map(|r| r.comm.clone()))
                    .unwrap_or_else(|| rs[0].label.clone())
            } else {
                // the name in the menu ("Visual Studio Code"), else the program's own
                menu_name(&key).unwrap_or_else(|| {
                    rs.iter()
                        .find(|r| r.pid == main_pid)
                        .map(|r| r.label.clone())
                        .unwrap_or_default()
                })
            };
            let mut nodes: Vec<usize> = rs
                .iter()
                .flat_map(|r| {
                    r.nodes
                        .split(',')
                        .filter_map(|n| n.parse().ok())
                        .collect::<Vec<_>>()
                })
                .collect();
            nodes.sort_unstable();
            nodes.dedup();
            let mut gpus: Vec<String> = rs
                .iter()
                .flat_map(|r| {
                    r.gpus
                        .split(',')
                        .filter(|g| !g.is_empty())
                        .map(String::from)
                })
                .collect();
            gpus.sort();
            gpus.dedup();
            let mut mem: Vec<u64> = vec![];
            for r in &rs {
                if mem.len() < r.mem.len() {
                    mem.resize(r.mem.len(), 0);
                }
                for (i, v) in r.mem.iter().enumerate() {
                    mem[i] += v;
                }
            }
            Group {
                cpus: rs
                    .iter()
                    .find(|r| r.pid == main_pid)
                    .map(|r| r.cpus.clone())
                    .unwrap_or_default(),
                mem,
                label,
                exe: rs
                    .iter()
                    .find(|r| r.pid == main_pid)
                    .map(|r| r.exe.clone())
                    .unwrap_or_default(),
                main_pid,
                uid: rs[0].uid,
                cores: rs.iter().map(|r| r.cores).sum(),
                origin: rs[0].origin.clone(),
                procs: rs
                    .iter()
                    .map(|r| (r.pid, r.comm.clone(), r.cores))
                    .collect(),
                pids,
                nodes,
                gpus,
                steam,
                key,
            }
        })
        .collect();
    out.sort_by(|a, b| {
        b.cores
            .partial_cmp(&a.cores)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

#[derive(PartialEq, Clone, Copy, Debug)]
pub(crate) enum Tab {
    Programs,
    Map,
    Profiles,
    Gpus,
    Machine,
    Lab,
    Llm,
    Stream,
    Settings,
    Startup,
    Services,
    Tests,
    Anr,
    Shortcuts,
    Installed,
}

#[derive(Clone, Default)]
pub(crate) struct Live {
    pub(crate) busy: Option<f32>,
    pub(crate) temp: Option<f64>,
    pub(crate) power: Option<f64>,
    pub(crate) vram: Option<(u64, u64)>,
}

/// The process's "proportional" memory (PSS) in bytes; None if it cannot be read (another user).
pub(crate) fn pss_bytes(pid: i32) -> Option<u64> {
    let t = std::fs::read_to_string(format!("/proc/{pid}/smaps_rollup")).ok()?;
    t.lines()
        .find(|l| l.starts_with("Pss:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse::<u64>().ok())
        .map(|kb| kb * 1024)
}

fn hidden_tabs_file() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| jobs::home().join(".config"))
        .join("numapilot/gui-tabs")
}

fn load_hidden_tabs() -> Vec<String> {
    std::fs::read_to_string(hidden_tabs_file())
        .map(|t| {
            t.lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Tabs that can be hidden (Programs and Settings always stay).
pub(crate) fn hideable_tabs() -> Vec<&'static str> {
    TABS.iter()
        .filter(|t| !matches!(t.0, Tab::Programs | Tab::Settings))
        .map(|t| t.2)
        .collect()
}

pub(crate) fn save_hidden_tabs(hidden: &[String]) {
    let f = hidden_tabs_file();
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(f, hidden.join("\n"));
}

/// Initial window size; NUMAPILOT_GUI_SIZE=WxH changes it (screenshots).
fn window_size() -> [f32; 2] {
    std::env::var("NUMAPILOT_GUI_SIZE")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some([w.trim().parse().ok()?, h.trim().parse().ok()?])
        })
        .unwrap_or([1340.0, 780.0])
}

/// "1.4 GB" / "350 MB"
pub(crate) fn fmt_bytes(b: u64) -> String {
    let gb = b as f64 / 1073741824.0;
    if gb >= 1.0 {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", b as f64 / 1048576.0)
    }
}

/// System memory (in use, total) in kB, from MemAvailable: the file cache does not count
/// as "in use" (it is freed by itself when memory runs short).
pub(crate) fn mem_system() -> (u64, u64) {
    // NUMAPILOT_MEMINFO: another file in place of /proc/meminfo (screenshots)
    let path = std::env::var("NUMAPILOT_MEMINFO").unwrap_or_else(|_| "/proc/meminfo".into());
    let t = std::fs::read_to_string(path).unwrap_or_default();
    let get = |k: &str| {
        t.lines()
            .find(|l| l.starts_with(k))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
    };
    let total = get("MemTotal:");
    (total.saturating_sub(get("MemAvailable:")), total)
}

/// Tabs: icon, name and what each one does.
const TABS: &[(Tab, &str, &str, &str)] = &[
    (
        Tab::Programs,
        "apps",
        "Programs",
        "What is open now and which processor and card each one runs on",
    ),
    (
        Tab::Startup,
        "power",
        "Startup",
        "Everything that starts with the system: login programs and services",
    ),
    (
        Tab::Services,
        "list",
        "Services",
        "System and user services: start, stop, restart and read the log",
    ),
    (
        Tab::Map,
        "chip",
        "Map & measurements",
        "Cores, memory per socket and performance measurements",
    ),
    (
        Tab::Profiles,
        "bookmark",
        "Saved choices",
        "Per-program choices applied every time it starts",
    ),
    (
        Tab::Gpus,
        "card",
        "Graphics cards",
        "Fan, power, clock and undervolt of each card",
    ),
    (
        Tab::Machine,
        "monitor",
        "Machine",
        "Power mode, processor, laptop and hardware health",
    ),
    (
        Tab::Lab,
        "flask",
        "Lab",
        "Containers with ROCm, Jupyter and IDEs",
    ),
    (Tab::Llm, "chat", "AI server", "Local models with llama.cpp"),
    (
        Tab::Stream,
        "cast",
        "Streaming",
        "Sunshine and Moonlight: play from another device",
    ),
    (
        Tab::Settings,
        "sliders",
        "Settings",
        "Other PCs, notifications, updates and virtual machine",
    ),
    (
        Tab::Tests,
        "check",
        "Tests",
        "Manual test script, self-test and a report to send",
    ),
    // after the others: the tab numbers (NUMAPILOT_GUI_TAB) stay the same
    (
        Tab::Anr,
        "frames",
        "ANR",
        "Neural frame generation (Apex) in Proton games",
    ),
    (
        Tab::Shortcuts,
        "launch",
        "Shortcuts",
        "Every shortcut numapilot made: saved choices, AI tools and container programs",
    ),
    (
        Tab::Installed,
        "package",
        "Installed apps",
        "Everything installed, from every source, by its menu name; removal and system upkeep",
    ),
];

pub(crate) struct App {
    pub(crate) topo: Topology,
    pub(crate) cfg: Config,
    pub(crate) editor: Option<editor::Editor>,
    pub(crate) cpu_loads: BTreeMap<usize, f32>,
    /// Last minute of each thread and of the processor temperature (Map tab).
    pub(crate) cpu_sparks: BTreeMap<usize, theme::Spark>,
    pub(crate) cpu_freq: BTreeMap<usize, u64>,
    pub(crate) temp_spark: BTreeMap<u32, (theme::Spark, f64)>,
    /// Power of each processor (W), measured by the service (RAPL needs root).
    pub(crate) cpu_power: BTreeMap<u32, f64>,
    /// Short processor name ("Ryzen 7 6800H").
    pub(crate) cpu_name: String,
    /// Path typed to import choices.
    import_path: String,
    /// Saved choice waiting for the second click on Delete.
    confirm_delete: Option<String>,
    /// Turbo: table per processor (up to N cores awake → MHz) and cores awake right now.
    pub(crate) turbo_tables: BTreeMap<u32, numapilot::turbo::Table>,
    pub(crate) awake: BTreeMap<u32, f32>,
    deep_prev: Option<(BTreeMap<usize, u64>, Instant)>,
    /// Memory in use per program (bytes), by the program's key.
    pub(crate) prog_mem: HashMap<String, u64>,
    /// Programs tab table (order, selection, GPU per process).
    pub(crate) progs: programs::ProgTable,
    /// Startup tab.
    pub(crate) startup: startup::StartupTab,
    /// Services tab.
    pub(crate) services: services::ServicesTab,
    pub(crate) installed: installed::InstalledTab,
    /// Disk and network: speeds right now and the last minute of each.
    io: numapilot::iostat::IoMonitor,
    pub(crate) disk_rates: Vec<numapilot::iostat::DiskRate>,
    pub(crate) net_rates: Vec<numapilot::iostat::NetRate>,
    /// (read, write) or (download, upload) in bytes/s, last minute.
    pub(crate) io_hist: BTreeMap<
        String,
        (
            std::collections::VecDeque<f32>,
            std::collections::VecDeque<f32>,
        ),
    >,
    pub(crate) map_threads: bool,
    pub(crate) checklist: checklist::Checklist,
    /// Tabs the user hid from the menu (by name), saved in ~/.config/numapilot/gui-tabs.
    pub(crate) hidden_tabs: Vec<String>,
    pub(crate) numa_rates: BTreeMap<usize, (f64, f64)>,
    prev_numa: BTreeMap<usize, (u64, u64)>,
    prev_numa_t: Instant,
    pub(crate) bench: Option<numapilot::bench::BenchResult>,
    pub(crate) bench_checked: Option<Instant>,
    pub(crate) bg: bg::Shared,
    pub(crate) job: Option<jobs::Job>,
    pub(crate) show_job: bool,
    pub(crate) has_gamescope: bool,
    pub(crate) has_mangohud: bool,
    pub(crate) gpu_saved: GpuControls,
    pub(crate) gpu_edit: HashMap<String, GpuControl>,
    pub(crate) pending_gpu: Option<(String, GpuControl)>,
    pub(crate) hist: Option<numapilot::history::History>,
    pub(crate) hist_at: Option<Instant>,
    pub(crate) hist_secs: u64,
    pub(crate) web_active: bool,
    pub(crate) mach: machine::MachineUi,
    pub(crate) nv_status: Option<(Instant, numapilot::driver::Status)>,
    pub(crate) board_edit: Option<(String, String, Vec<numapilot::boards::Field>)>,
    pub(crate) peer_link: String,
    pub(crate) notify_edit: Option<numapilot::notify::Notify>,
    pub(crate) vm_ui: crate::settings::VmUi,
    pub(crate) peer_name: String,
    pub(crate) web_checked: Option<Instant>,
    pub(crate) filter: String,
    pending_fix: Option<String>,
    pub(crate) llm_cfg: Option<LabSettings>,
    pub(crate) models: Option<Vec<(String, u64)>>,
    pub(crate) llm_presets: Option<Vec<numapilot::labcfg::LlmPreset>>,
    pub(crate) llm_preset_name: String,
    pub(crate) local_srv: localsrv::State,
    pub(crate) agent: agent::State,
    pub(crate) ai_apps: Option<Vec<numapilot::aiapps::AiApp>>,
    /// CPU models: when last read, which are running, which answer on their port (loaded).
    pub(crate) ai_running: (Option<std::time::Instant>, Vec<bool>, Vec<bool>),
    pub(crate) ai_edit: Option<usize>,
    ctx: egui::Context,
    pub(crate) groups: Vec<Group>,
    profiles: Profiles,
    pub(crate) loads: HashMap<usize, f64>,
    prev_cpu: Vec<(usize, u64, u64)>,
    last: Instant,
    daemon_ok: bool,
    toast: Option<(String, bool, Instant)>,
    /// Live readings per card (read once a second, not every frame).
    live: HashMap<String, Live>,
    /// Last minute of CPU, memory and GPUs for the sparklines.
    sparks: HashMap<String, theme::Spark>,
    /// System memory: (in use, total) in kB, not counting the cache the system frees by itself.
    mem_sys: (u64, u64),
    tab: Tab,
    my_uid: u32,
    only_mine: bool,
    desktop_cache: HashMap<String, Option<PathBuf>>,
    bg_msgs: Arc<Mutex<Vec<(String, bool)>>>,
    /// Shortcuts of a program adjusted when its choice was saved: (key, what changed, when),
    /// shown with an Undo button.
    launchers: Arc<Mutex<Option<(String, numapilot::desktop::LauncherSync, Instant)>>>,
    pub(crate) cpu_opts: Vec<(String, String)>,
    pub(crate) gpu_opts: Vec<(String, String, String)>,
}

impl App {
    fn new(ctx: egui::Context) -> App {
        i18n::init();
        theme::install(&ctx);
        let cfg = Config::load().unwrap_or_default();
        let topo = Topology::load(&cfg);
        // New startup programs also go to the integrated GPU (if enabled).
        if numapilot::autostart::enabled() {
            let _ = numapilot::autostart::apply(&topo);
        }
        let renders: Vec<String> = topo.gpus.iter().filter_map(|g| g.render.clone()).collect();
        let bg = bg::start(ctx.clone(), renders);
        let mut cpu_opts = vec![
            ("auto".to_string(), crate::i18n::tr("Automatic").to_string()),
            (
                "gpu".to_string(),
                crate::i18n::tr("Socket of the chosen GPU").to_string(),
            ),
        ];
        for n in &topo.nodes {
            cpu_opts.push((
                n.id.to_string(),
                crate::tf!("Only socket {}", "Só o socket {}", n.id),
            ));
        }
        if topo.nodes.len() > 1 {
            cpu_opts.push(("all".into(), crate::i18n::tr("Both sockets").into()));
        }
        let mut gpu_opts = vec![(
            "auto".to_string(),
            "auto".to_string(),
            crate::i18n::tr("Automatic").to_string(),
        )];
        for g in &topo.gpus {
            // socket and, with more than one card, the PCIe width of the slot (two MI50s on
            // socket 0, one at x8 and one at x16, otherwise look the same)
            let sk = |n: Option<usize>| {
                let s = n
                    .map(|n| format!("socket {n}"))
                    .unwrap_or_else(|| "socket ?".into());
                match pcie_width(&g.pci).filter(|_| topo.gpus.len() > 1) {
                    Some(w) => format!("{s}, PCIe x{w}"),
                    None => s,
                }
            };
            match g.role {
                GpuRole::Compute => {
                    let mon = if g.display_connected {
                        crate::i18n::tr(", own monitor")
                    } else {
                        ""
                    };
                    gpu_opts.push((
                        g.alias.clone(),
                        "graphics".into(),
                        crate::tf!(
                            "{} — game/graphics ({}{mon})",
                            "{} — jogo/gráfico ({}{mon})",
                            g.alias,
                            sk(g.numa_node)
                        ),
                    ));
                    gpu_opts.push((
                        g.alias.clone(),
                        "compute".into(),
                        crate::tf!(
                            "{} — AI / ROCm ({})",
                            "{} — IA / ROCm ({})",
                            g.alias,
                            sk(g.numa_node)
                        ),
                    ));
                }
                _ => gpu_opts.push((
                    g.alias.clone(),
                    "graphics".into(),
                    crate::tf!(
                        "{} — video ({})",
                        "{} — vídeo ({})",
                        g.alias,
                        sk(g.numa_node)
                    ),
                )),
            }
        }
        gpu_opts.push((
            "none".into(),
            "auto".into(),
            crate::i18n::tr("No GPU").into(),
        ));
        let mut app = App {
            topo,
            cfg: cfg.clone(),
            editor: None,
            cpu_loads: BTreeMap::new(),
            cpu_sparks: BTreeMap::new(),
            cpu_freq: BTreeMap::new(),
            temp_spark: BTreeMap::new(),
            cpu_power: BTreeMap::new(),
            turbo_tables: BTreeMap::new(),
            import_path: String::new(),
            confirm_delete: None,
            awake: BTreeMap::new(),
            deep_prev: None,
            prog_mem: HashMap::new(),
            progs: programs::ProgTable::default(),
            startup: startup::StartupTab::default(),
            services: services::ServicesTab::default(),
            installed: installed::InstalledTab::default(),
            io: Default::default(),
            disk_rates: vec![],
            net_rates: vec![],
            io_hist: BTreeMap::new(),
            cpu_name: numapilot::topo::short_cpu_name(&numapilot::recipes::cpu_model()),
            map_threads: true,
            checklist: checklist::Checklist::default(),
            hidden_tabs: load_hidden_tabs(),
            numa_rates: BTreeMap::new(),
            prev_numa: BTreeMap::new(),
            prev_numa_t: Instant::now(),
            bench: numapilot::bench::load(),
            bench_checked: Some(Instant::now()),
            bg,
            job: None,
            show_job: false,
            has_gamescope: in_path("gamescope"),
            has_mangohud: in_path("mangohud"),
            gpu_saved: GpuControls::load(),
            gpu_edit: HashMap::new(),
            pending_gpu: None,
            hist: None,
            hist_at: None,
            hist_secs: 3600,
            web_active: false,
            mach: Default::default(),
            nv_status: None,
            board_edit: None,
            peer_link: String::new(),
            notify_edit: None,
            vm_ui: Default::default(),
            peer_name: String::new(),
            web_checked: None,
            filter: String::new(),
            pending_fix: None,
            llm_cfg: None,
            models: None,
            llm_presets: None,
            llm_preset_name: String::new(),
            local_srv: Default::default(),
            agent: Default::default(),
            ai_apps: None,
            ai_running: (None, Vec::new(), Vec::new()),
            ai_edit: None,
            ctx,
            groups: vec![],
            profiles: Profiles::default(),
            loads: HashMap::new(),
            prev_cpu: procfs::cpu_times(),
            last: Instant::now() - Duration::from_secs(10),
            daemon_ok: false,
            toast: None,
            live: HashMap::new(),
            sparks: HashMap::new(),
            mem_sys: (0, 0),
            // NUMAPILOT_GUI_TAB=N opens straight on tab N (0 = Programs): for screenshots
            tab: std::env::var("NUMAPILOT_GUI_TAB")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .and_then(|i| TABS.get(i))
                .map(|t| t.0)
                .unwrap_or(Tab::Programs),
            my_uid: unsafe { libc::getuid() },
            only_mine: true,
            desktop_cache: HashMap::new(),
            bg_msgs: Arc::new(Mutex::new(vec![])),
            launchers: Arc::new(Mutex::new(None)),
            cpu_opts,
            gpu_opts,
        };
        app.refresh();
        app
    }

    fn refresh(&mut self) {
        let cur = prof::time("r cpu_times", procfs::cpu_times);
        self.loads = node_loads(&self.topo, &self.prev_cpu, &cur);
        let prev: HashMap<usize, (u64, u64)> =
            self.prev_cpu.iter().map(|&(c, b, t)| (c, (b, t))).collect();
        self.cpu_loads = cur
            .iter()
            .filter_map(|&(c, b, t)| {
                let (pb, pt) = prev.get(&c)?;
                let dt = t.saturating_sub(*pt).max(1);
                Some((c, b.saturating_sub(*pb) as f32 / dt as f32))
            })
            .collect();
        for (c, l) in &self.cpu_loads {
            self.cpu_sparks.entry(*c).or_default().push(*l);
        }
        // processor power: the service measures it and publishes it in hw.json
        let hwj = prof::time("r hw.json", || {
            std::fs::read_to_string(numapilot::learned::run_dir().join("hw.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        });
        // turbo table (the service reads the MSRs) and cores awake per processor
        if let Some(t) = hwj
            .as_ref()
            .and_then(|v| v.get("turbo"))
            .and_then(|t| serde_json::from_value(t.clone()).ok())
        {
            self.turbo_tables = t;
        }
        if self.tab == Tab::Map {
            let all: Vec<usize> = self
                .topo
                .nodes
                .iter()
                .flat_map(|n| n.cpus.clone())
                .collect();
            let cur = numapilot::turbo::deep_time(&all);
            let now = Instant::now();
            if let Some((prev, at)) = &self.deep_prev {
                let dt = now.duration_since(*at).as_micros() as f64;
                for n in &self.topo.nodes {
                    let a = numapilot::turbo::awake_cores(prev, &cur, dt, &n.cores);
                    self.awake.insert(n.id as u32, a);
                }
            }
            self.deep_prev = Some((cur, now));
        } else {
            self.deep_prev = None;
        }
        self.cpu_power = hwj
            .and_then(|v| {
                v.get("power")?.as_object().map(|o| {
                    o.iter()
                        .filter_map(|(k, w)| Some((k.parse::<u32>().ok()?, w.as_f64()?)))
                        .collect()
                })
            })
            .unwrap_or_default();
        {
            // cpufreq or, without it (BC-250), /proc/cpuinfo
            let mhz = prof::time("r cur_mhz_all", numapilot::cpuctl::cur_mhz_all);
            for c in self.cpu_loads.keys() {
                if let Some(m) = mhz.get(c) {
                    self.cpu_freq.insert(*c, *m);
                }
            }
        }
        for (pkg, t) in prof::time("r package_temps", numapilot::cpuctl::package_temps) {
            let e = self.temp_spark.entry(pkg).or_default();
            // escala 30–100 °C
            e.0.push(((t - 30.0) / 70.0) as f32);
            e.1 = t;
        }
        // Memory allocations on the other socket (numastat), per second.
        let dt = self.prev_numa_t.elapsed().as_secs_f64().max(0.1);
        self.prev_numa_t = Instant::now();
        for n in &self.topo.nodes {
            let st = prof::time("r numastat", || procfs::numastat(n.id));
            let other = st.get("other_node").copied().unwrap_or(0);
            let hit = st.get("local_node").copied().unwrap_or(0) + other;
            if let Some((po, ph)) = self.prev_numa.get(&n.id) {
                let d_other = other.saturating_sub(*po) as f64;
                let d_all = hit.saturating_sub(*ph).max(1) as f64;
                self.numa_rates
                    .insert(n.id, (d_other / dt, d_other / d_all));
            }
            self.prev_numa.insert(n.id, (other, hit));
        }
        if self
            .bench_checked
            .is_none_or(|t| t.elapsed() > Duration::from_secs(10))
        {
            self.bench = numapilot::bench::load();
            self.bench_checked = Some(Instant::now());
        }
        self.prev_cpu = cur;
        // Live readings (once a second) and the last minute for the sparklines.
        self.mem_sys = prof::time("r mem_system", mem_system);
        let (mu, mt) = self.mem_sys;
        self.sparks
            .entry("mem".into())
            .or_default()
            .push(mu as f32 / mt.max(1) as f32);
        for n in &self.topo.nodes {
            let l = self.loads.get(&n.id).copied().unwrap_or(0.0) as f32;
            self.sparks
                .entry(format!("cpu{}", n.id))
                .or_default()
                .push(l);
        }
        for g in &self.topo.gpus {
            let l = prof::time("r gpu sensors", || {
                let s = numapilot::gpuctl::read_sensors(&g.pci);
                Live {
                    busy: g.busy_percent().map(|b| b as f32 / 100.0),
                    temp: s.control_temp(),
                    power: s.power_w,
                    vram: g.vram_used_total(),
                }
            });
            self.sparks
                .entry(format!("gpu{}", g.pci))
                .or_default()
                .push(l.busy.unwrap_or(0.0));
            self.live.insert(g.pci.clone(), l);
        }
        self.daemon_ok = std::fs::metadata(daemon::state_path())
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .is_some_and(|d| d < Duration::from_secs(5));
        let rows: Vec<Row> = prof::time("r read_state", daemon::read_state)
            .unwrap_or_default()
            .into_iter()
            .filter(|r| !self.only_mine || r.uid == self.my_uid)
            .collect();
        self.groups = prof::time("r group_rows", || group_rows(&rows));
        let (d, n) = prof::time("r io", || self.io.sample());
        let mut push = |k: String, a: f64, b: f64| {
            let h = self.io_hist.entry(k).or_default();
            for (q, v) in [(&mut h.0, a), (&mut h.1, b)] {
                if q.len() >= theme::Spark::LEN {
                    q.pop_front();
                }
                q.push_back(v as f32);
            }
        };
        for x in &d {
            push(format!("disk:{}", x.name), x.read_bps, x.write_bps);
        }
        for x in &n {
            push(format!("net:{}", x.name), x.rx_bps, x.tx_bps);
        }
        self.disk_rates = d;
        self.net_rates = n;
        // memory (PSS: memory shared between processes counts only once) and GPU of each
        // process; each program's is the sum
        // per-process memory, GPU and disk: only the Programs tab and the Adjust window show them
        if self.tab == Tab::Programs || self.editor.is_some() {
            prof::time("r progs.sample", || self.progs.sample(&self.groups));
        }
        self.prog_mem = self
            .groups
            .iter()
            .map(|g| {
                let b: u64 = g
                    .pids
                    .iter()
                    .filter_map(|p| self.progs.pid_mem.get(p))
                    .sum();
                (g.key.clone(), b)
            })
            .collect();
        self.profiles = prof::time("r profiles", Profiles::load);
        self.last = Instant::now();
        let msgs: Vec<(String, bool)> = self
            .bg_msgs
            .lock()
            .map(|mut v| v.drain(..).collect())
            .unwrap_or_default();
        if let Some((m, ok)) = msgs.into_iter().last() {
            self.toast(m, ok);
        }
    }

    pub(crate) fn toast(&mut self, msg: impl Into<String>, ok: bool) {
        let m = msg.into();
        if ok {
            numapilot::log::info(&crate::tf!("on-screen notice: {m}", "aviso na tela: {m}"));
        } else {
            numapilot::log::warn(&crate::tf!("on-screen notice: {m}", "aviso na tela: {m}"));
        }
        self.toast = Some((m, ok, Instant::now()));
    }

    /// Runs a command in the background and shows the output in a small window.
    pub(crate) fn start_job(&mut self, title: impl Into<String>, argv: Vec<String>) {
        if self.job.as_ref().is_some_and(|j| j.finished().is_none()) {
            self.toast(
                crate::i18n::tr("Wait for the previous command to finish"),
                false,
            );
            self.show_job = true;
            return;
        }
        self.job = Some(jobs::run(title, argv, self.ctx.clone()));
        self.show_job = true;
    }

    fn job_window(&mut self, ctx: &egui::Context) {
        let Some(job) = self.job.clone() else { return };
        if !self.show_job {
            return;
        }
        let mut open = true;
        let status = match job.finished() {
            None => crate::i18n::tr("running…"),
            Some(true) => crate::i18n::tr("finished"),
            Some(false) => crate::i18n::tr("failed"),
        };
        egui::Window::new(format!("{} — {status}", job.title))
            .id(egui::Id::unique("numapilot-job"))
            .open(&mut open)
            .default_size([720.0, 360.0])
            .resizable(true)
            .show(ctx, |ui| {
                if job.finished().is_none() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(crate::i18n::tr(
                            "you can close this window; the command keeps running in the background",
                        ));
                    });
                }
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(job.text()).monospace().small()).wrap(),
                        );
                    });
            });
        if !open {
            self.show_job = false;
        }
    }

    /// Card that says which shortcuts saving a choice adjusted, with Undo (20 s).
    fn launcher_notice(&mut self, ui: &mut egui::Ui) {
        let p = crate::theme::pal(ui);
        let cur = self.launchers.lock().ok().and_then(|g| g.clone());
        let Some((key, r, t)) = cur.filter(|c| c.2.elapsed() < Duration::from_secs(20)) else {
            return;
        };
        let mut undo = false;
        let mut close = false;
        egui::Area::new(ui.make_persistent_id("launcher-notice"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -76.0))
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(460.0);
                        if !r.wrapped.is_empty() {
                            let names: Vec<String> = r
                                .wrapped
                                .iter()
                                .map(|(f, n)| {
                                    let n = if n.is_empty() {
                                        f.file_name().unwrap_or_default().to_string_lossy().to_string()
                                    } else {
                                        n.clone()
                                    };
                                    let at = if numapilot::desktop::desktop_folder()
                                        .is_some_and(|d| f.starts_with(d))
                                    {
                                        crate::i18n::tr("desktop")
                                    } else {
                                        crate::i18n::tr("menu")
                                    };
                                    format!("{n} ({at})")
                                })
                                .collect();
                            ui.label(
                                RichText::new(crate::tf!(
                                    "These shortcuts now open the program through numapilot, so the chosen card applies: {}",
                                    "Estes atalhos agora abrem o programa pelo numapilot, para a placa escolhida valer: {}",
                                    names.join(", ")
                                ))
                                .color(p.text),
                            );
                        } else {
                            ui.label(
                                RichText::new(crate::tf!(
                                    "{} shortcut(s) back to the original (the choice no longer needs numapilot to open the program).",
                                    "{} atalho(s) de volta ao original (a escolha não precisa mais do numapilot para abrir o programa).",
                                    r.restored.len()
                                ))
                                .color(p.text),
                            );
                        }
                        ui.horizontal(|ui| {
                            if !r.wrapped.is_empty()
                                && ui
                                    .button(crate::i18n::tr("Undo"))
                                    .on_hover_text(crate::i18n::tr(
                                        "Puts the shortcuts back as they were; saving this program's choice will not change them again (\"Use in the menu\" does).",
                                    ))
                                    .clicked()
                            {
                                undo = true;
                            }
                            if ui.button(crate::i18n::tr("OK")).clicked() {
                                close = true;
                            }
                        });
                    });
            });
        ui.ctx().request_repaint_after(Duration::from_millis(500));
        if undo {
            let files: Vec<PathBuf> = r.wrapped.iter().map(|(f, _)| f.clone()).collect();
            match numapilot::desktop::undo_launchers(&key, &files) {
                Ok(()) => {
                    numapilot::desktop::refresh_menu();
                    self.toast(crate::i18n::tr("Shortcuts put back as they were"), true);
                }
                Err(e) => self.toast(
                    crate::tf!("Could not undo: {e}", "Não consegui desfazer: {e}"),
                    false,
                ),
            }
        }
        if (undo || close)
            && let Ok(mut g) = self.launchers.lock()
            && g.as_ref().is_some_and(|c| c.2 == t)
        {
            *g = None;
        }
    }

    pub(crate) fn send(&mut self, req: Request) {
        // the program's own shortcuts open it through numapilot when the choice needs it
        // (graphics card, what it sees, upscaler), and go back when it no longer does
        let sync = match &req {
            Request::SetProfile { key, profile, pid } => {
                Some((key.clone(), Some(profile.clone()), *pid))
            }
            Request::DeleteProfile { key, pid } => Some((key.clone(), None, *pid)),
            _ => None,
        };
        if let Some((key, profile, pid)) = sync {
            let out = self.launchers.clone();
            let ctx = self.ctx.clone();
            std::thread::spawn(move || {
                let exe = pid.and_then(numapilot::procfs::exe);
                let r = numapilot::desktop::sync_launchers(&key, profile.as_ref(), exe.as_deref());
                if !r.changed() && r.errors.is_empty() {
                    return;
                }
                for e in &r.errors {
                    numapilot::log::warn(&crate::tf!(
                        "shortcut not adjusted: {e}",
                        "atalho não ajustado: {e}"
                    ));
                }
                for (f, _) in &r.wrapped {
                    numapilot::log::info(&crate::tf!(
                        "shortcut {} now opens {key} through numapilot",
                        "atalho {} agora abre {key} pelo numapilot",
                        f.display()
                    ));
                }
                for f in &r.restored {
                    numapilot::log::info(&crate::tf!(
                        "shortcut {} restored to the original",
                        "atalho {} voltou ao original",
                        f.display()
                    ));
                }
                if r.changed() {
                    numapilot::desktop::refresh_menu();
                }
                if let Ok(mut g) = out.lock() {
                    *g = Some((key, r, Instant::now()));
                }
                ctx.request_repaint();
            });
        }
        // the request, summarized (without the large data)
        let what = match &req {
            // may contain the notification topic/password
            Request::SetNotify { .. } => "SetNotify { … }".to_string(),
            r => format!("{r:?}"),
        };
        numapilot::log::info(&crate::tf!(
            "request to the service: {}",
            "pedido ao serviço: {}",
            what.chars().take(300).collect::<String>()
        ));
        // A profile that picks some of the cores, with this processor's cache order never
        // measured: measure first (a few seconds, in the background), then save, so the
        // fastest cores are the ones chosen.
        if let Request::SetProfile { profile, .. } = &req
            && profile.picks_subset(numapilot::machine::sched_ext_active())
            && numapilot::corebench::needs_measure(&self.topo)
        {
            self.toast(
                crate::i18n::tr(
                    "Measuring the cache latency of each core before applying (first time, a few seconds)…",
                )
                .to_string(),
                true,
            );
            let topo = self.topo.clone();
            let msgs = self.bg_msgs.clone();
            std::thread::spawn(move || {
                let push = |m: String, ok: bool| {
                    if let Ok(mut v) = msgs.lock() {
                        v.push((m, ok));
                    }
                };
                match numapilot::corebench::measure_and_store(&topo, &mut |_| {}) {
                    Ok(r) => push(numapilot::corebench::summary(&r), true),
                    Err(e) => push(
                        crate::tf!(
                            "measurement not stored ({e}); cores in the system order",
                            "medição não guardada ({e}); núcleos na ordem do sistema"
                        ),
                        false,
                    ),
                }
                match ctl::send(&req) {
                    Ok(r) => push(r.message, r.ok),
                    Err(e) => push(format!("{e:#}"), false),
                }
            });
            return;
        }
        match ctl::send(&req) {
            Ok(r) => self.toast(r.message, r.ok),
            Err(e) => self.toast(format!("{e:#}"), false),
        }
        self.last = Instant::now() - Duration::from_secs(10); // refresh now
    }

    fn profile_of(&self, key: &str) -> Profile {
        self.profiles.get(key).cloned().unwrap_or_default()
    }

    fn desktop_for(&mut self, exe: &str) -> Option<PathBuf> {
        if exe.is_empty() {
            return None;
        }
        self.desktop_cache
            .entry(exe.to_string())
            .or_insert_with(|| desktop::find_for_exe(exe))
            .clone()
    }

    /// Temperature, power and average frequency of a processor ("61 °C · 25 W · 4.2 GHz").
    pub(crate) fn cpu_info(&self, n: &numapilot::topo::Node) -> String {
        let mut v = vec![];
        let pkg = n.id as u32;
        if let Some((_, t)) = self.temp_spark.get(&pkg) {
            v.push(format!("{t:.0} °C"));
        }
        if let Some(w) = self.cpu_power.get(&pkg) {
            v.push(format!("{w:.0} W"));
        }
        let f: Vec<u64> = n
            .cpus
            .iter()
            .filter_map(|c| self.cpu_freq.get(c).copied())
            .collect();
        if !f.is_empty() {
            let avg = f.iter().sum::<u64>() as f64 / f.len() as f64;
            v.push(format!("{:.1} GHz", avg / 1000.0));
        }
        v.join(" · ")
    }

    /// Side menu.
    fn nav(&mut self, ui: &mut egui::Ui, height: f32) {
        let p = theme::pal(ui);
        let top = ui.min_rect().top();
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            // mark: two sockets side by side, one lit
            let (r, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
            let pt = ui.painter();
            pt.rect_filled(
                r,
                egui::CornerRadius::same(6),
                p.accent.gamma_multiply(0.18),
            );
            let (a, b) = r.shrink(5.0).split_left_right_at_fraction(0.5);
            pt.rect_filled(
                a.shrink2(egui::vec2(1.0, 0.0)),
                egui::CornerRadius::same(2),
                p.accent,
            );
            pt.rect_filled(
                b.shrink2(egui::vec2(1.0, 0.0)),
                egui::CornerRadius::same(2),
                p.accent.gamma_multiply(0.45),
            );
            ui.label(
                RichText::new("numapilot")
                    .size(19.0)
                    .family(egui::FontFamily::Name(theme::BOLD.into()))
                    .color(p.text),
            );
        });
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(11.5)
                    .color(p.weak),
            );
        });
        ui.add_space(4.0);
        // grouped like the things they control; the tab numbers (TABS order) stay the same
        let groups: [(&str, &[Tab]); 4] = [
            (
                i18n::tr("Programs"),
                &[
                    Tab::Programs,
                    Tab::Installed,
                    Tab::Profiles,
                    Tab::Shortcuts,
                    Tab::Startup,
                    Tab::Services,
                ],
            ),
            ("Hardware", &[Tab::Map, Tab::Gpus, Tab::Machine]),
            (
                i18n::tr("Tools"),
                &[Tab::Lab, Tab::Llm, Tab::Stream, Tab::Anr],
            ),
            (i18n::tr("System"), &[Tab::Settings, Tab::Tests]),
        ];
        for (name, tabs) in groups {
            let shown: Vec<_> = tabs
                .iter()
                .filter_map(|t| TABS.iter().find(|x| x.0 == *t))
                // tabs hidden in Settings (the one open now never disappears)
                .filter(|(t, _, label, _)| {
                    !self.hidden_tabs.iter().any(|h| h == label) || self.tab == *t
                })
                .collect();
            if shown.is_empty() {
                continue;
            }
            theme::nav_group(ui, name);
            for (t, icon, label, _) in shown {
                if theme::nav_item(ui, icon, i18n::tr(label), self.tab == *t).clicked() {
                    self.tab = *t;
                }
                ui.add_space(1.0);
            }
        }
        // theme row: pushed to the bottom when there is room, right after the tabs otherwise
        const THEME_ROW: f32 = 52.0;
        let used = ui.min_rect().bottom() - top;
        ui.add_space((height - used - THEME_ROW).max(10.0));
        {
            ui.label(RichText::new(i18n::tr("Theme")).size(11.5).color(p.weak));
            let mut pref = ui.ctx().options(|o| o.theme_preference);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (v, l) in [
                    (egui::ThemePreference::System, i18n::tr("System")),
                    (egui::ThemePreference::Light, i18n::tr("Light")),
                    (egui::ThemePreference::Dark, i18n::tr("Dark")),
                ] {
                    if ui
                        .selectable_label(pref == v, RichText::new(l).size(12.0))
                        .clicked()
                    {
                        pref = v;
                        ui.ctx().set_theme(v);
                        theme::save_theme(v);
                    }
                }
            });
            ui.add_space(6.0);
        }
    }

    /// Top: page title, service state and the live meters.
    fn header(&mut self, ui: &mut egui::Ui) {
        let p = theme::pal(ui);
        let (title, sub) = TABS
            .iter()
            .find(|t| t.0 == self.tab)
            .map(|t| (t.2, t.3))
            .unwrap_or(("", ""));
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(i18n::tr(title))
                        .size(22.0)
                        .family(egui::FontFamily::Name(theme::BOLD.into())),
                );
                ui.label(RichText::new(i18n::tr(sub)).color(p.weak).size(13.0));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.daemon_ok {
                    theme::chip(ui, i18n::tr("Service running"), p.ok);
                } else {
                    theme::chip(ui, i18n::tr("Service stopped"), p.err);
                }
                if self.job.is_some()
                    && !self.show_job
                    && ui.button(crate::i18n::tr("Last command")).clicked()
                {
                    self.show_job = true;
                }
            });
        });
        if !self.daemon_ok {
            ui.add_space(6.0);
            egui::Frame::new()
                .fill(p.err.gamma_multiply(0.12))
                .stroke(egui::Stroke::new(1.0, p.err.gamma_multiply(0.5)))
                .corner_radius(10)
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(i18n::tr(
                                "The numapilot service is not running: choices are not applied.",
                            ))
                            .color(p.err),
                        );
                        if ui.button(i18n::tr("Start the service")).clicked() {
                            self.start_job(
                                crate::i18n::tr("Start the service"),
                                vec![
                                    "pkexec".into(),
                                    "systemctl".into(),
                                    "enable".into(),
                                    "--now".into(),
                                    "numapilot".into(),
                                ],
                            );
                        }
                    });
                });
        }
        ui.add_space(10.0);
        ui.with_layout(
            egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true),
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
                let multi = self.topo.nodes.len() > 1;
                let cards =
                    self.topo.nodes.len() + usize::from(self.mem_sys.1 > 0) + self.topo.gpus.len();
                let width = theme::metric_width(ui.available_width(), cards, 12.0);
                let tall = self
                    .topo
                    .gpus
                    .iter()
                    .any(|g| self.live.get(&g.pci).is_some_and(|l| l.vram.is_some()));
                for n in self.topo.nodes.clone() {
                    let l = self.loads.get(&n.id).copied().unwrap_or(0.0) as f32;
                    let cores = n.physical_cores.max(n.cores.len());
                    let name = if multi {
                        // what tells the cards apart comes first: the end is cut when narrow
                        crate::tf!(
                            "Socket {} · {cores} cores · {}",
                            "Socket {} · {cores} núcleos · {}",
                            n.id,
                            self.cpu_name
                        )
                    } else {
                        crate::tf!("{} · {cores} cores", "{} · {cores} núcleos", self.cpu_name)
                    };
                    let info = self.cpu_info(&n);
                    let key = format!("cpu{}", n.id);
                    theme::metric(
                        ui,
                        &theme::Metric {
                            key: &key,
                            name: &name,
                            big: &format!("{:.0}%", l * 100.0),
                            small: &info,
                            frac: l,
                            color: p.accent,
                            spark: self.sparks.get(&key),
                            extra: None,
                            width,
                            tall,
                        },
                    );
                }
                let (mu, mt) = self.mem_sys;
                if mt > 0 {
                    theme::metric(
                        ui,
                        &theme::Metric {
                            key: "mem",
                            name: crate::i18n::tr("Memory"),
                            big: &format!("{:.1} GB", mu as f64 / 1048576.0),
                            small: &crate::tf!("of {:.0} GB", "de {:.0} GB", mt as f64 / 1048576.0),
                            frac: mu as f32 / mt as f32,
                            color: Color32::from_rgb(0x9b, 0x7b, 0xff),
                            spark: self.sparks.get("mem"),
                            extra: None,
                            width,
                            tall,
                        },
                    );
                }
                for g in self.topo.gpus.clone() {
                    let l = self.live.get(&g.pci).cloned().unwrap_or_default();
                    let mut info: Vec<String> = vec![];
                    if let Some(t) = l.temp {
                        info.push(format!("{t:.0} °C"));
                    }
                    if let Some(w) = l.power {
                        info.push(format!("{w:.0} W"));
                    }
                    let busy = l.busy.unwrap_or(0.0);
                    let key = format!("gpu{}", g.pci);
                    let vram = l.vram.map(|(u, t)| {
                        (
                            format!(
                                "VRAM  {:.1} / {} GB",
                                u as f64 / 1073741824.0,
                                // integrated GPUs have 0.5 GB: "/ 0 GB" was confusing
                                if t < 10 * 1073741824 {
                                    format!("{:.1}", t as f64 / 1073741824.0)
                                } else {
                                    format!("{:.0}", t as f64 / 1073741824.0)
                                }
                            ),
                            u as f32 / t.max(1) as f32,
                        )
                    });
                    theme::metric(
                        ui,
                        &theme::Metric {
                            key: &key,
                            name: &format!("{} · {}", g.alias, g.short_name()),
                            big: &format!("{:.0}%", busy * 100.0),
                            small: &info.join(" · "),
                            frac: busy,
                            color: Color32::from_rgb(0x2d, 0xc4, 0xa8),
                            spark: self.sparks.get(&key),
                            extra: vram.as_ref().map(|(t, f)| (t.as_str(), *f)),
                            width,
                            tall,
                        },
                    );
                }
            },
        );
    }

    fn programs(&mut self, ui: &mut egui::Ui) {
        programs::ui(self, ui);
    }

    /// Refresh on the next frame (after changing the filter or ending a program).
    pub(crate) fn force_refresh(&mut self) {
        self.last = Instant::now() - Duration::from_secs(10);
    }

    /// numapilot's controls for a program (inside the open table row).
    fn program_row(&mut self, ui: &mut egui::Ui, g: &Group) {
        let prof = self.profile_of(&g.key);
        // Usage: cores and memory (with the limit, if any)
        ui.vertical(|ui| {
            ui.set_min_width(110.0);
            ui.label(crate::tf!("{:.1} cores", "{:.1} núcleos", g.cores));
            ui.label(
                RichText::new(if g.steam {
                    format!("Steam · {}", g.key)
                } else {
                    truncate(&g.exe, 42)
                })
                .small()
                .weak(),
            );
            if let Some(b) = self.prog_mem.get(&g.key).copied().filter(|b| *b > 0) {
                match prof.mem_max_gb {
                    Some(lim) => {
                        let f = b as f64 / (lim * 1073741824.0);
                        let p = theme::pal(ui);
                        let c = if f >= 0.95 {
                            p.err
                        } else if f >= 0.8 {
                            p.warn
                        } else {
                            p.weak
                        };
                        ui.label(
                            RichText::new(crate::tf!(
                                "{} of {lim:.1} GB",
                                "{} de {lim:.1} GB",
                                fmt_bytes(b)
                            ))
                            .small()
                            .color(c),
                        )
                        .on_hover_text(crate::i18n::tr("Memory in use / limit chosen in Adjust…"));
                        theme::meter(
                            ui,
                            f as f32,
                            100.0,
                            theme::level_color(&p, f as f32, p.accent),
                        );
                    }
                    None => {
                        ui.label(RichText::new(fmt_bytes(b)).small().weak())
                            .on_hover_text(crate::i18n::tr(
                                "Memory in use by the program (adding up its processes)",
                            ));
                    }
                }
            }
        });
        // Where it is now
        ui.vertical(|ui| {
            ui.set_min_width(170.0);
            let where_ = match g.nodes.len() {
                0 => crate::i18n::tr("free (all)").to_string(),
                1 => format!("socket {}", g.nodes[0]),
                _ => crate::i18n::tr("both sockets").to_string(),
            };
            let ncpu = numapilot::util::parse_cpulist(&g.cpus).len();
            let total = self.topo.all_cpus().len();
            ui.label(if ncpu > 0 && ncpu < total && !g.nodes.is_empty() {
                format!("{where_} · {ncpu} CPUs")
            } else {
                where_
            });
            let gpu = if g.gpus.is_empty() { crate::i18n::tr("no GPU").to_string() } else { format!("GPU {}", g.gpus.join(", ")) };
            ui.label(RichText::new(format!("{gpu} · {}", g.origin)).small().weak());
            let tot: u64 = g.mem.iter().sum();
            if tot >= 64 && self.topo.nodes.len() > 1 {
                let local: u64 = g.mem.iter().enumerate().filter(|(n, _)| g.nodes.contains(n)).map(|(_, v)| *v).sum();
                let pct = if g.nodes.is_empty() { 100.0 } else { local as f64 * 100.0 / tot as f64 };
                let txt = crate::tf!("memory {:.1} GB · {pct:.0}% local", "memória {:.1} GB · {pct:.0}% local", tot as f64 / 1024.0);
                if pct < 80.0 {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(txt).small().color(crate::theme::warn()))
                            .on_hover_text(crate::i18n::tr("Part of the memory is on the other socket: every access to it is slower."));
                        if crate::theme::small(ui, crate::i18n::tr("fix")).clicked() {
                            self.pending_fix = Some(g.key.clone());
                        }
                    });
                } else {
                    ui.label(RichText::new(txt).small().weak());
                }
            }
        });
        // Processador
        let mut cpu = prof.cpu.clone();
        let cpu_text = self
            .cpu_opts
            .iter()
            .find(|(v, _)| *v == cpu)
            .map(|(_, t)| t.clone())
            .unwrap_or(cpu.clone());
        egui::ComboBox::from_id_salt(format!("cpu-{}", g.key))
            .selected_text(cpu_text)
            .width(190.0)
            .show_ui(ui, |ui| {
                for (v, t) in &self.cpu_opts {
                    ui.selectable_value(&mut cpu, v.clone(), t);
                }
            });
        // Graphics card
        let cur = (prof.gpu.clone(), prof.usage.clone());
        let mut sel = cur.clone();
        let gpu_text = self
            .gpu_opts
            .iter()
            .find(|(gg, u, _)| *gg == cur.0 && (*u == cur.1 || cur.0 == "auto" || cur.0 == "none"))
            .map(|(_, _, t)| t.clone())
            .unwrap_or_else(|| format!("{} ({})", cur.0, cur.1));
        ui.vertical(|ui| {
            egui::ComboBox::from_id_salt(format!("gpu-{}", g.key))
                .selected_text(gpu_text)
                .width(250.0)
                .show_ui(ui, |ui| {
                    for (gg, u, t) in &self.gpu_opts {
                        ui.selectable_value(&mut sel, (gg.clone(), u.clone()), t);
                    }
                });
            if prof.gpu != "auto"
                && prof.gpu != "none"
                && !g.gpus.is_empty()
                && !g.gpus.contains(&prof.gpu)
            {
                ui.label(
                    RichText::new(crate::i18n::tr("reopen the program to switch the GPU"))
                        .small()
                        .color(crate::theme::warn()),
                );
            }
        });
        // Actions
        let mut action: Option<&str> = None;
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::tr("Adjust…")).on_hover_text(crate::i18n::tr("Cores, memory, priority, GPU and ready-made profiles")).clicked() {
                action = Some("edit");
            }
            if g.steam {
                if ui.button(crate::i18n::tr("Copy Steam option")).on_hover_text(crate::tf!(
                    "Paste into the game's Properties → Launch options:\n{STEAM_OPTION}\n(once per game; after that the GPU chosen here always applies)", "Cole nas Propriedades do jogo → Opções de inicialização:\n{STEAM_OPTION}\n(uma vez por jogo; depois a GPU escolhida aqui vale sempre)"
                )).clicked() {
                    action = Some("steam");
                }
            } else {
                let mine = g.uid == self.my_uid;
                if ui.add_enabled(mine, egui::Button::new(crate::i18n::tr("Reopen")))
                    .on_hover_text(crate::i18n::tr("Closes and opens it again with the chosen CPU and GPU"))
                    .clicked()
                {
                    action = Some("relaunch");
                }
                if mine {
                    let at_login = numapilot::startup::find_for_exe(&g.exe).filter(|i| i.enabled);
                    let txt = if at_login.is_some() { crate::i18n::tr("Opens at startup: yes") } else { crate::i18n::tr("Open at startup") };
                    if ui
                        .button(txt)
                        .on_hover_text(if at_login.is_some() {
                            crate::i18n::tr("Already opens when you log in. Click to stop that (the Startup tab has everything).")
                        } else {
                            crate::i18n::tr("Makes this program open when you log in (the Startup tab has everything)")
                        })
                        .clicked()
                    {
                        action = Some(if at_login.is_some() { "login-off" } else { "login-on" });
                    }
                }
                if let Some(d) = self.desktop_for(&g.exe) {
                    let on = desktop::is_overridden(&d);
                    let txt = if on { crate::i18n::tr("In the menu: yes") } else { crate::i18n::tr("Use in the menu") };
                    if ui.button(txt).on_hover_text(if on {
                        crate::i18n::tr("The menu shortcut already opens through numapilot. Click to undo.")
                    } else {
                        crate::i18n::tr("Makes the menu shortcut open this program through numapilot, so the chosen GPU always applies.")
                    }).clicked() {
                        action = Some(if on { "menu-off" } else { "menu-on" });
                    }
                }
            }
        });

        if cpu != prof.cpu || sel != cur {
            let profile = Profile {
                label: g.label.clone(),
                cpu,
                gpu: sel.0,
                usage: sel.1,
                ..prof.clone()
            };
            self.send(Request::SetProfile {
                key: g.key.clone(),
                profile,
                pid: Some(g.main_pid),
            });
        }
        match action {
            Some("edit") => {
                self.editor = Some(editor::Editor::new(
                    &g.key,
                    &g.label,
                    Some(g.main_pid),
                    &g.cpus,
                    &g.mem,
                    prof.clone(),
                ));
            }
            Some("steam") => {
                ui.ctx().copy_text(STEAM_OPTION.to_string());
                self.toast(
                    crate::i18n::tr("Copied! Paste into Steam → game Properties → Launch options."),
                    true,
                );
            }
            Some("relaunch") => {
                relaunch(g, self.bg_msgs.clone());
                self.toast(
                    crate::tf!("Reopening {}...", "Reabrindo {}...", g.label),
                    true,
                );
            }
            Some("menu-on") => {
                if let Some(d) = self.desktop_for(&g.exe) {
                    match desktop::install_override(&d) {
                        Ok(p) => self.toast(
                            crate::tf!(
                                "Menu shortcut adjusted ({})",
                                "Atalho do menu ajustado ({})",
                                p.display()
                            ),
                            true,
                        ),
                        Err(e) => self.toast(
                            crate::tf!(
                                "Could not adjust the shortcut: {e}",
                                "Não consegui ajustar o atalho: {e}"
                            ),
                            false,
                        ),
                    }
                }
            }
            Some("login-on") => {
                match numapilot::startup::add_running(g.main_pid, &g.label) {
                    Ok(_) => self.toast(
                        crate::tf!(
                            "{} will open when you log in",
                            "{} vai abrir quando você entrar na sessão",
                            g.label
                        ),
                        true,
                    ),
                    Err(e) => self.toast(e, false),
                }
                self.startup.invalidate();
            }
            Some("login-off") => {
                if let Some(it) = numapilot::startup::find_for_exe(&g.exe) {
                    match numapilot::startup::set_enabled(&it, false) {
                        Ok(_) => self.toast(
                            crate::tf!(
                                "{} no longer opens at startup",
                                "{} não abre mais ao iniciar",
                                g.label
                            ),
                            true,
                        ),
                        Err(e) => self.toast(e, false),
                    }
                }
                self.startup.invalidate();
            }
            Some("menu-off") => {
                if let Some(d) = self.desktop_for(&g.exe) {
                    match desktop::remove_override(&d) {
                        Ok(()) => self.toast(
                            crate::i18n::tr("Menu shortcut restored to the original"),
                            true,
                        ),
                        Err(e) => self.toast(
                            crate::tf!("Could not undo: {e}", "Não consegui desfazer: {e}"),
                            false,
                        ),
                    }
                }
            }
            _ => {}
        }
    }

    fn profiles_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(crate::i18n::tr(
                "Programs with their own choices. The ones not listed here stay on automatic.",
            ))
            .weak(),
        );
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.profiles.map.is_empty(), egui::Button::new(crate::i18n::tr("Export…")))
                .on_hover_text(crate::i18n::tr("Writes all choices to a file, to take to another PC or share."))
                .clicked()
            {
                let f = numapilot::profiles::export_path();
                match std::fs::write(&f, numapilot::profiles::export_text()) {
                    Ok(()) => self.toast(crate::tf!("Choices written to {}", "Escolhas gravadas em {}", f.display()), true),
                    Err(e) => self.toast(crate::tf!("Could not write {}: {e}", "Não consegui gravar {}: {e}", f.display()), false),
                }
            }
            ui.separator();
            ui.add(
                egui::TextEdit::singleline(&mut self.import_path)
                    .hint_text(crate::i18n::tr("exported .json file (full path)"))
                    .desired_width(320.0),
            );
            if ui
                .add_enabled(!self.import_path.trim().is_empty(), egui::Button::new(crate::i18n::tr("Import")))
                .on_hover_text(crate::i18n::tr("Brings in the choices from the file. Cores and cards from another PC are adapted (they go back to automatic)."))
                .clicked()
            {
                let path = self.import_path.trim().replace("~/", &format!("{}/", jobs::home().display()));
                self.start_job(
                    crate::i18n::tr("Import choices"),
                    vec![
                        jobs::sibling_abs("numapilot"),
                        "profile".into(),
                        "import".into(),
                        path,
                    ],
                );
            }
        });
        ui.separator();
        if self.profiles.map.is_empty() {
            ui.label(crate::i18n::tr(
                "No saved choices: everything on automatic.",
            ));
            return;
        }
        let items: Vec<(String, Profile)> = self
            .profiles
            .map
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let mut delete = None;
        let mut unshortcut: Option<String> = None;
        let mut edit: Option<(String, Profile)> = None;
        // shortcuts made by numapilot, by key (the folder is read again every few seconds)
        let shortcuts = bg::cached(
            "own-shortcuts",
            Duration::from_secs(3),
            ui.ctx(),
            numapilot::desktop::own_shortcuts,
        )
        .unwrap_or_default();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("profiles")
                .striped(true)
                .num_columns(6)
                .spacing([14.0, 8.0])
                .show(ui, |ui| {
                    for h in [
                        crate::i18n::tr("Program"),
                        crate::i18n::tr("Processor"),
                        crate::i18n::tr("Graphics card"),
                        crate::i18n::tr("GPU usage"),
                        crate::i18n::tr("Frame generation"),
                        "",
                    ] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (k, p) in &items {
                        ui.vertical(|ui| {
                            ui.set_min_width(260.0);
                            ui.label(
                                RichText::new(if p.label.is_empty() { k } else { &p.label })
                                    .strong(),
                            );
                            ui.label(RichText::new(truncate(k, 50)).small().weak());
                            // a program file that is gone (moved, renamed, uninstalled): the
                            // choice no longer applies to anything
                            if k.starts_with('/')
                                && !k.contains('*')
                                && !k.contains(' ')
                                && !std::path::Path::new(k).exists()
                            {
                                ui.label(
                                    RichText::new(crate::i18n::tr(
                                        "this file no longer exists: the choice applies to nothing",
                                    ))
                                    .small()
                                    .color(crate::theme::warn()),
                                );
                            }
                            if let Some(sc) = shortcuts.get(k) {
                                ui.label(
                                    RichText::new(crate::tf!(
                                        "menu shortcut: {}",
                                        "atalho no menu: {}",
                                        sc.file_name().unwrap_or_default().to_string_lossy()
                                    ))
                                    .small()
                                    .weak(),
                                );
                            }
                        });
                        let cpu_t = self
                            .cpu_opts
                            .iter()
                            .find(|(v, _)| *v == p.cpu)
                            .map(|(_, t)| t.clone());
                        ui.label(cpu_t.unwrap_or_else(|| p.cpu.clone()));
                        ui.label(if p.gpu == "auto" {
                            crate::i18n::tr("Automatic").to_string()
                        } else {
                            p.gpu.clone()
                        });
                        ui.label(match p.usage.as_str() {
                            "graphics" => crate::i18n::tr("game / graphics"),
                            "compute" => crate::i18n::tr("AI / ROCm"),
                            _ => crate::i18n::tr("automatic"),
                        });
                        ui.label(match p.present.as_ref().filter(|pr| pr.multiplier > 1) {
                            Some(pr) => format!(
                                "{}× {}",
                                pr.multiplier,
                                crate::i18n::tr(numapilot::present::engine_name(&pr.engine))
                            ),
                            None => crate::i18n::tr("off").to_string(),
                        });
                        ui.horizontal(|ui| {
                            if ui.button(crate::i18n::tr("Adjust…")).clicked() {
                                edit = Some((k.clone(), p.clone()));
                            }
                            if shortcuts.contains_key(k)
                                && ui
                                    .button(crate::i18n::tr("Remove the menu shortcut"))
                                    .on_hover_text(crate::i18n::tr(
                                        "Deletes the shortcut numapilot created for this program. The saved choice stays.",
                                    ))
                                    .clicked()
                            {
                                unshortcut = Some(k.clone());
                            }
                            let confirming = self.confirm_delete.as_deref() == Some(k.as_str());
                            let b = if confirming {
                                egui::Button::new(
                                    RichText::new(crate::i18n::tr("Click again to delete"))
                                        .color(crate::theme::err()),
                                )
                            } else {
                                egui::Button::new(crate::i18n::tr("Delete"))
                            };
                            if ui
                                .add(b)
                                .on_hover_text(crate::i18n::tr(
                                    "Deletes this saved choice: the program goes back to automatic. A menu shortcut numapilot made for it is deleted too.",
                                ))
                                .clicked()
                            {
                                if confirming {
                                    delete = Some(k.clone());
                                    self.confirm_delete = None;
                                } else {
                                    self.confirm_delete = Some(k.clone());
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
        });
        if let Some((k, p)) = edit {
            let label = if p.label.is_empty() {
                k.clone()
            } else {
                p.label.clone()
            };
            self.editor = Some(editor::Editor::new(&k, &label, None, "", &[], p));
        }
        if let Some(key) = delete {
            // a shortcut numapilot made only exists to open the program with this choice
            if numapilot::desktop::remove_shortcut(&key).unwrap_or(false) {
                numapilot::log::info(&crate::tf!(
                    "menu shortcut of {key} deleted with its choice",
                    "atalho do menu de {key} apagado junto com a escolha"
                ));
            }
            self.send(Request::DeleteProfile { key, pid: None });
        }
        if let Some(key) = unshortcut {
            match numapilot::desktop::remove_shortcut(&key) {
                Ok(_) => self.toast(crate::i18n::tr("Menu shortcut removed"), true),
                Err(e) => self.toast(
                    crate::tf!(
                        "Could not remove the shortcut: {e}",
                        "Não consegui remover o atalho: {e}"
                    ),
                    false,
                ),
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let frame_start = Instant::now();
        self.frame(ui);
        // A slow frame means something read the hardware or ran a command while drawing:
        // logged (at most once a minute) so `numapilot log` shows which tab.
        let took = frame_start.elapsed();
        prof::add("frame (all)", took);
        prof::frame(&format!("{:?}", self.tab), ui.ctx());
        static LOGGED: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
        if took > Duration::from_millis(150)
            && let Ok(mut l) = LOGGED.lock()
            && l.is_none_or(|t| t.elapsed() > Duration::from_secs(60))
        {
            *l = Some(Instant::now());
            numapilot::log::warn(&format!(
                "slow frame: {} ms on the {:?} tab",
                took.as_millis(),
                self.tab
            ));
        }
    }
}

impl App {
    fn frame(&mut self, ui: &mut egui::Ui) {
        single::handle(ui.ctx());
        shot(ui.ctx());
        theme::note_theme(ui.ctx());
        // screenshots: NUMAPILOT_GUI_EDIT=KEY opens the Adjust window of a saved profile
        {
            static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if let Ok(key) = std::env::var("NUMAPILOT_GUI_EDIT")
                && !self.profiles.map.is_empty()
                && !DONE.swap(true, std::sync::atomic::Ordering::Relaxed)
            {
                let prof = self.profile_of(&key);
                let label = if prof.label.is_empty() {
                    key.clone()
                } else {
                    prof.label.clone()
                };
                self.editor = Some(editor::Editor::new(&key, &label, None, "", &[], prof));
            }
        }
        if self.last.elapsed() > Duration::from_secs(1) {
            prof::time("refresh (all)", || self.refresh());
        }
        ui.ctx().request_repaint_after(Duration::from_millis(1000));
        let p = theme::pal(ui);
        egui::Panel::left("nav")
            .exact_size(214.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.nav)
                    .inner_margin(egui::Margin::symmetric(12, 14)),
            )
            .show(ui, |ui| {
                // scrolls on short screens; the theme row stays at the bottom when it fits
                let h = ui.available_height();
                egui::ScrollArea::vertical()
                    .id_salt("nav_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.nav(ui, h));
            });
        egui::Panel::top("top")
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin {
                left: 22,
                right: 22,
                top: 16,
                bottom: 10,
            }))
            .show(ui, |ui| {
                // many cards (2 sockets + 3 GPUs) wrap into rows: never more than ~40% of a
                // short screen, the rest scrolls
                let max = (ui.ctx().content_rect().height() * 0.4).max(120.0);
                egui::ScrollArea::vertical()
                    .id_salt("top_scroll")
                    .max_height(max)
                    // the panel keeps last frame's height: let it grow up to `max`
                    .min_scrolled_height(max)
                    .show(ui, |ui| self.header(ui));
            });
        // Floating notice (goes away by itself)
        if let Some((m, ok, t)) = &self.toast
            && t.elapsed() < Duration::from_secs(8)
        {
            let c = if *ok { p.ok } else { p.err };
            egui::Area::new(ui.make_persistent_id("toast"))
                .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -20.0))
                .order(egui::Order::Foreground)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_max_width(460.0);
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 8.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().circle_filled(r.center(), 4.0, c);
                                ui.label(RichText::new(m).color(p.text));
                            });
                        });
                });
            ui.ctx().request_repaint_after(Duration::from_millis(500));
        }
        self.launcher_notice(ui);
        egui::CentralPanel::no_frame()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin {
                left: 22,
                right: 22,
                top: 6,
                bottom: 16,
            }))
            .show(ui, |ui| match self.tab {
                Tab::Programs => self.programs(ui),
                Tab::Map => map::ui(self, ui),
                Tab::Profiles => self.profiles_tab(ui),
                Tab::Gpus => gpus::ui(self, ui),
                Tab::Machine => machine::ui(self, ui),
                Tab::Lab => lab::ui(self, ui),
                Tab::Llm => llm::ui(self, ui),
                Tab::Stream => stream::ui(self, ui),
                Tab::Settings => settings::ui(self, ui),
                Tab::Startup => startup::ui(self, ui),
                Tab::Services => services::ui(self, ui),
                Tab::Tests => checklist::ui(self, ui),
                Tab::Anr => anr::ui(self, ui),
                Tab::Shortcuts => shortcuts::ui(self, ui),
                Tab::Installed => installed::ui(self, ui),
            });
        let ctx = ui.ctx().clone();
        self.job_window(&ctx);
        editor::window(self, &ctx);
        if let Some(key) = self.pending_fix.take() {
            self.send(Request::FixMemory { key });
        }
    }
}

fn truncate(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        let tail: String = s
            .chars()
            .rev()
            .take(n - 1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("…{tail}")
    }
}

/// Closes the program and starts it again through `numapilot run` (the new profile applies).
fn relaunch(g: &Group, msgs: Arc<Mutex<Vec<(String, bool)>>>) {
    let argv = procfs::cmdline(g.main_pid);
    let cwd = std::fs::read_link(format!("/proc/{}/cwd", g.main_pid))
        .unwrap_or_else(|_| PathBuf::from("/"));
    const DROP: &[&str] = &[
        "DRI_PRIME",
        "MESA_VK_DEVICE_SELECT",
        "ROCR_VISIBLE_DEVICES",
        "LSFGVK_GPU",
    ];
    let env: Vec<(String, String)> = procfs::environ(g.main_pid)
        .into_iter()
        .filter(|(k, _)| !DROP.contains(&k.as_str()) && !k.starts_with("NUMAPILOT_"))
        .collect();
    let pids = g.pids.clone();
    let label = g.label.clone();
    std::thread::spawn(move || {
        let push = |m: String, ok: bool| {
            if let Ok(mut v) = msgs.lock() {
                v.push((m, ok));
            }
        };
        if argv.is_empty() {
            push(
                crate::tf!(
                    "Could not read the command line of {label}",
                    "Não consegui ler a linha de comando de {label}"
                ),
                false,
            );
            return;
        }
        for p in &pids {
            unsafe { libc::kill(*p, libc::SIGTERM) };
        }
        let t = Instant::now();
        while pids.iter().any(|p| procfs::alive(*p)) && t.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(200));
        }
        if pids.iter().any(|p| procfs::alive(*p)) {
            push(
                crate::tf!(
                    "{label} did not close; close it manually and open it again",
                    "{label} não fechou; feche manualmente e abra de novo"
                ),
                false,
            );
            return;
        }
        let mut c = std::process::Command::new(desktop::numapilot_bin());
        c.arg("run")
            .arg("--")
            .args(&argv)
            .env_clear()
            .envs(env)
            .current_dir(cwd);
        c.stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        unsafe {
            c.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        match c.spawn() {
            Ok(_) => push(
                crate::tf!(
                    "{label} reopened with the new choice",
                    "{label} reaberto com a nova escolha"
                ),
                true,
            ),
            Err(e) => push(
                crate::tf!(
                    "Could not reopen {label}: {e}",
                    "Não consegui reabrir {label}: {e}"
                ),
                false,
            ),
        }
    });
}

fn main() -> eframe::Result {
    // Menu shortcut of an AI/lab tool: turn on, open, wait, turn off (no window of ours).
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--open") {
        std::process::exit(launch::main(
            args.get(i + 1).map(String::as_str).unwrap_or(""),
        ));
    }
    if std::env::args().any(|a| a == "--tray") {
        numapilot::log::init("tray");
        numapilot::boards::vrm_in_background();
        if let Err(e) = tray::main_loop() {
            numapilot::log::error(&e);
            eprintln!("numapilot: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // There is already a window open: it comes to the front and this one does not open another.
    if std::env::var_os("NUMAPILOT_GUI_SHOT").is_none() && !prof::on() && single::show_existing() {
        return Ok(());
    }
    numapilot::log::init("gui");
    // BC-250 regulators over I2C take ~0.4 s to read: never inside a frame
    numapilot::boards::vrm_in_background();
    numapilot::log::info(&crate::tf!(
        "open (version {})",
        "aberto (versão {})",
        env!("CARGO_PKG_VERSION")
    ));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("numapilot — processor and graphics card per program")
            .with_app_id("numapilot")
            .with_inner_size(window_size())
            .with_min_inner_size([800.0, 400.0]),
        ..Default::default()
    };
    let r = eframe::run_native(
        "numapilot",
        options,
        Box::new(|cc| {
            if std::env::var_os("NUMAPILOT_GUI_SHOT").is_none() && !prof::on() {
                single::listen(cc.egui_ctx.clone());
            }
            Ok(Box::new(App::new(cc.egui_ctx.clone())))
        }),
    );
    single::cleanup();
    r
}

/// Screenshots without a screen grabber: `NUMAPILOT_GUI_SHOT=file.ppm` saves the window's own
/// picture after `NUMAPILOT_GUI_SHOT_WAIT` seconds (default 4) and closes. This window does not
/// take the place of the one already open (tools/capturas).
fn shot(ctx: &egui::Context) {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let Some(path) = std::env::var_os("NUMAPILOT_GUI_SHOT") else {
        return;
    };
    let wait: f32 = std::env::var("NUMAPILOT_GUI_SHOT_WAIT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4.0);
    let start = *START.get_or_init(Instant::now);
    ctx.request_repaint_after(Duration::from_millis(200));
    if start.elapsed().as_secs_f32() >= wait
        && !ASKED.swap(true, std::sync::atomic::Ordering::Relaxed)
    {
        let ctx2 = ctx.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
            egui::ScreenshotCallback::new(move |img: std::sync::Arc<egui::ColorImage>| {
                let mut out = format!("P6\n{} {}\n255\n", img.size[0], img.size[1]).into_bytes();
                for px in &img.pixels {
                    out.extend_from_slice(&[px.r(), px.g(), px.b()]);
                }
                let _ = std::fs::write(&path, out);
                ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
            }),
        ));
    }
}

pub(crate) fn in_path(bin: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
}

/// "gfx906-1 (Radeon Pro VII, socket 0, PCIe x16, monitor, 09:00.0)": where a card sits, for
/// picking the output card. `width` = show the PCIe width (only useful with more than one card).
pub(crate) fn gpu_place(g: &numapilot::topo::Gpu, width: bool) -> String {
    let mut parts = vec![g.short_name()];
    parts.push(
        g.numa_node
            .map(|n| format!("socket {n}"))
            .unwrap_or_else(|| "socket ?".into()),
    );
    if width && let Some(w) = pcie_width(&g.pci) {
        parts.push(format!("PCIe x{w}"));
    }
    if g.display_connected {
        parts.push(crate::i18n::tr("monitor").to_string());
    }
    parts.push(g.pci.trim_start_matches("0000:").to_string());
    format!("{} ({})", g.alias, parts.join(", "))
}

/// Width of the slowest PCIe stretch between the card and the processor, read once.
fn pcie_width(pci: &str) -> Option<u32> {
    static W: std::sync::Mutex<Option<std::collections::HashMap<String, Option<u32>>>> =
        std::sync::Mutex::new(None);
    let mut g = W.lock().ok()?;
    *g.get_or_insert_with(Default::default)
        .entry(pci.to_string())
        .or_insert_with(|| {
            numapilot::gpuctl::pcie_link(pci)
                .map(|l| l.width)
                .filter(|w| *w > 0)
        })
}
