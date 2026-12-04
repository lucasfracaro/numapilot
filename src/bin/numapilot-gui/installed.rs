//! "Installed apps" tab: everything installed on the PC from every source, under the name shown
//! in the menu, with a search over names, descriptions, packages and ids, a filter per source,
//! removal through the source that owns it, and the system upkeep panel (pacman lock, pending
//! reboot, packages nothing uses, Flatpak updates, orphan shortcuts, leftover Flatpak data).

use crate::{App, theme};
use egui::RichText;
use numapilot::installed::{self, Entry, Kind, Snapshot, fmt_size};
use numapilot::origin;
use numapilot::upkeep::{self, Lock, Report};
use std::sync::mpsc::Receiver;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Size,
}

pub(crate) struct InstalledTab {
    snap: Option<Snapshot>,
    loading: Option<Receiver<Snapshot>>,
    report: Option<Report>,
    report_loading: Option<Receiver<Report>>,
    started: bool,
    query: String,
    source: Option<&'static str>,
    /// Groups collapsed: apps, games, tools.
    closed: [bool; 3],
    sort: Sort,
    /// Removal window: the entry, which of its sources, and "also delete the settings".
    remove: Option<(Entry, usize, bool)>,
    /// Asked to delete the leftover Flatpak data (needs a second click).
    confirm_leftovers: bool,
    /// Asked to delete the orphan shortcuts.
    confirm_shortcuts: bool,
    /// Scan again this long after a removal was started in the terminal.
    rescan_at: Option<Instant>,
}

impl Default for InstalledTab {
    fn default() -> Self {
        InstalledTab {
            snap: None,
            loading: None,
            report: None,
            report_loading: None,
            started: false,
            query: String::new(),
            source: None,
            closed: [false, false, true],
            sort: Sort::Name,
            remove: None,
            confirm_leftovers: false,
            confirm_shortcuts: false,
            rescan_at: None,
        }
    }
}

impl InstalledTab {
    fn refresh(&mut self, ctx: &egui::Context) {
        if self.loading.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let c = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(installed::scan());
                c.request_repaint();
            });
            self.loading = Some(rx);
        }
        self.refresh_upkeep(ctx);
    }

    fn refresh_upkeep(&mut self, ctx: &egui::Context) {
        if self.report_loading.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let c = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(upkeep::report());
                c.request_repaint();
            });
            self.report_loading = Some(rx);
        }
    }
}

fn group_title(k: Kind) -> &'static str {
    match k {
        Kind::App => crate::i18n::tr("Apps"),
        Kind::Game => crate::i18n::tr("Games"),
        Kind::Tool => crate::i18n::tr("Tools and packages (no menu entry)"),
    }
}

fn ago(at: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(at);
    let s = now.saturating_sub(at);
    if s < 90 {
        crate::i18n::tr("just now").into()
    } else if s < 5400 {
        crate::tf!("{} min ago", "há {} min", s / 60)
    } else if s < 172800 {
        crate::tf!("{} h ago", "há {} h", s / 3600)
    } else {
        crate::tf!("{} days ago", "há {} dias", s / 86400)
    }
}

