//! "Shortcuts" tab: every menu shortcut numapilot made, in one place (saved choices, the
//! "numapilot AI" submenu, programs of containers, Spyder on the PC). They keep showing in
//! their own tabs too.

use crate::App;
use crate::jobs::{sibling, spawn_detached};
use eframe::egui::{self, RichText};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Choices,
    Ai,
    Boxes,
    Programs,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Group::Choices => crate::i18n::tr("Saved choices"),
            Group::Ai => crate::i18n::tr("AI and lab tools"),
            Group::Boxes => crate::i18n::tr("My containers"),
            Group::Programs => crate::i18n::tr("Programs of containers"),
        }
    }
}

#[derive(Clone)]
struct Entry {
    group: Group,
    name: String,
    comment: String,
    exec: String,
    path: PathBuf,
    /// Saved-choice key (removed through `desktop::remove_shortcut`).
    key: Option<String>,
}

fn value(text: &str, key: &str) -> String {
    let mut in_entry = false;
    for l in text.lines() {
        let l = l.trim();
        if l.starts_with('[') {
            in_entry = l == "[Desktop Entry]";
        } else if in_entry && let Some(v) = l.strip_prefix(key).and_then(|r| r.strip_prefix('=')) {
            return v.to_string();
        }
    }
    String::new()
}

fn entry(group: Group, path: PathBuf, key: Option<String>) -> Option<Entry> {
    let t = std::fs::read_to_string(&path).ok()?;
    let pt = crate::i18n::portuguese();
    let pick = |k: &str| {
        let local = if pt {
            value(&t, &format!("{k}[pt_BR]"))
        } else {
            String::new()
        };
        if local.is_empty() {
            value(&t, k)
        } else {
            local
        }
    };
    Some(Entry {
        group,
        name: pick("Name"),
        comment: pick("Comment"),
        exec: value(&t, "Exec"),
        path,
        key,
    })
}

fn scan() -> Vec<Entry> {
    let mut v = Vec::new();
    for (k, p) in numapilot::desktop::own_shortcuts() {
        v.extend(entry(Group::Choices, p, Some(k)));
    }
    for p in numapilot::launchers::existing() {
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let g = if stem.contains("-ct-") {
            Group::Programs
        } else if stem.contains("-box-") {
            Group::Boxes
        } else {
            Group::Ai
        };
        v.extend(entry(g, p, None));
    }
    let spyder = numapilot::desktop::user_dir().join("numapilot-spyder-ds.desktop");
    if spyder.is_file() {
        v.extend(entry(Group::Ai, spyder, None));
    }
    v.sort_by(|a, b| (a.group, a.name.to_lowercase()).cmp(&(b.group, b.name.to_lowercase())));
    v
}

static CACHE: Mutex<Option<(Instant, Vec<Entry>)>> = Mutex::new(None);

fn entries() -> Vec<Entry> {
    let Ok(mut g) = CACHE.lock() else {
        return scan();
    };
    if g.as_ref()
        .is_none_or(|(at, _)| at.elapsed() > Duration::from_secs(3))
    {
        *g = Some((Instant::now(), scan()));
    }
    g.as_ref().map(|(_, v)| v.clone()).unwrap_or_default()
}

fn rescan() {
    if let Ok(mut g) = CACHE.lock() {
        *g = None;
    }
}

/// Runs the shortcut's command (as the menu would).
fn launch(exec: &str) -> std::io::Result<()> {
    let cmd = numapilot::ctapps::strip_codes(exec);
    spawn_detached(&["sh".into(), "-c".into(), cmd])
}

