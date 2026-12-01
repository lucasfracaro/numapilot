//! "My containers" block of the Lab tab and the "New container" wizard
//! (templates from `numapilot::boxes`).

use crate::App;
use crate::jobs::{home, sibling, spawn_detached};
use eframe::egui::{self, Color32, RichText};
use numapilot::boxes::{self, Kind, TEMPLATES};
use numapilot::containers::Container;
use std::sync::Mutex;

#[derive(Clone, Default)]
struct Wizard {
    template: usize,
    nick: String,
    name: String,
    /// The real name was typed by hand (stop deriving it from the nickname).
    name_edited: bool,
    folder: String,
    folder_edited: bool,
    port: u16,
}

impl Wizard {
    fn pick(&mut self, i: usize) {
        self.template = i;
        let t = &TEMPLATES[i];
        self.port = if t.host_port > 0 {
            boxes::free_port(t.host_port)
        } else {
            0
        };
        if !self.name_edited {
            self.name = boxes::suggest_name(&self.nick, t);
        }
        self.follow();
    }

    /// Default folder: ~/containers/<real name>.
    fn follow(&mut self) {
        if !self.folder_edited {
            self.folder = format!("~/containers/{}", self.name);
        }
    }
}

static WIZ: Mutex<Option<Wizard>> = Mutex::new(None);
/// Container waiting for "remove?" confirmation, and whether to erase its data too.
static REMOVE: Mutex<Option<(String, bool)>> = Mutex::new(None);

fn cli(args: &[&str]) -> Vec<String> {
    let mut v = vec![sibling("numapilot"), "box".to_string()];
    v.extend(args.iter().map(|s| s.to_string()));
    v
}

/// "My containers": the ones made by the wizard, with open/on/off/remove, plus the
/// "New container" button.
pub fn ui(app: &mut App, ui: &mut egui::Ui, containers: &[Container]) {
    let mine = boxes::apps_from(containers);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            crate::theme::title(ui, crate::i18n::tr("My containers"));
            if ui
                .button(crate::i18n::tr("New container…"))
                .on_hover_text(crate::i18n::tr(
                    "Creates a container from a ready template (Jupyter, VS Code, chat, database, Ubuntu...) step by step",
                ))
                .clicked()
                && let Ok(mut w) = WIZ.lock()
            {
                let mut n = Wizard::default();
                n.pick(0);
                *w = Some(n);
            }
        });
        if mine.is_empty() {
            ui.label(
                RichText::new(crate::i18n::tr(
                    "None yet. \"New container…\" makes one in a few clicks and adds it to the menu shortcuts.",
                ))
                .weak(),
            );
        }
        for a in &mine {
            let c = containers.iter().find(|c| c.name == a.name);
            let running = c.is_some_and(|c| c.running);
            let nick = numapilot::launchers::container_name(&format!("c:{}", a.name));
            let t = boxes::template(&a.template);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&nick).strong());
                if nick != a.name {
                    ui.label(RichText::new(format!("({})", a.name)).weak().small());
                }
                ui.label(
                    RichText::new(t.map(|t| crate::i18n::tr(t.name)).unwrap_or(&a.template))
                        .weak(),
                );
                let (s, col) = if running {
                    (crate::i18n::tr("running"), crate::theme::ok())
                } else {
                    (crate::t2!("stopped", "parado"), Color32::GRAY)
                };
                ui.label(RichText::new(s).color(col));
                if ui
                    .button(crate::i18n::tr("Open"))
                    .on_hover_text(crate::i18n::tr(
                        "Same as the menu shortcut: turns it on, opens it and turns it off when you close it",
                    ))
                    .clicked()
                    && let Err(e) = spawn_detached(&[
                        sibling("numapilot-gui"),
                        "--open".into(),
                        format!("box-{}", a.name),
                    ])
                {
                    app.toast(e.to_string(), false);
                }
                if a.kind != Kind::Box {
                    let eng = numapilot::containers::engine().unwrap_or_else(|| "podman".into());
                    let (label, verb) = if running {
                        (crate::i18n::tr("Turn off"), "stop")
                    } else {
                        (crate::i18n::tr("Turn on"), "start")
                    };
                    if crate::theme::small(ui, label).clicked() {
                        app.start_job(
                            crate::tf!("{} {}", "{} {}", label, nick),
                            vec![eng, verb.into(), a.name.clone()],
                        );
                    }
                }
                if let Some(secret) = boxes::secret_of(&a.name)
                    && crate::theme::small(ui, crate::i18n::tr("copy password"))
                        .on_hover_text(crate::i18n::tr(
                            "Password or token of the page or database",
                        ))
                        .clicked()
                {
                    ui.ctx().copy_text(secret);
                    app.toast(crate::i18n::tr("Password copied"), true);
                }
                if a.kind == Kind::Service && !a.url.is_empty() {
                    ui.label(RichText::new(&a.url).weak().small());
                }
                if crate::theme::small(ui, crate::i18n::tr("remove")).clicked()
                    && let Ok(mut r) = REMOVE.lock()
                {
                    *r = Some((a.name.clone(), false));
                }
            });
        }
    });
    remove_window(app, ui.ctx());
    wizard_window(app, ui.ctx(), containers);
}