pub(crate) fn ui(app: &mut App, ui: &mut egui::Ui) {
    let p = theme::pal(ui);
    let ctx = ui.ctx().clone();
    let t = &mut app.installed;
    if !t.started {
        t.started = true;
        // the last scan at once, a new one in the background
        t.snap = installed::load_cached();
        t.refresh(&ctx);
    }
    if t.rescan_at.is_some_and(|at| Instant::now() >= at) {
        t.rescan_at = None;
        t.refresh(&ctx);
    }
    if let Some(rx) = &t.loading
        && let Ok(s) = rx.try_recv()
    {
        t.snap = Some(s);
        t.loading = None;
    }
    if let Some(rx) = &t.report_loading
        && let Ok(r) = rx.try_recv()
    {
        t.report = Some(r);
        t.report_loading = None;
    }
    let entries: Vec<Entry> = t
        .snap
        .as_ref()
        .map(|s| s.entries.clone())
        .unwrap_or_default();
    let n_apps = entries.iter().filter(|e| e.kind != Kind::Tool).count();

    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                RichText::new(if t.snap.is_none() {
                    crate::i18n::tr("Looking for what is installed…").to_string()
                } else {
                    crate::tf!(
                        "{n_apps} apps and games installed",
                        "{n_apps} apps e jogos instalados"
                    )
                })
                .size(20.0)
                .strong(),
            );
            let when = match (&t.snap, &t.loading) {
                (_, Some(_)) => crate::i18n::tr("updating the list…").to_string(),
                (Some(s), None) => crate::tf!("list from {}", "lista de {}", ago(s.at)),
                _ => String::new(),
            };
            ui.label(
                RichText::new(crate::tf!(
                    "Packages, AUR, Flatpak, Snap, AppImage, Steam, Heroic, Lutris, Hydra, Quiver, Bottles, containers, npm, pipx, uv, pip and cargo, by the name in the menu · {when}",
                    "Pacotes, AUR, Flatpak, Snap, AppImage, Steam, Heroic, Lutris, Hydra, Quiver, Bottles, containers, npm, pipx, uv, pip e cargo, pelo nome do menu · {when}"
                ))
                .weak(),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(t.loading.is_none(), egui::Button::new(crate::i18n::tr("Update")))
                .clicked()
            {
                t.refresh(&ctx);
            }
            ui.add(
                egui::TextEdit::singleline(&mut t.query)
                    .hint_text(crate::i18n::tr("🔍 Name, description, package or id"))
                    .desired_width(260.0),
            );
        });
    });
    ui.add_space(4.0);

    // filter per source, with counts
    let mut counts: Vec<(&'static str, usize)> = vec![];
    // counts of what the lists show (the tools group too, when it is open or searched)
    let tools_shown = !t.closed[2] || !t.query.trim().is_empty();
    for e in entries
        .iter()
        .filter(|e| e.kind != Kind::Tool || tools_shown)
        .filter(|e| installed::matches(e, &t.query))
    {
        for l in e.labels() {
            match counts.iter_mut().find(|c| c.0 == l) {
                Some(c) => c.1 += 1,
                None => counts.push((l, 1)),
            }
        }
    }
    counts.sort_by_key(|c| std::cmp::Reverse(c.1));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if ui
            .selectable_label(t.source.is_none(), crate::i18n::tr("All"))
            .clicked()
        {
            t.source = None;
        }
        for (l, n) in &counts {
            if ui
                .selectable_label(t.source == Some(*l), format!("{l} ({n})"))
                .clicked()
            {
                t.source = if t.source == Some(*l) { None } else { Some(*l) };
            }
        }
        ui.add_space(12.0);
        ui.label(RichText::new(crate::i18n::tr("Sort:")).small().weak());
        ui.selectable_value(&mut t.sort, Sort::Name, crate::i18n::tr("name"));
        ui.selectable_value(&mut t.sort, Sort::Size, crate::i18n::tr("size"));
    });
    ui.add_space(6.0);

    let mut remove: Option<(Entry, usize)> = None;
    let mut actions: Vec<UpkeepAction> = vec![];
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            upkeep_panel(ui, &p, t, &mut actions);
            ui.add_space(8.0);
            for (gi, kind) in [Kind::App, Kind::Game, Kind::Tool].into_iter().enumerate() {
                let mut list: Vec<&Entry> = entries
                    .iter()
                    .filter(|e| e.kind == kind)
                    .filter(|e| installed::matches(e, &t.query))
                    .filter(|e| t.source.is_none_or(|s| e.labels().contains(&s)))
                    .collect();
                if list.is_empty() {
                    continue;
                }
                if t.sort == Sort::Size {
                    list.sort_by_key(|e| std::cmp::Reverse(e.size()));
                }
                let total: u64 = list.iter().filter_map(|e| e.size()).sum();
                // a search opens every group: what was found must be in view
                let closed = t.closed[gi] && t.query.trim().is_empty();
                let head = egui::Button::new(
                    RichText::new(format!(
                        "{} {}  ({}{})",
                        if closed { "⏵" } else { "⏷" },
                        group_title(kind),
                        list.len(),
                        if total > 0 {
                            format!(" · {}", fmt_size(total))
                        } else {
                            String::new()
                        }
                    ))
                    .strong(),
                )
                .fill(p.accent.gamma_multiply(0.18))
                .min_size(egui::vec2(ui.available_width(), 30.0));
                if ui.add(head).clicked() {
                    t.closed[gi] = !t.closed[gi];
                }
                if closed {
                    ui.add_space(4.0);
                    continue;
                }
                egui::Grid::new(format!("installed-{gi}"))
                    .striped(true)
                    .num_columns(4)
                    .spacing([16.0, 6.0])
                    .min_col_width(60.0)
                    .show(ui, |ui| {
                        for e in list.iter().take(1500) {
                            row(ui, &p, e, &mut remove);
                            ui.end_row();
                        }
                    });
                ui.add_space(8.0);
            }
            if entries.is_empty() && t.loading.is_some() {
                ui.spinner();
            }
        });

    if let Some((e, i)) = remove {
        t.remove = Some((e, i, false));
    }
    for a in actions {
        run_action(app, a);
    }
    remove_window(app, &ctx);
}

