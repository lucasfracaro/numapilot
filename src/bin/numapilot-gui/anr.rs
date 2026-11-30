//! "ANR" tab: ANR FG (Apex Neural Rendering) frame generation in Proton games. Lists the games it
//! is installed in, with a remove button each, and a + button that asks for the game's .exe and
//! installs it there (`numapilot anr install`, in a job window).

use crate::App;
use eframe::egui::{self, RichText};
use numapilot::anr;
use std::sync::Mutex;

/// The .exe the file dialog returned (the dialog runs in a thread, so the window keeps drawing).
static PICKED: Mutex<Option<Option<String>>> = Mutex::new(None);
static PICKING: Mutex<bool> = Mutex::new(false);

/// Where the dialog opens: the first Steam library's games, else the home folder.
fn start_dir() -> String {
    numapilot::steam::libraries()
        .into_iter()
        .map(|l| l.join("common"))
        .find(|p| p.is_dir())
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| std::env::var("HOME").unwrap_or_default())
}

fn pick_exe(ctx: egui::Context) {
    if let Ok(mut p) = PICKING.lock() {
        if *p {
            return;
        }
        *p = true;
    }
    std::thread::spawn(move || {
        let dir = start_dir();
        let title = crate::t2!("The game's .exe", "O .exe do jogo");
        let tries: [(&str, Vec<String>); 2] = [
            (
                "kdialog",
                vec![
                    "--title".into(),
                    title.into(),
                    "--getopenfilename".into(),
                    dir.clone(),
                    "*.exe *.EXE|Windows games (*.exe)".into(),
                ],
            ),
            (
                "zenity",
                vec![
                    "--file-selection".into(),
                    format!("--title={title}"),
                    format!("--filename={dir}/"),
                    "--file-filter=*.exe *.EXE".into(),
                ],
            ),
        ];
        let mut got = None;
        for (bin, args) in tries {
            if numapilot::containers::which(bin) {
                got = std::process::Command::new(bin)
                    .args(&args)
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                    .filter(|s| !s.is_empty());
                break;
            }
        }
        if let Ok(mut p) = PICKED.lock() {
            *p = Some(got);
        }
        if let Ok(mut p) = PICKING.lock() {
            *p = false;
        }
        ctx.request_repaint();
    });
}

fn install(app: &mut App, target: &str) {
    app.start_job(
        "ANR FG",
        vec![
            crate::jobs::sibling("numapilot"),
            "anr".into(),
            "install".into(),
            target.into(),
            "--steam".into(),
        ],
    );
}

