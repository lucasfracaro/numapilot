//! "Local servers" of the AI server tab: one on/off button per AI server that is a command of
//! this PC (Strata, ComfyUI...). Off when the PC starts; nothing turns them on but the button.

use crate::App;
use crate::jobs::open_url;
use crate::llm::{loading_button, port_open, stop_button};
use eframe::egui::{self, RichText};
use numapilot::localsrv::{self, LocalServer};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

/// What the section remembers between frames.
#[derive(Default)]
pub struct State {
    list: Option<Vec<LocalServer>>,
    /// The saved file could not be read: nothing is written over it.
    error: Option<String>,
    checked: Option<Instant>,
    on: Vec<bool>,
    ready: Vec<bool>,
    /// On/off in progress: unit name and its result (in a thread, with no job window over the button).
    busy: Option<(String, Receiver<Result<(), String>>)>,
    /// Entry being edited (index, None = a new one) and its form.
    edit: Option<(Option<usize>, LocalServer)>,
}

/// Runs a short command in a thread; the error is what it printed.
fn spawn(argv: Vec<String>) -> Receiver<Result<(), String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let r = match std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(o) if o.status.success() => Ok(()),
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
            Err(e) => Err(format!("{}: {e}", argv[0])),
        };
        let _ = tx.send(r);
    });
    rx
}