fn row(ui: &mut egui::Ui, p: &theme::Pal, e: &Entry, remove: &mut Option<(Entry, usize)>) {
    ui.vertical(|ui| {
        ui.set_max_width(520.0);
        let name = if e.name.chars().count() > 48 {
            format!("{}…", e.name.chars().take(48).collect::<String>())
        } else {
            e.name.clone()
        };
        ui.label(RichText::new(name).strong())
            .on_hover_text(&e.name);
        let sub = e.generic.as_deref().or(e.summary.as_deref()).unwrap_or("");
        if !sub.is_empty() {
            let short = if sub.chars().count() > 90 {
                format!("{}…", sub.chars().take(90).collect::<String>())
            } else {
                sub.to_string()
            };
            let r = ui.label(RichText::new(short).small().weak());
            if let Some(s) = &e.summary {
                r.on_hover_text(s);
            }
        }
    });
    let srcs: Vec<String> = e
        .sources
        .iter()
        .map(|o| installed::label(&o.source).to_string())
        .collect();
    ui.label(RichText::new(srcs.join(" · ")).small().color(p.weak))
        .on_hover_text(
            e.sources
                .iter()
                .map(|o| o.source.text())
                .collect::<Vec<_>>()
                .join("\n"),
        );
    ui.label(
        RichText::new(format!(
            "{}{}",
            e.size().map(fmt_size).unwrap_or_default(),
            e.version().map(|v| format!("  {v}")).unwrap_or_default()
        ))
        .small()
        .color(p.weak),
    );
    ui.horizontal(|ui| {
        if let [_] = e.sources.as_slice() {
            if theme::small(ui, crate::i18n::tr("Remove…"))
                .on_hover_text(crate::i18n::tr(
                    "Uninstalls it the right way for its source (package, Flatpak, Snap, AppImage, Steam...)",
                ))
                .clicked()
            {
                *remove = Some((e.clone(), 0));
            }
        } else {
            ui.spacing_mut().button_padding = egui::vec2(9.0, 3.0);
            ui.spacing_mut().interact_size.y = 22.0;
            ui.menu_button(RichText::new(crate::i18n::tr("Remove…")).small(), |ui| {
                ui.label(
                    RichText::new(crate::i18n::tr("Installed from more than one source:"))
                        .small()
                        .weak(),
                );
                for (i, o) in e.sources.iter().enumerate() {
                    if ui.button(o.source.text()).clicked() {
                        *remove = Some((e.clone(), i));
                        ui.close();
                    }
                }
            });
        }
        if let Some(d) = &e.desktop
            && theme::small(ui, crate::i18n::tr("Open"))
                .on_hover_text(d.display().to_string())
                .clicked()
        {
            open_desktop(d);
        }
    });
}