/// Removes one shortcut; the AI ones come back on "update", so they are only hidden by
/// turning their tool off, and container programs lose their "menu" mark.
fn remove(e: &Entry) -> Result<(), String> {
    if let Some(k) = &e.key {
        return numapilot::desktop::remove_shortcut(k)
            .map(|_| ())
            .map_err(|x| x.to_string());
    }
    let stem = e
        .path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim_start_matches("numapilot-ai-")
        .to_string();
    if let Some(p) = numapilot::ctapps::find(&stem) {
        return numapilot::ctapps::set(numapilot::ctapps::Pinned { menu: false, ..p });
    }
    std::fs::remove_file(&e.path).map_err(|x| x.to_string())
}

pub fn ui(app: &mut App, ui: &mut egui::Ui) {
    let id = egui::Id::unique("shortcuts-filter");
    let mut filter: String = ui.data_mut(|d| d.get_temp(id).unwrap_or_default());
    ui.label(
        RichText::new(crate::i18n::tr(
            "Every shortcut numapilot put in the application menu, in one place. They are still made in their own tabs: Saved choices (\"Menu shortcut\"), Lab and AI server (\"Create shortcuts in the menu\", container programs).",
        ))
        .weak(),
    );
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut filter)
                .hint_text(crate::i18n::tr("search"))
                .desired_width(240.0),
        );
        if crate::theme::small(ui, crate::i18n::tr("update the AI menu"))
            .on_hover_text(crate::i18n::tr(
                "Creates the shortcuts of new AI tools and container programs, removes the ones that are gone and applies the nicknames",
            ))
            .clicked()
        {
            app.start_job(
                crate::i18n::tr("Updating the menu shortcuts"),
                vec![sibling("numapilot"), "shortcuts".into(), "create".into()],
            );
            rescan();
        }
    });
    ui.data_mut(|d| d.insert_temp(id, filter.clone()));
    ui.add_space(4.0);
    let f = filter.to_lowercase();
    let all: Vec<Entry> = entries()
        .into_iter()
        .filter(|e| {
            f.is_empty()
                || e.name.to_lowercase().contains(&f)
                || e.comment.to_lowercase().contains(&f)
        })
        .collect();
    if all.is_empty() {
        ui.label(crate::i18n::tr(
            "No shortcut yet. Create them in Saved choices (\"Menu shortcut\") or in the Lab tab (\"Create shortcuts in the menu\").",
        ));
        return;
    }
    let mut removed = false;
    egui::ScrollArea::vertical().show(ui, |ui| {
        for g in [Group::Choices, Group::Ai, Group::Boxes, Group::Programs] {
            let items: Vec<&Entry> = all.iter().filter(|e| e.group == g).collect();
            if items.is_empty() {
                continue;
            }
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                crate::theme::title(ui, g.title());
                // Fixed width for the name column: a Grid cell with wrapping labels would
                // otherwise shrink to a few letters.
                let w = (ui.available_width() - 200.0).max(220.0);
                egui::Grid::new(("shortcuts-grid", g as u8))
                    .num_columns(3)
                    .striped(true)
                    .show(ui, |ui| {
                        for e in items {
                            ui.vertical(|ui| {
                                ui.set_width(w);
                                ui.label(RichText::new(&e.name).strong());
                                if !e.comment.is_empty() {
                                    ui.label(RichText::new(&e.comment).weak().small());
                                }
                            });
                            if ui.button(crate::i18n::tr("Open")).clicked()
                                && let Err(x) = launch(&e.exec)
                            {
                                app.toast(x.to_string(), false);
                            }
                            let hint = if g == Group::Ai || g == Group::Boxes {
                                crate::i18n::tr("Removes it from the menu; \"update the AI menu\" brings it back while the tool exists")
                            } else {
                                crate::i18n::tr("Removes it from the menu")
                            };
                            if crate::theme::small(ui, crate::i18n::tr("remove"))
                                .on_hover_text(hint)
                                .clicked()
                            {
                                match remove(e) {
                                    Ok(()) => removed = true,
                                    Err(x) => app.toast(x, false),
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
            ui.add_space(6.0);
        }
    });
    if removed {
        numapilot::desktop::refresh_menu();
        rescan();
    }
}
