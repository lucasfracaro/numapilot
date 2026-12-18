//! "AI agent" of the AI server tab: Hermes Agent on one of this PC's LLMs, with the same on/off
//! button as the local servers. Off when the PC starts; nothing turns it on but the button.

use crate::App;
use crate::jobs::open_url;
use crate::llm::{loading_button, port_open, stop_button};
use eframe::egui::{self, RichText};
use numapilot::agent::{self, AgentCfg, Source};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

enum Msg {
    Say(String),
    Done(Result<(), String>),
}

#[derive(Default)]
pub struct State {
    cfg: Option<AgentCfg>,
    sources: Vec<Source>,
    installed: bool,
    on: bool,
    ready: bool,
    checked: Option<Instant>,
    /// On/off in progress and the last progress line.
    busy: Option<Receiver<Msg>>,
    note: String,
}

fn spawn(cfg: AgentCfg, on: bool) -> Receiver<Msg> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let r = if on {
            let tx2 = tx.clone();
            agent::up(&cfg, &mut |l| {
                let _ = tx2.send(Msg::Say(l));
            })
        } else {
            agent::down()
        };
        let _ = tx.send(Msg::Done(r));
    });
    rx
}

pub fn ui(app: &mut App, ui: &mut egui::Ui) {
    let mut st = std::mem::take(&mut app.agent);
    if let Some(rx) = st.busy.take() {
        let mut keep = true;
        loop {
            match rx.try_recv() {
                Ok(Msg::Say(l)) => st.note = l,
                Ok(Msg::Done(r)) => {
                    if let Err(e) = r {
                        app.toast(e, false);
                    }
                    st.note.clear();
                    st.checked = None;
                    keep = false;
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    st.checked = None;
                    keep = false;
                    break;
                }
            }
        }
        if keep {
            st.busy = Some(rx);
            ui.ctx().request_repaint_after(Duration::from_millis(300));
        }
    }
    let mut cfg = st.cfg.take().unwrap_or_else(agent::load);
    if st
        .checked
        .is_none_or(|t| t.elapsed() > Duration::from_secs(3))
    {
        st.sources = agent::sources();
        st.installed = agent::hermes_bin().is_some();
        st.on = agent::running();
        st.ready = st.on && port_open(cfg.port);
        st.checked = Some(Instant::now());
    }
    ui.ctx().request_repaint_after(Duration::from_secs(3));

    ui.label(RichText::new(crate::i18n::tr("AI agent")).strong());
    ui.label(
        RichText::new(crate::i18n::tr(
            "Hermes Agent (Nous Research): an assistant that runs commands, edits files, browses \
             and learns skills, using the LLM of this PC chosen below. Off until you click.",
        ))
        .weak(),
    );
    let busy = st.busy.is_some();
    let mut go: Option<bool> = None;
    let mut changed = false;
    ui.horizontal(|ui| {
        let name = "Hermes Agent";
        if !st.installed {
            ui.add_enabled(false, egui::Button::new(format!("▶ {name}")))
                .on_disabled_hover_text(crate::i18n::tr("Install it first"));
        } else if busy {
            ui.add_enabled(false, egui::Button::new(format!("… {name}")));
        } else if st.on && st.ready {
            if stop_button(ui, name)
                .on_hover_text(crate::i18n::tr(
                    "Turn the agent off (the model stays on: it has its own button)",
                ))
                .clicked()
            {
                go = Some(false);
            }
        } else if st.on {
            loading_button(ui, name);
        } else if ui
            .button(format!("▶ {name}"))
            .on_hover_text(crate::i18n::tr(
                "Turn it on (turns on the chosen model first if it is off)",
            ))
            .clicked()
        {
            go = Some(true);
        }
        let (t, c) = if st.ready {
            (crate::t2!("on", "ligado"), crate::theme::ok())
        } else if st.on || busy {
            (crate::t2!("loading", "carregando"), crate::theme::warn())
        } else if !st.installed {
            (
                crate::t2!("not installed", "não instalado"),
                egui::Color32::GRAY,
            )
        } else {
            (crate::t2!("off", "desligado"), egui::Color32::GRAY)
        };
        ui.label(RichText::new(t).color(c));
        if st.ready {
            if crate::theme::small(ui, crate::i18n::tr("open")).clicked() {
                let _ = open_url(&agent::url(&cfg));
            }
            if crate::theme::small(ui, crate::i18n::tr("terminal"))
                .on_hover_text(crate::i18n::tr("Hermes' own terminal interface"))
                .clicked()
                && let Some(b) = agent::hermes_bin()
                && let Err(e) = crate::jobs::in_terminal(&[b.to_string_lossy().to_string()])
            {
                app.toast(e, false);
            }
        }
        if st.on
            && !st.ready
            && !busy
            && crate::theme::small(ui, crate::t2!("cancel", "cancelar")).clicked()
        {
            go = Some(false);
        }
        if (st.on || busy) && crate::theme::small(ui, crate::i18n::tr("log")).clicked() {
            app.start_job("Log: Hermes Agent".to_string(), agent::log_argv());
        }
        let label = if st.installed {
            crate::i18n::tr("Update")
        } else {
            crate::i18n::tr("Install")
        };
        if !st.on
            && !busy
            && crate::theme::small(ui, label)
                .on_hover_text(agent::INSTALL_URL)
                .clicked()
        {
            if let Err(e) =
                crate::jobs::in_terminal(&["sh".into(), "-c".into(), agent::install_script()])
            {
                app.toast(e, false);
            }
            st.checked = None;
        }
        ui.hyperlink_to(crate::i18n::tr("docs"), agent::HOME_PAGE);
    });
    if !st.note.is_empty() {
        ui.label(RichText::new(&st.note).weak());
    }
    ui.horizontal(|ui| {
        ui.label(crate::i18n::tr("LLM"));
        let cur = agent::pick(&cfg, &st.sources).cloned();
        let shown = cur
            .as_ref()
            .map(|s| format!("{}  :{}", s.label, s.port))
            .unwrap_or_else(|| crate::i18n::tr("none: add a local server above").to_string());
        ui.add_enabled_ui(!st.on && !busy, |ui| {
            egui::ComboBox::from_id_salt("agent-llm")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for s in &st.sources {
                        if ui
                            .selectable_label(
                                cur.as_ref().is_some_and(|c| c.key == s.key),
                                format!("{}  :{}", s.label, s.port),
                            )
                            .clicked()
                        {
                            cfg.source = s.key.clone();
                            changed = true;
                        }
                    }
                });
            ui.label(crate::i18n::tr("model id"));
            if ui
                .add(
                    egui::TextEdit::singleline(&mut cfg.model)
                        .hint_text(crate::i18n::tr("automatic"))
                        .desired_width(160.0),
                )
                .on_hover_text(crate::i18n::tr(
                    "Empty = the model the server lists first (/v1/models)",
                ))
                .lost_focus()
            {
                changed = true;
            }
            ui.label(crate::i18n::tr("Port"));
            if ui
                .add(egui::DragValue::new(&mut cfg.port).range(1024..=65535))
                .on_hover_text(crate::i18n::tr("Port of the agent's web page"))
                .changed()
            {
                changed = true;
            }
        });
    });
    if changed && let Err(e) = agent::save(&cfg) {
        app.toast(
            crate::tf!("Could not save: {e}", "Não consegui salvar: {e}"),
            false,
        );
    }
    if let Some(on) = go
        && st.busy.is_none()
    {
        if on && let Err(e) = agent::save(&cfg) {
            app.toast(
                crate::tf!("Could not save: {e}", "Não consegui salvar: {e}"),
                false,
            );
        }
        st.busy = Some(spawn(cfg.clone(), on));
        ui.ctx().request_repaint();
    }
    st.cfg = Some(cfg);
    app.agent = st;
    ui.separator();
}