/// Starts a menu entry the way the desktop does.
fn open_desktop(d: &std::path::Path) {
    let id = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let tries: [(&str, Vec<String>); 3] = [
        ("kioclient", vec!["exec".into(), d.to_string_lossy().into()]),
        ("gtk-launch", vec![id]),
        ("gio", vec!["launch".into(), d.to_string_lossy().into()]),
    ];
    for (bin, args) in tries {
        if numapilot::containers::which(bin) {
            let mut c = vec![bin.to_string()];
            c.extend(args);
            let _ = crate::jobs::spawn_detached(&c);
            return;
        }
    }
}

enum UpkeepAction {
    Terminal(String, String),
    CleanShortcuts,
    RemoveLeftovers,
    Recheck,
}

fn status(ui: &mut egui::Ui, p: &theme::Pal, ok: bool, text: String) {
    ui.label(RichText::new(if ok { "✔" } else { "⚠" }).color(if ok { p.ok } else { p.warn }));
    ui.label(text);
}

fn upkeep_panel(
    ui: &mut egui::Ui,
    p: &theme::Pal,
    t: &mut InstalledTab,
    actions: &mut Vec<UpkeepAction>,
) {
    let issues = t.report.as_ref().map(|r| {
        usize::from(r.lock == Some(Lock::Stale))
            + usize::from(r.reboot.is_some())
            + usize::from(!r.orphans.is_empty())
            + usize::from(!r.shortcuts.is_empty())
            + usize::from(!r.leftovers.is_empty())
            + usize::from(!r.runtimes.is_empty())
    });
    let title = match issues {
        None => crate::i18n::tr("Upkeep: checking…").to_string(),
        Some(0) => crate::i18n::tr("Upkeep: all clean").to_string(),
        Some(n) => crate::tf!(
            "⚠ Upkeep: things to look at ({n})",
            "⚠ Manutenção: coisas para ver ({n})"
        ),
    };
    egui::CollapsingHeader::new(RichText::new(title).strong())
        // closed: the title already says how many there are, and the apps come first
        .id_salt("upkeep")
        .default_open(false)
        .show(ui, |ui| {
            let Some(r) = t.report.clone() else {
                ui.spinner();
                return;
            };
            egui::Grid::new("upkeep-grid")
                .num_columns(3)
                .spacing([10.0, 8.0])
                .show(ui, |ui| {
                    // pacman lock
                    match r.lock.clone().unwrap_or(Lock::Free) {
                        Lock::Free => {
                            status(ui, p, true, crate::i18n::tr("pacman is free").into());
                            ui.label("");
                        }
                        Lock::Busy(who) => {
                            status(
                                ui,
                                p,
                                true,
                                crate::tf!(
                                    "pacman in use by {who} right now",
                                    "pacman em uso agora pelo {who}"
                                ),
                            );
                            ui.label("");
                        }
                        Lock::Stale => {
                            status(
                                ui,
                                p,
                                false,
                                crate::i18n::tr(
                                    "pacman lock left behind (no package manager running): installs and updates fail",
                                )
                                .into(),
                            );
                            if theme::small(ui, crate::i18n::tr("Remove the lock")).clicked() {
                                actions.push(UpkeepAction::Terminal(
                                    crate::i18n::tr("Remove the pacman lock").into(),
                                    upkeep::unlock_script(),
                                ));
                            }
                        }
                    }
                    ui.end_row();
                    // reboot
                    match &r.reboot {
                        Some(why) => status(
                            ui,
                            p,
                            false,
                            crate::tf!(
                                "Reboot pending: {why}",
                                "Reinício pendente: {why}"
                            ),
                        ),
                        None => status(ui, p, true, crate::i18n::tr("no reboot pending").into()),
                    }
                    ui.label("");
                    ui.end_row();
                    // packages nothing uses
                    if r.orphans.is_empty() {
                        status(
                            ui,
                            p,
                            true,
                            crate::i18n::tr("no package left without a use").into(),
                        );
                        ui.label("");
                    } else {
                        let total: u64 = r.orphans.iter().map(|o| o.1).sum();
                        status(
                            ui,
                            p,
                            false,
                            crate::tf!(
                                "Packages nothing uses anymore: {} ({})",
                                "Pacotes que nada usa mais: {} ({})",
                                r.orphans.len(),
                                fmt_size(total)
                            ),
                        );
                        let names: Vec<String> = r.orphans.iter().map(|o| o.0.clone()).collect();
                        if theme::small(ui, crate::i18n::tr("Remove…"))
                            .on_hover_text(crate::tf!(
                                "sudo pacman -Rns (pacman lists them and asks first):\n{}",
                                "sudo pacman -Rns (o pacman lista e pergunta antes):\n{}",
                                names.join(" ")
                            ))
                            .clicked()
                        {
                            actions.push(UpkeepAction::Terminal(
                                crate::i18n::tr("Remove packages nothing uses").into(),
                                upkeep::remove_orphans_script(&names),
                            ));
                        }
                    }
                    ui.end_row();
                    // orphan shortcuts
                    if r.shortcuts.is_empty() {
                        status(
                            ui,
                            p,
                            true,
                            crate::i18n::tr("no menu shortcut of a removed program").into(),
                        );
                        ui.label("");
                    } else {
                        status(
                            ui,
                            p,
                            false,
                            crate::tf!(
                                "Menu shortcuts of removed programs: {}",
                                "Atalhos do menu de programas removidos: {}",
                                r.shortcuts.len()
                            ),
                        );
                        let list = r
                            .shortcuts
                            .iter()
                            .map(|o| format!("{}: {}", o.name, o.reason))
                            .collect::<Vec<_>>()
                            .join("\n");
                        ui.horizontal(|ui| {
                            if t.confirm_shortcuts {
                                if ui
                                    .button(
                                        RichText::new(crate::i18n::tr("Delete the shortcuts"))
                                            .color(p.err),
                                    )
                                    .on_hover_text(&list)
                                    .clicked()
                                {
                                    t.confirm_shortcuts = false;
                                    actions.push(UpkeepAction::CleanShortcuts);
                                }
                                if theme::small(ui, crate::i18n::tr("Cancel")).clicked() {
                                    t.confirm_shortcuts = false;
                                }
                            } else if theme::small(ui, crate::i18n::tr("Delete…"))
                                .on_hover_text(&list)
                                .clicked()
                            {
                                t.confirm_shortcuts = true;
                            }
                        });
                    }
                    ui.end_row();
                    // leftover Flatpak data
                    if r.leftovers.is_empty() {
                        status(
                            ui,
                            p,
                            true,
                            crate::i18n::tr("no data left over from uninstalled Flatpak apps")
                                .into(),
                        );
                        ui.label("");
                    } else {
                        let total: u64 = r.leftovers.iter().map(|l| l.size).sum();
                        status(
                            ui,
                            p,
                            false,
                            crate::tf!(
                                "Data of uninstalled Flatpak apps (~/.var/app): {} (apps: {})",
                                "Dados de apps Flatpak desinstalados (~/.var/app): {} (apps: {})",
                                fmt_size(total),
                                r.leftovers.len()
                            ),
                        );
                        let list = r
                            .leftovers
                            .iter()
                            .map(|l| format!("{}  {}", fmt_size(l.size), l.id))
                            .collect::<Vec<_>>()
                            .join("\n");
                        ui.horizontal(|ui| {
                            if t.confirm_leftovers {
                                if ui
                                    .button(
                                        RichText::new(crate::tf!(
                                            "Delete {} for good",
                                            "Apagar {} de vez",
                                            fmt_size(total)
                                        ))
                                        .color(p.err),
                                    )
                                    .on_hover_text(list)
                                    .clicked()
                                {
                                    t.confirm_leftovers = false;
                                    actions.push(UpkeepAction::RemoveLeftovers);
                                }
                                if theme::small(ui, crate::i18n::tr("Cancel")).clicked() {
                                    t.confirm_leftovers = false;
                                }
                            } else if theme::small(ui, crate::i18n::tr("Delete…"))
                                .on_hover_text(list)
                                .clicked()
                            {
                                t.confirm_leftovers = true;
                            }
                        });
                    }
                    ui.end_row();
                    // Flatpak runtimes nothing uses
                    if !r.runtimes.is_empty() {
                        let total: u64 = r.runtimes.iter().map(|x| x.size).sum();
                        status(
                            ui,
                            p,
                            false,
                            crate::tf!(
                                "Flatpak runtimes no installed app uses: {} ({})",
                                "Runtimes do Flatpak que nenhum app instalado usa: {} ({})",
                                r.runtimes.len(),
                                fmt_size(total)
                            ),
                        );
                        let list = r
                            .runtimes
                            .iter()
                            .map(|x| format!("{} {}  {}", x.id, x.branch, fmt_size(x.size)))
                            .collect::<Vec<_>>()
                            .join("\n");
                        if theme::small(ui, crate::i18n::tr("Remove…"))
                            .on_hover_text(crate::tf!(
                                "flatpak uninstall --unused (Flatpak lists them and asks first):\n{}",
                                "flatpak uninstall --unused (o Flatpak lista e pergunta antes):\n{}",
                                list
                            ))
                            .clicked()
                        {
                            actions.push(UpkeepAction::Terminal(
                                crate::i18n::tr("Remove unused Flatpak runtimes").into(),
                                upkeep::unused_runtimes_script(),
                            ));
                        }
                        ui.end_row();
                    }
                    // Flatpak updates
                    if r.has_flatpak {
                        status(
                            ui,
                            p,
                            true,
                            crate::i18n::tr(
                                "Flatpak: updates each installation (user and system) on its own, so one broken remote does not stop the rest",
                            )
                            .into(),
                        );
                        if theme::small(ui, crate::i18n::tr("Update Flatpak")).clicked() {
                            actions.push(UpkeepAction::Terminal(
                                crate::i18n::tr("Update Flatpak").into(),
                                upkeep::flatpak_update_script(),
                            ));
                        }
                        ui.end_row();
                    }
                });
            if theme::small(ui, crate::i18n::tr("Check again")).clicked() {
                actions.push(UpkeepAction::Recheck);
            }
        });
}