pub fn ui(app: &mut App, ui: &mut egui::Ui) {
    let mut st = std::mem::take(&mut app.local_srv);
    if let Some((unit, rx)) = st.busy.take() {
        match rx.try_recv() {
            Ok(r) => {
                if let Err(e) = r {
                    app.toast(e, false);
                }
                st.checked = None;
            }
            Err(TryRecvError::Empty) => {
                st.busy = Some((unit, rx));
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            }
            Err(TryRecvError::Disconnected) => st.checked = None,
        }
    }
    if st.list.is_none() {
        match localsrv::load() {
            Ok(l) => st.list = Some(l),
            Err(e) => {
                st.error = Some(e);
                st.list = Some(Vec::new());
            }
        }
    }
    let mut list = st.list.take().unwrap_or_default();
    if st
        .checked
        .is_none_or(|t| t.elapsed() > Duration::from_secs(2))
    {
        st.on = localsrv::running(&list);
        st.ready = list
            .iter()
            .zip(&st.on)
            .map(|(s, &on)| on && port_open(s.port))
            .collect();
        st.checked = Some(Instant::now());
    }
    if !list.is_empty() {
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }

    ui.label(RichText::new(crate::i18n::tr("Local servers")).strong());
    ui.label(
        RichText::new(crate::i18n::tr(
            "AI programs installed on this PC. They stay off until you click, and the PC always \
             starts with them off.",
        ))
        .weak(),
    );
    if let Some(e) = &st.error {
        ui.label(RichText::new(e).color(crate::theme::err()));
    }
    let mut remove = None;
    let mut recheck = false;
    let mut go = None;
    egui::Grid::new("local-servers")
        .num_columns(3)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            for (i, s) in list.iter().enumerate() {
                let on = st.on.get(i).copied().unwrap_or(false);
                let ready = st.ready.get(i).copied().unwrap_or(false);
                let busy = st.busy.as_ref().is_some_and(|(u, _)| *u == s.unit());
                if busy {
                    ui.add_enabled(false, egui::Button::new(format!("… {}", s.name)));
                } else if on && ready {
                    if stop_button(ui, &s.name)
                        .on_hover_text(crate::i18n::tr(
                            "Turn it off (frees the card and the memory)",
                        ))
                        .clicked()
                    {
                        go = Some((s.unit(), s.down_argv()));
                    }
                } else if on {
                    loading_button(ui, &s.name);
                } else if ui
                    .button(format!("▶ {}", s.name))
                    .on_hover_text(if s.exclusive {
                        crate::i18n::tr(
                            "Turn it on (turns off the other local servers that fill the card)",
                        )
                    } else {
                        crate::i18n::tr("Turn it on")
                    })
                    .clicked()
                {
                    go = Some((s.unit(), s.up_argv(&list)));
                }
                ui.horizontal(|ui| {
                    let (t, c) = if ready {
                        (crate::t2!("on", "ligado"), crate::theme::ok())
                    } else if on {
                        (crate::t2!("loading", "carregando"), crate::theme::warn())
                    } else {
                        (crate::t2!("off", "desligado"), egui::Color32::GRAY)
                    };
                    ui.label(RichText::new(t).color(c));
                    if ready && crate::theme::small(ui, crate::i18n::tr("open")).clicked() {
                        let _ = open_url(&s.url());
                    }
                    // a server that hangs while loading can still be turned off
                    if on
                        && !ready
                        && !busy
                        && crate::theme::small(ui, crate::t2!("cancel", "cancelar")).clicked()
                    {
                        go = Some((s.unit(), s.down_argv()));
                    }
                    if crate::theme::small(ui, crate::i18n::tr("log")).clicked() {
                        app.start_job(crate::tf!("Log of {}", "Log do {}", s.name), s.log_argv());
                    }
                    if !on && !busy {
                        if crate::theme::small(ui, crate::i18n::tr("edit")).clicked() {
                            st.edit = Some((Some(i), s.clone()));
                        }
                        if crate::theme::small(ui, crate::i18n::tr("delete")).clicked() {
                            remove = Some(i);
                        }
                    }
                });
                let sep = if s.about.is_empty() { "" } else { "  ·  " };
                ui.label(RichText::new(format!("{}{sep}:{}", s.about, s.port)).weak());
                ui.end_row();
            }
        });
    if let Some((unit, argv)) = go
        && st.busy.is_none()
    {
        st.busy = Some((unit, spawn(argv)));
        ui.ctx().request_repaint();
    }
    let mut changed = false;
    if let Some(i) = remove {
        list.remove(i);
        st.edit = None;
        changed = true;
    }
    if st.edit.is_none() {
        if st.error.is_none()
            && crate::theme::small(ui, crate::i18n::tr("Add a local server...")).clicked()
        {
            st.edit = Some((
                None,
                LocalServer {
                    name: String::new(),
                    command: String::new(),
                    port: 8080,
                    about: String::new(),
                    exclusive: true,
                },
            ));
        }
    } else if let Some((at, mut s)) = st.edit.take() {
        let mut keep = true;
        form(ui, &mut s);
        ui.horizontal(|ui| {
            let ok = s.check();
            let save = ui.add_enabled(ok.is_ok(), egui::Button::new(crate::i18n::tr("Save")));
            if save
                .on_disabled_hover_text(ok.err().unwrap_or_default())
                .clicked()
            {
                if let Some(i) = at.filter(|&i| i < list.len()) {
                    list.remove(i);
                    list.insert(i.min(list.len()), s.clone());
                    // a new name equal to another entry's would share its unit
                    let unit = s.unit();
                    let mut n = 0;
                    list.retain(|x| {
                        n += 1;
                        n - 1 == i || x.unit() != unit
                    });
                } else {
                    localsrv::upsert(&mut list, s.clone());
                }
                changed = true;
                keep = false;
            }
            if ui.button(crate::i18n::tr("Cancel")).clicked() {
                keep = false;
            }
        });
        if keep {
            st.edit = Some((at, s));
        }
    }
    if changed {
        if let Err(e) = localsrv::save(&list) {
            app.toast(
                crate::tf!("Could not save: {e}", "Não consegui salvar: {e}"),
                false,
            );
        }
        recheck = true;
    }
    if recheck {
        st.checked = None;
    }
    st.list = Some(list);
    app.local_srv = st;
    ui.separator();
}

fn form(ui: &mut egui::Ui, s: &mut LocalServer) {
    egui::Grid::new("local-server-form")
        .num_columns(2)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            ui.label(crate::i18n::tr("Name"));
            ui.add(egui::TextEdit::singleline(&mut s.name).desired_width(240.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Description"));
            ui.add(egui::TextEdit::singleline(&mut s.about).desired_width(420.0));
            ui.end_row();
            ui.label(crate::i18n::tr("Command"));
            ui.add(egui::TextEdit::singleline(&mut s.command).desired_width(420.0))
                .on_hover_text(crate::i18n::tr(
                    "Shell command that keeps running while the server is on.",
                ));
            ui.end_row();
            ui.label(crate::i18n::tr("Port"));
            ui.add(egui::DragValue::new(&mut s.port).range(1024..=65535));
            ui.end_row();
            ui.label("");
            ui.checkbox(
                &mut s.exclusive,
                crate::i18n::tr("fills the card: turn off the others like it first"),
            );
            ui.end_row();
        });
}