fn remove_window(app: &mut App, ctx: &egui::Context) {
    let Ok(mut g) = REMOVE.lock() else { return };
    let Some((name, data)) = g.as_mut() else {
        return;
    };
    let mut open = true;
    let mut done = false;
    egui::Window::new(crate::tf!("Remove {}?", "Remover {}?", name))
        .id(egui::Id::unique("numapilot-box-remove"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(crate::i18n::tr(
                "The container and its menu shortcut go away. Files in the shared folder on the PC stay.",
            ));
            ui.checkbox(
                data,
                crate::i18n::tr("also erase its data volume (settings, history, database)"),
            );
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Remove")).clicked() {
                    let mut a = vec!["remove", name.as_str()];
                    if *data {
                        a.push("--data");
                    }
                    app.start_job(
                        crate::tf!("Removing {}", "Removendo {}", name),
                        cli(&a),
                    );
                    done = true;
                }
                if ui.button(crate::i18n::tr("Cancel")).clicked() {
                    done = true;
                }
            });
        });
    if !open || done {
        *g = None;
    }
}

fn wizard_window(app: &mut App, ctx: &egui::Context, containers: &[Container]) {
    let Ok(mut g) = WIZ.lock() else { return };
    let Some(w) = g.as_mut() else { return };
    let mut open = true;
    let mut done = false;
    egui::Window::new(crate::i18n::tr("New container"))
        .id(egui::Id::unique("numapilot-box-wizard"))
        .open(&mut open)
        .default_size([640.0, 560.0])
        .collapsible(false)
        .vscroll(true)
        .show(ctx, |ui| {
            egui::CollapsingHeader::new(crate::i18n::tr("Quick guide: what is a container?"))
                .id_salt("box-guide")
                .show(ui, |ui| {
                    for line in boxes::GUIDE {
                        ui.label(format!("• {}", crate::i18n::tr(line)));
                    }
                });
            ui.add_space(6.0);
            ui.label(RichText::new(crate::i18n::tr("1. Choose what you want")).strong());
            let mut pick = None;
            for (i, t) in TEMPLATES.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    if ui.radio(w.template == i, crate::i18n::tr(t.name)).clicked() {
                        pick = Some(i);
                    }
                });
                ui.indent(("box-about", i), |ui| {
                    ui.label(RichText::new(crate::i18n::tr(t.about)).weak().small());
                });
            }
            if let Some(i) = pick {
                w.pick(i);
            }
            let t = &TEMPLATES[w.template];
            ui.add_space(6.0);
            ui.label(RichText::new(crate::i18n::tr("2. Give it a name")).strong());
            egui::Grid::new("box-names").num_columns(2).show(ui, |ui| {
                ui.label(crate::i18n::tr("Nickname:"));
                if ui
                    .add(
                        egui::TextEdit::singleline(&mut w.nick)
                            .desired_width(260.0)
                            .hint_text(crate::i18n::tr("e.g. MBA classes")),
                    )
                    .on_hover_text(crate::i18n::tr(
                        "Shown in the menu between parentheses, \"JupyterLab (MBA classes)\". It can be changed later.",
                    ))
                    .changed()
                    && !w.name_edited
                {
                    w.name = boxes::suggest_name(&w.nick, t);
                    w.follow();
                }
                ui.end_row();
                ui.label(crate::i18n::tr("Real name:"));
                if ui
                    .add(egui::TextEdit::singleline(&mut w.name).desired_width(260.0))
                    .on_hover_text(crate::i18n::tr(
                        "The container's own name (podman/docker). It can't be changed later; the nickname can.",
                    ))
                    .changed()
                {
                    w.name_edited = true;
                    w.follow();
                }
                ui.end_row();
                if !t.folder_at.is_empty() {
                    ui.label(crate::i18n::tr("Folder of the PC:"));
                    if ui
                        .add(egui::TextEdit::singleline(&mut w.folder).desired_width(360.0))
                        .on_hover_text(crate::tf!(
                            "Your files: it appears as {} inside the container",
                            "Seus arquivos: aparece como {} dentro do container",
                            t.folder_at
                        ))
                        .changed()
                    {
                        w.folder_edited = true;
                    }
                    ui.end_row();
                }
                if w.port > 0 {
                    ui.label(crate::i18n::tr("Port:"));
                    ui.label(
                        RichText::new(crate::tf!(
                            "{} (only on this PC)",
                            "{} (só neste PC)",
                            w.port
                        ))
                        .weak(),
                    );
                    ui.end_row();
                }
            });
            let taken = containers.iter().any(|c| c.name == w.name);
            let valid = boxes::valid_name(&w.name);
            let no_distrobox =
                t.kind == Kind::Box && !numapilot::containers::which("distrobox");
            let no_engine = numapilot::containers::engine().is_none();
            let warn = |ui: &mut egui::Ui, s: &str| {
                ui.label(RichText::new(s).color(crate::theme::warn()));
            };
            if !valid {
                warn(ui, crate::i18n::tr("Real name: use letters, digits, '.', '_' or '-', starting with a letter or digit."));
            } else if taken {
                warn(ui, crate::i18n::tr("There is already a container with this name."));
            }
            if no_engine {
                warn(ui, crate::i18n::tr("Install podman:  sudo pacman -S podman"));
            }
            if no_distrobox {
                warn(ui, crate::i18n::tr("distrobox is not installed: sudo pacman -S distrobox"));
            }
            ui.add_space(6.0);
            ui.label(RichText::new(crate::i18n::tr("3. Review and create")).strong());
            let folder = (!t.folder_at.is_empty() && !w.folder.trim().is_empty())
                .then(|| numapilot::datasci::expand(w.folder.trim(), &home()));
            let plan = boxes::Plan {
                template: t,
                name: w.name.clone(),
                folder: folder.map(|f| f.to_string_lossy().into_owned()),
                host_port: w.port,
                secret: if t.user == boxes::User::Root && t.id != "postgres" {
                    String::new()
                } else {
                    "••••".into()
                },
                llm_port: numapilot::labcfg::LabSettings::load().get("LLM_PORT"),
            };
            let (uid, gid) = unsafe { (libc::getuid(), libc::getgid()) };
            let eng = numapilot::containers::engine().unwrap_or_else(|| "podman".into());
            ui.label(RichText::new(match t.kind {
                Kind::Web => crate::i18n::tr("It opens in its own window from the menu shortcut (\"numapilot AI\"), which turns it on and off for you."),
                Kind::Service => crate::i18n::tr("The menu shortcut turns it on and opens a terminal in it; the password is in \"copy password\"."),
                Kind::Box => crate::i18n::tr("The menu shortcut opens a terminal inside it; programs installed there can be exported to the menu with distrobox-export."),
            }).weak());
            egui::CollapsingHeader::new(crate::i18n::tr("Command that will run"))
                .id_salt("box-cmd")
                .show(ui, |ui| {
                    let cmd = plan
                        .argv(&eng, uid, gid)
                        .iter()
                        .map(|a| numapilot::launchers::exec_quote(a))
                        .collect::<Vec<_>>()
                        .join(" ");
                    ui.add(
                        egui::Label::new(RichText::new(cmd).monospace().small()).wrap(),
                    );
                    ui.label(
                        RichText::new(crate::i18n::tr(
                            "The password is made when creating and kept in ~/.config/numapilot/box-secrets.env.",
                        ))
                        .weak()
                        .small(),
                    );
                });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let ok = valid && !taken && !no_engine && !no_distrobox;
                if ui
                    .add_enabled(
                        ok,
                        egui::Button::new(crate::i18n::tr("Create (slow the 1st time)")),
                    )
                    .clicked()
                {
                    let mut a = vec![
                        "new".to_string(),
                        w.name.clone(),
                        "--template".into(),
                        t.id.into(),
                    ];
                    if !w.nick.trim().is_empty() {
                        a.push("--nick".into());
                        a.push(w.nick.trim().into());
                    }
                    if let Some(f) = &plan.folder {
                        a.push("--dir".into());
                        a.push(f.clone());
                    }
                    let argv: Vec<&str> = a.iter().map(String::as_str).collect();
                    app.start_job(
                        crate::tf!("Creating {}", "Criando {}", w.name),
                        cli(&argv),
                    );
                    done = true;
                }
                if ui.button(crate::i18n::tr("Cancel")).clicked() {
                    done = true;
                }
            });
        });
    if !open || done {
        *g = None;
    }
}