fn run_action(app: &mut App, a: UpkeepAction) {
    match a {
        UpkeepAction::Terminal(what, script) => {
            numapilot::log::info(&format!("upkeep: {what}\n{script}"));
            match crate::jobs::in_terminal(&["sh".into(), "-c".into(), script]) {
                Ok(()) => app.toast(
                    crate::tf!(
                        "{what}: running in the terminal",
                        "{what}: rodando no terminal"
                    ),
                    true,
                ),
                Err(e) => app.toast(e, false),
            }
            app.installed.rescan_at = Some(Instant::now() + std::time::Duration::from_secs(20));
        }
        UpkeepAction::CleanShortcuts => {
            let list = app
                .installed
                .report
                .as_ref()
                .map(|r| r.shortcuts.clone())
                .unwrap_or_default();
            match installed::clean_orphans(&list) {
                Ok(n) => app.toast(
                    crate::tf!("{n} shortcuts deleted", "{n} atalhos apagados"),
                    true,
                ),
                Err(e) => app.toast(e, false),
            }
            app.installed.rescan_at = Some(Instant::now());
        }
        UpkeepAction::RemoveLeftovers => {
            let ids: Vec<String> = app
                .installed
                .report
                .as_ref()
                .map(|r| r.leftovers.iter().map(|l| l.id.clone()).collect())
                .unwrap_or_default();
            match installed::remove_leftovers(&ids) {
                Ok(n) => app.toast(
                    crate::tf!("{n} folders deleted", "{n} pastas apagadas"),
                    true,
                ),
                Err(e) => app.toast(e, false),
            }
            app.installed.rescan_at = Some(Instant::now());
        }
        UpkeepAction::Recheck => app.installed.rescan_at = Some(Instant::now()),
    }
}