pub fn ui(app: &mut App, ui: &mut egui::Ui) {
    egui::ScrollArea::vertical()
        .id_salt("anr_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| body(app, ui));
}

fn body(app: &mut App, ui: &mut egui::Ui) {
    let p = crate::theme::pal(ui);
    crate::theme::title(ui, "ANR FG (Apex Neural Rendering)");
    ui.label(
        RichText::new(crate::t2!(
            "Neural frame generation that takes the place of DLSS Frame Generation inside the game. It only works in games that offer DLSS frame generation, through Proton, and runs on the card that renders the game. It is a closed beta from Apex Compute: numapilot downloads it from their GitHub release (fixed checksum) with their OptiScaler build. Do not use it in online games (the anti-cheat may ban you).",
            "Geração de quadros neural que entra no lugar do DLSS Frame Generation dentro do jogo. Só funciona em jogos que oferecem a geração de quadros do DLSS, pelo Proton, e roda na placa que renderiza o jogo. É um beta fechado da Apex Compute: o numapilot baixa da release deles no GitHub (checksum fixo) junto com o OptiScaler deles. Não use em jogos online (anti-cheat pode banir)."
        ))
        .weak(),
    );
    ui.add_space(8.0);

    let gpus = app.topo.gpus.clone();
    crate::theme::section(ui, crate::t2!("Cards", "Placas"), None, |ui| {
        if gpus.is_empty() {
            ui.label(
                RichText::new(crate::t2!("No card found.", "Nenhuma placa encontrada.")).weak(),
            );
        }
        for g in &gpus {
            let (s, why) = anr::support(g);
            ui.horizontal_wrapped(|ui| {
                let (t, c) = match s {
                    anr::Support::Official => (crate::t2!("supported", "suportada"), p.ok),
                    anr::Support::Untested => (crate::t2!("should run", "deve rodar"), p.warn),
                    anr::Support::No => (crate::t2!("no", "não"), p.err),
                };
                crate::theme::chip(ui, t, c);
                ui.label(RichText::new(&g.alias).strong());
                ui.label(RichText::new(why).small());
            });
        }
    });
    ui.add_space(8.0);

    // a file the dialog returned: install there right away
    if let Some(Some(f)) = PICKED.lock().ok().and_then(|mut x| x.take()) {
        install(app, &f);
    }
    let games = crate::bg::cached(
        "anr-games",
        std::time::Duration::from_secs(3),
        ui.ctx(),
        anr::games,
    );
    let mut action: Option<Vec<String>> = None;
    crate::theme::section(
        ui,
        crate::t2!("Games with ANR FG", "Jogos com o ANR FG"),
        Some(crate::t2!(
            "+ asks for the game's .exe (in steamapps/common/<game>/...) and installs it in that folder; numapilot's FSR 4 in that game is removed first (ANR brings its own OptiScaler). After installing, turn on DLSS frame generation in the game.",
            "O + pede o .exe do jogo (em steamapps/common/<jogo>/...) e instala nessa pasta; o FSR 4 do numapilot nesse jogo sai antes (o ANR traz o próprio OptiScaler). Depois de instalar, ligue a geração de quadros do DLSS no jogo."
        )),
        |ui| {
            ui.horizontal(|ui| {
                let busy = PICKING.lock().map(|b| *b).unwrap_or(false);
                if ui
                    .add_enabled(
                        !busy,
                        egui::Button::new(
                            RichText::new(crate::t2!("+ Add game", "+ Adicionar jogo")).strong(),
                        ),
                    )
                    .on_hover_text(crate::t2!(
                        "Choose the game's .exe; the files go into its folder",
                        "Escolha o .exe do jogo; os arquivos vão para a pasta dele"
                    ))
                    .clicked()
                {
                    pick_exe(ui.ctx().clone());
                }
                // typed path or Steam appid, for desktops without kdialog/zenity
                let id = egui::Id::unique("anr-path");
                let mut path: String = ui.data_mut(|d| d.get_temp(id).unwrap_or_default());
                ui.add(
                    egui::TextEdit::singleline(&mut path)
                        .hint_text(crate::t2!(
                            "or the .exe, its folder or the Steam appid",
                            "ou o .exe, a pasta dele ou o appid da Steam"
                        ))
                        .desired_width(340.0),
                );
                if ui
                    .add_enabled(
                        !path.trim().is_empty(),
                        egui::Button::new(crate::t2!("Install", "Instalar")),
                    )
                    .clicked()
                {
                    action = Some(vec!["install".into(), path.trim().into(), "--steam".into()]);
                    path.clear();
                }
                ui.data_mut(|d| d.insert_temp(id, path));
            });
            ui.add_space(6.0);
            match &games {
                None => {
                    ui.spinner();
                }
                Some(g) if g.is_empty() => {
                    ui.label(
                        RichText::new(crate::t2!("No game yet.", "Nenhum jogo ainda.")).weak(),
                    );
                }
                Some(g) => {
                    for x in g {
                        game_row(ui, x, &p, &mut action);
                        ui.separator();
                    }
                }
            }
        },
    );
    if let Some(args) = action {
        let mut v = vec![crate::jobs::sibling("numapilot"), "anr".into()];
        v.extend(args);
        app.start_job("ANR FG", v);
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if crate::theme::small(
            ui,
            crate::t2!("Releases and notes (GitHub)", "Versões e notas (GitHub)"),
        )
        .clicked()
            && let Err(e) = crate::jobs::open_url(anr::RELEASES_URL)
        {
            app.toast(e.to_string(), false);
        }
        ui.label(
            RichText::new(crate::tf!(
                "Version {}. On the command line: numapilot anr",
                "Versão {}. Na linha de comando: numapilot anr",
                anr::VERSION
            ))
            .small()
            .weak(),
        );
    });
}

fn game_row(
    ui: &mut egui::Ui,
    g: &anr::Game,
    p: &crate::theme::Pal,
    action: &mut Option<Vec<String>>,
) {
    let dir = g.dir.to_string_lossy().to_string();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(g.label()).strong());
        crate::theme::chip(ui, &g.version, p.ok);
        crate::theme::chip(
            ui,
            &crate::tf!("OptiScaler as {}", "OptiScaler como {}", g.proxy),
            p.weak,
        );
    });
    ui.label(RichText::new(&dir).small().weak());
    let line = anr::launch_line(&g.proxy);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(crate::t2!("Launch options:", "Opções de inicialização:")).small());
        ui.label(RichText::new(&line).monospace().small());
        if crate::theme::small(ui, crate::t2!("Copy", "Copiar")).clicked() {
            ui.ctx().copy_text(line.clone());
        }
        if g.steam.is_some()
            && crate::theme::small(ui, crate::t2!("Put in Steam", "Pôr na Steam"))
                .on_hover_text(crate::t2!(
                    "Writes the line in the game's launch options (close Steam first)",
                    "Grava a linha nas opções de inicialização do jogo (feche a Steam antes)"
                ))
                .clicked()
        {
            *action = Some(vec!["steam-on".into(), dir.clone()]);
        }
        if crate::theme::small(ui, crate::t2!("Reinstall", "Reinstalar"))
            .on_hover_text(crate::t2!(
                "Copies the files again (keeps nr_fg.ini)",
                "Copia os arquivos de novo (mantém o nr_fg.ini)"
            ))
            .clicked()
        {
            *action = Some(vec!["install".into(), dir.clone()]);
        }
        if ui
            .button(RichText::new(crate::t2!("Remove", "Remover")).color(p.err))
            .on_hover_text(crate::t2!(
                "Takes ANR FG and its OptiScaler out of the folder and restores what was there",
                "Tira o ANR FG e o OptiScaler dele da pasta e devolve o que estava lá"
            ))
            .clicked()
        {
            *action = Some(vec!["remove".into(), dir.clone(), "--steam".into()]);
        }
    });
}