fn remove_window(app: &mut App, ctx: &egui::Context) {
    let Some((e, i, mut configs)) = app.installed.remove.clone() else {
        return;
    };
    let Some(src) = e.sources.get(i).cloned() else {
        app.installed.remove = None;
        return;
    };
    let p = theme::pal_ctx(ctx);
    let tr = installed::trace_of(&e, &src);
    let plan = origin::uninstall_plan(&tr, None, configs);
    let mut open = true;
    let mut go = false;
    let mut cancel = false;
    egui::Window::new(crate::tf!("Remove {}", "Remover {}", e.name))
        .open(&mut open)
        .collapsible(false)
        .vscroll(true)
        .default_width(600.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show(ctx, |ui| {
            ui.label(crate::tf!("Source: {}", "Origem: {}", src.source.text()));
            if e.sources.len() > 1 {
                ui.label(
                    RichText::new(crate::i18n::tr(
                        "Only this source is removed: the other copies stay installed.",
                    ))
                    .small()
                    .weak(),
                );
            }
            ui.add_space(4.0);
            if let Some(why) = &plan.blocked {
                ui.label(
                    RichText::new(crate::tf!(
                        "Cannot be uninstalled from here: {why}",
                        "Não dá para desinstalar por aqui: {why}"
                    ))
                    .color(p.err),
                );
                return;
            }
            ui.label(
                RichText::new(crate::i18n::tr(
                    "It will run, in a terminal (whatever needs the password asks there):",
                ))
                .strong(),
            );
            for s in &plan.steps {
                ui.label(format!("• {s}"));
            }
            if let origin::Source::Pacman { pkg, .. } = &src.source {
                let key = egui::Id::unique(("inst-rm-preview", pkg.clone()));
                let prev: Vec<String> = ui.data_mut(|d| {
                    d.get_temp_mut_or_insert_with(key, || origin::pacman_removal_preview(pkg))
                        .clone()
                });
                if prev.len() > 1 {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(crate::tf!(
                            "{} packages go away (the program and what only it used):",
                            "{} pacotes saem (o programa e o que só ele usava):",
                            prev.len()
                        ))
                        .strong(),
                    );
                    egui::ScrollArea::vertical()
                        .max_height(110.0)
                        .id_salt("inst-rm-prev")
                        .show(ui, |ui| {
                            for l in &prev {
                                ui.label(RichText::new(l).monospace().small());
                            }
                        });
                }
            }
            if !tr.configs.is_empty() || tr.app_dir.is_some() {
                ui.add_space(4.0);
                ui.checkbox(
                    &mut configs,
                    crate::i18n::tr("Also delete the settings and the program's folder"),
                );
                for c in tr.app_dir.iter().chain(tr.configs.iter()) {
                    let txt = RichText::new(format!("    {}", c.display()))
                        .monospace()
                        .small();
                    ui.label(if configs {
                        txt.color(p.err)
                    } else {
                        txt.weak()
                    });
                }
            }
            ui.collapsing(crate::i18n::tr("Exact commands"), |ui| {
                ui.label(RichText::new(&plan.script).monospace().small());
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .button(RichText::new(crate::i18n::tr("Uninstall")).color(p.err))
                    .clicked()
                {
                    go = true;
                }
                if ui.button(crate::i18n::tr("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
    if go {
        let plan = origin::uninstall_plan(&tr, None, configs);
        numapilot::log::info(&format!(
            "remove {} ({}): {}\ncommands:\n{}",
            e.name,
            src.source.text(),
            plan.steps.join(" | "),
            plan.script
        ));
        match crate::jobs::in_terminal(&["sh".into(), "-c".into(), plan.script]) {
            Ok(()) => app.toast(
                crate::tf!(
                    "Removing {} in the terminal",
                    "Removendo {} no terminal",
                    e.name
                ),
                true,
            ),
            Err(err) => app.toast(err, false),
        }
        app.installed.rescan_at = Some(Instant::now() + std::time::Duration::from_secs(20));
        open = false;
    }
    if !open || cancel {
        app.installed.remove = None;
    } else if let Some(r) = app.installed.remove.as_mut() {
        r.2 = configs;
    }
}
