use std::{
    fs::{self, OpenOptions},
    hash::BuildHasher,
    io::Write,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui::{self, Context};
use mapgen_edm::{
    export::{self, ExportFormat, ExportGoods, ExportPlayers, ExportSlot},
    relief::{
        DepartureMode, EngineMode, Geography, IslandKind, MapRequest, MirrorMode, PlayableMap,
        PlayerOptions, SIZES_AND_PLAYERS,
    },
};

use crate::{
    appearance::{icon, tr, Language, Sprites},
    relief_view::NATIONS,
    MapImage,
};

const GEOGRAPHIES: [(Geography, &str); 5] = [
    (Geography::Classic, "Classique"),
    (Geography::Continental, "Continental"),
    (
        Geography::Islands(IslandKind::IndividualSimplex),
        "Îles individuelles",
    ),
    (Geography::Islands(IslandKind::Teams), "Îles par équipe"),
    (
        Geography::Islands(IslandKind::Individual),
        "Îles individuelles — relief ondulé",
    ),
];
const DEPARTURES: [(DepartureMode, &str); 6] = [
    (DepartureMode::Automatic, "Automatique"),
    (DepartureMode::Classic, "Classique"),
    (DepartureMode::Spacing, "Éloignement"),
    (DepartureMode::Fair, "Équilibré"),
    (DepartureMode::Teams, "Par équipes"),
    (DepartureMode::Islands, "Îles"),
];

pub struct Generation {
    engine: EngineMode,
    side: usize,
    seed: u32,
    geography: Geography,
    departure: DepartureMode,
    mirror: MirrorMode,
    count: usize,
    players: [PlayerOptions; 20],
    random_team_count: u8,
    players_open: bool,
    pending: Option<Receiver<Result<(String, PlayableMap), String>>>,
    export_path: Option<String>,
    saving: Option<Receiver<Result<PathBuf, String>>>,
    export_players: ExportPlayers,
    saved: Option<PathBuf>,
    export_error: Option<String>,
}

impl Default for Generation {
    fn default() -> Self {
        Self {
            engine: EngineMode::Classic,
            side: 512,
            seed: 2026100817,
            geography: Geography::Classic,
            departure: DepartureMode::Automatic,
            mirror: MirrorMode::None,
            count: 4,
            players: [PlayerOptions::default(); 20],
            random_team_count: 2,
            players_open: false,
            pending: None,
            export_path: None,
            saving: None,
            export_players: ExportPlayers::All,
            saved: None,
            export_error: None,
        }
    }
}

impl Generation {
    pub fn controls(&mut self, ui: &mut egui::Ui, sprites: &Sprites) {
        let lang = Language::current(ui.ctx());
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                field(ui, lang.text("Mode"), |ui| {
                    let engines = [
                        (EngineMode::Classic, "Classique"),
                        (EngineMode::Upgraded, "Amélioré"),
                    ];
                    choice(ui, "engine", 106.0, &mut self.engine, &engines, lang);
                });
                field(ui, lang.text("Archétype"), |ui| {
                    if choice(
                        ui,
                        "geography",
                        156.0,
                        &mut self.geography,
                        &GEOGRAPHIES,
                        lang,
                    ) {
                        self.departure = DepartureMode::Automatic;
                        self.mirror = MirrorMode::None;
                    }
                });
                field(ui, lang.text("Départs"), |ui| {
                    let available: Vec<_> = DEPARTURES
                        .iter()
                        .copied()
                        .filter(|(id, _)| {
                            if !matches!(self.geography, Geography::Islands(_)) {
                                *id != DepartureMode::Islands
                            } else {
                                matches!(
                                    id,
                                    DepartureMode::Automatic
                                        | DepartureMode::Islands
                                        | DepartureMode::Spacing
                                ) || (self.geography == Geography::Islands(IslandKind::Teams)
                                    && *id == DepartureMode::Teams)
                            }
                        })
                        .collect();
                    choice(
                        ui,
                        "departure",
                        116.0,
                        &mut self.departure,
                        &available,
                        lang,
                    );
                });
                field(ui, lang.text("Miroir"), |ui| {
                    ui.add_enabled_ui(!matches!(self.geography, Geography::Islands(_)), |ui| {
                        let modes = [
                            (MirrorMode::None, "Aucun"),
                            (MirrorMode::Long, "Axe long"),
                            (MirrorMode::Short, "Axe court"),
                            (MirrorMode::Both, "Les deux"),
                        ];
                        choice(ui, "mirror", 101.0, &mut self.mirror, &modes, lang);
                    });
                });
                field(ui, "", |ui| {
                    if ui
                        .add_sized(
                            [100.0, 27.0],
                            egui::Button::new(lang.text("Générer"))
                                .fill(ui.visuals().selection.bg_fill),
                        )
                        .clicked()
                    {
                        self.start(ui.ctx());
                    }
                });
                field(ui, "", |ui| {
                    ui.add_enabled(false, egui::Button::new(lang.text("Générer un lot…")))
                        .on_disabled_hover_text(
                            lang.text("Prévu dans une prochaine étape du portage."),
                        );
                });
            });
            ui.horizontal_wrapped(|ui| {
                field(ui, lang.text("Taille"), |ui| {
                    egui::ComboBox::from_id_salt("size")
                        .width(66.0)
                        .selected_text(self.side.to_string())
                        .show_ui(ui, |ui| {
                            for (side, limit) in SIZES_AND_PLAYERS {
                                if ui
                                    .selectable_value(&mut self.side, side, side.to_string())
                                    .changed()
                                {
                                    self.count = self.count.min(limit);
                                }
                            }
                        });
                });
                field(ui, lang.text("Joueurs"), |ui| {
                    let limit = SIZES_AND_PLAYERS[(self.side - 256) / 64].1;
                    ui.add_sized(
                        [65.0, 27.0],
                        egui::DragValue::new(&mut self.count).range(2..=limit),
                    );
                });
                field(ui, lang.text("Seed"), |ui| {
                    ui.add_sized(
                        [121.0, 27.0],
                        egui::DragValue::new(&mut self.seed).range(0..=u32::MAX),
                    );
                });
                field(ui, "", |ui| {
                    if ui
                        .add_sized([34.0, 27.0], egui::Button::image(icon(&sprites.dice)))
                        .on_hover_text(lang.text("Nouveau seed"))
                        .clicked()
                    {
                        self.seed = std::collections::hash_map::RandomState::new()
                            .hash_one(self.seed) as u32;
                    }
                });
                field(ui, "", |ui| {
                    if ui
                        .button(lang.text("Copier"))
                        .on_hover_text(lang.text("Copier le seed"))
                        .clicked()
                    {
                        ui.ctx().copy_text(self.seed.to_string());
                    }
                });
                field(ui, "", |ui| {
                    if ui
                        .add(egui::Button::image_and_text(
                            icon(&sprites.starts),
                            lang.text("Civilisations et équipes…"),
                        ))
                        .clicked()
                    {
                        self.players_open = true;
                    }
                });
            });
        });
    }

    pub fn players_dialog(&mut self, ctx: &Context) {
        let lang = Language::current(ctx);
        let mut open = self.players_open;
        if open {
            egui::Window::new(lang.text("Civilisations et équipes"))
                .id(egui::Id::new("generation players"))
                .open(&mut open)
                .collapsible(false)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        egui::Grid::new("generated players").show(ui, |ui| {
                            ui.label(lang.text("Joueur"));
                            ui.label(lang.text("Civilisation"));
                            ui.label(lang.text("Équipe"));
                            ui.end_row();
                            for (i, player) in self.players[..self.count].iter_mut().enumerate() {
                                ui.label(format!("J{}", i + 1));
                                let index = if player.nation == 255 {
                                    0
                                } else {
                                    usize::from(player.nation) + 1
                                };
                                egui::ComboBox::from_id_salt(("nation", i))
                                    .selected_text(lang.text(NATIONS[index].1))
                                    .show_ui(ui, |ui| {
                                        for (id, name) in NATIONS {
                                            ui.selectable_value(
                                                &mut player.nation,
                                                id,
                                                lang.text(name),
                                            );
                                        }
                                    });
                                let label = match player.team {
                                    -1 => "?".into(),
                                    0 => "—".into(),
                                    number => number.to_string(),
                                };
                                egui::ComboBox::from_id_salt(("team", i))
                                    .selected_text(label)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut player.team,
                                            -1,
                                            lang.text("? · Aléatoire"),
                                        );
                                        ui.selectable_value(
                                            &mut player.team,
                                            0,
                                            lang.text("— · Sans équipe"),
                                        );
                                        for team in 1..=20 {
                                            ui.selectable_value(
                                                &mut player.team,
                                                team,
                                                team.to_string(),
                                            );
                                        }
                                    });
                                ui.end_row();
                            }
                        });
                        if self.players[..self.count]
                            .iter()
                            .any(|player| player.team == -1)
                        {
                            ui.horizontal(|ui| {
                                ui.label(lang.text("Nombre d’équipes"));
                                ui.add(
                                    egui::DragValue::new(&mut self.random_team_count).range(2..=20),
                                );
                            });
                        }
                    });
                });
        }
        self.players_open = open;
    }

    pub fn result_summary(&self, ui: &mut egui::Ui, image: &MapImage) {
        ui.collapsing(tr(ui, "Carte affichée"), |ui| {
            if let Some(result) = &image.generated {
                let placed = result.slots.iter().filter(|s| s.position.is_some()).count();
                ui.label(format!("{placed}/{} départs", result.slots.len()));
                if placed < result.slots.len() {
                    let missing = result
                        .slots
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.position.is_none())
                        .map(|(i, _)| format!("J{}", i + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!("Sans départ · {missing}"),
                    );
                }
                if result.slots.iter().any(|slot| slot.team > 0) {
                    ui.collapsing("Équipes de cette carte", |ui| {
                        for (i, slot) in result.slots.iter().enumerate() {
                            if slot.team == 0 {
                                ui.label(format!("J{} · Sans équipe", i + 1));
                            } else {
                                ui.label(format!("J{} · Équipe {}", i + 1, slot.team));
                            }
                        }
                    });
                }
                let passed = result.checks.iter().filter(|c| c.passed).count();
                ui.collapsing(
                    format!("{passed}/{} contrôles", result.checks.len()),
                    |ui| {
                        for check in &result.checks {
                            if check.passed {
                                ui.label(check.label);
                            } else {
                                ui.colored_label(ui.visuals().warn_fg_color, check.label);
                            }
                        }
                    },
                );
            }
        });
    }

    pub fn export_button(&mut self, ui: &mut egui::Ui, image: &MapImage, sprites: &Sprites) {
        let export = ui.add_enabled(
            image.generated.is_some() && self.saving.is_none(),
            egui::Button::image_and_text(icon(&sprites.export), tr(ui, "Exporter…")),
        );
        if image.generated.is_none() {
            export.clone().on_disabled_hover_text(tr(
                ui,
                "L’export EDM/MAP est disponible pour une carte générée.",
            ));
        }
        if export.clicked() {
            if let Some(data) = &image.generated {
                let complete = data.slots.iter().all(|slot| slot.position.is_some());
                let format = if complete { "map" } else { "edm" };
                let folder = std::env::current_exe()
                    .ok()
                    .and_then(|path| path.parent().map(Path::to_owned))
                    .unwrap_or_default()
                    .join("output");
                self.export_path = Some(
                    folder
                        .join(format!("{}.{format}", image.name))
                        .to_string_lossy()
                        .into_owned(),
                );
                self.export_players = if complete {
                    ExportPlayers::All
                } else {
                    ExportPlayers::Placed
                };
                self.export_error = None;
            }
        }
    }

    pub fn status(&mut self, ui: &mut egui::Ui) {
        if self.pending.is_some() || self.saving.is_some() || self.saved.is_some() {
            ui.horizontal_wrapped(|ui| {
                if self.pending.is_some() {
                    ui.spinner();
                    ui.weak(tr(ui, "Génération en cours…"));
                }
                if self.saving.is_some() {
                    ui.spinner();
                    ui.weak(tr(ui, "Export en cours…"));
                }
                if let Some(path) = &self.saved {
                    ui.label(tr(ui, "Carte exportée"))
                        .on_hover_text(path.display().to_string());
                    if ui.button(tr(ui, "Ouvrir le fichier")).clicked() {
                        self.export_error = open(path).err().map(|error| error.to_string());
                    }
                    if ui.button(tr(ui, "Ouvrir le dossier")).clicked() {
                        if let Some(folder) = path.parent() {
                            self.export_error = open(folder).err().map(|error| error.to_string());
                        }
                    }
                }
            });
        }
        if self.export_path.is_none() {
            if let Some(error) = &self.export_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        }
    }

    pub fn export_dialog(&mut self, ctx: &Context, image: &MapImage) {
        if let Some(pending) = &self.saving {
            match pending.try_recv() {
                Ok(Ok(path)) => {
                    self.saved = Some(path);
                    self.export_error = None;
                    self.saving = None;
                    self.export_path = None;
                }
                Ok(Err(error)) => {
                    self.export_error = Some(error);
                    self.saving = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.export_error = Some("L’export a été interrompu.".into());
                    self.saving = None;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let (Some(path), Some(data)) = (&mut self.export_path, &image.generated) else {
            return;
        };
        let mut visible = true;
        let mut save = false;
        egui::Window::new(Language::current(ctx).text("Exporter la carte"))
            .id(egui::Id::new("map export"))
            .open(&mut visible)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.strong(&image.name);
                ui.add_enabled_ui(self.saving.is_none(), |ui| {
                    ui.horizontal(|ui| {
                        let is_map = Path::new(path)
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("map"));
                        for (label, ext, selected) in [
                            ("EDM · éditeur", "edm", !is_map),
                            ("MAP · jeu", "map", is_map),
                        ] {
                            if ui.selectable_label(selected, tr(ui, label)).clicked() {
                                *path = Path::new(path)
                                    .with_extension(ext)
                                    .to_string_lossy()
                                    .into_owned();
                                if ext == "map" {
                                    self.export_players = ExportPlayers::All;
                                }
                            }
                        }
                    });
                    ui.label(tr(ui, "Destination"));
                    ui.add(egui::TextEdit::singleline(path).desired_width(460.0));
                    if !Path::new(path)
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("map"))
                    {
                        ui.radio_value(
                            &mut self.export_players,
                            ExportPlayers::All,
                            tr(ui, "Tous les joueurs"),
                        );
                        ui.radio_value(
                            &mut self.export_players,
                            ExportPlayers::Placed,
                            tr(ui, "EDM de test · départs disponibles"),
                        );
                        ui.radio_value(
                            &mut self.export_players,
                            ExportPlayers::Empty,
                            tr(ui, "EDM vide · aucun joueur"),
                        );
                    }
                    if let Some(error) = &self.export_error {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                    save = ui.button(tr(ui, "Enregistrer")).clicked();
                });
                if self.saving.is_some() {
                    ui.spinner();
                }
            });
        if save {
            let path = PathBuf::from(path.trim());
            let map = image.map.clone();
            let slots = data.slots.clone();
            let goods = data.goods;
            let players = self.export_players;
            let (sender, receiver) = mpsc::channel();
            let ctx = ctx.clone();
            self.export_error = None;
            match thread::Builder::new().name("export".into()).spawn(move || {
                let _ = sender.send(save_export(&path, &map, &slots, players, goods));
                ctx.request_repaint();
            }) {
                Ok(_) => self.saving = Some(receiver),
                Err(error) => self.export_error = Some(error.to_string()),
            }
        }
        if !visible {
            self.export_path = None;
        }
    }

    fn start(&mut self, ctx: &Context) {
        let request = MapRequest {
            engine: self.engine,
            side: self.side,
            seed: self.seed,
            geography: self.geography,
            departure: self.departure,
            mirror: self.mirror,
            players: self.players[..self.count].to_vec(),
            random_team_count: self.random_team_count,
        };
        let geography = match self.geography {
            Geography::Classic => "Classique",
            Geography::Continental => "Continental",
            Geography::Islands(IslandKind::IndividualSimplex) => "Iles-individuelles",
            Geography::Islands(IslandKind::Teams) => "Iles-par-equipe",
            Geography::Islands(IslandKind::Individual) => "Iles-ondulées",
        };
        let prefix = if self.engine == EngineMode::Upgraded {
            "Amélioré-"
        } else {
            ""
        };
        let name = format!(
            "{prefix}{geography}-{}-{}-{}J",
            self.side, self.seed, self.count
        );
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.export_error = None;
        match thread::Builder::new()
            .name("generation".into())
            .spawn(move || {
                let _ = sender.send(request.generate().map(|map| (name, map)));
                ctx.request_repaint();
            }) {
            Ok(_) => self.pending = Some(receiver),
            Err(error) => self.export_error = Some(error.to_string()),
        }
    }

    pub fn poll(&mut self) -> Option<Result<(String, PlayableMap), String>> {
        let result = match self.pending.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("La génération a été interrompue.".into()),
        };
        self.pending = None;
        Some(result)
    }

    pub fn close_export(&mut self) {
        self.export_path = None;
    }
}

fn field(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.spacing_mut().interact_size.y = 27.0;
        ui.allocate_ui_with_layout(
            egui::vec2(0.0, 16.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.small(label);
            },
        );
        content(ui);
    });
}

fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: &str,
    width: f32,
    value: &mut T,
    options: &[(T, &str)],
    lang: Language,
) -> bool {
    let before = *value;
    let selected = options
        .iter()
        .find(|(option, _)| before == *option)
        .map_or("", |(_, label)| lang.text(label));
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for &(option, label) in options {
                ui.selectable_value(value, option, lang.text(label));
            }
        });
    before != *value
}

fn save_export(
    path: &Path,
    map: &mapgen_edm::Map,
    slots: &[ExportSlot],
    players: ExportPlayers,
    goods: ExportGoods,
) -> Result<PathBuf, String> {
    let format = match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("edm") => ExportFormat::Edm,
        Some("map") => ExportFormat::Map,
        _ => return Err("Indiquer un nom de fichier .edm ou .map.".into()),
    };
    let bytes =
        export::encode(map, slots, format, players, goods).map_err(|error| error.to_string())?;
    let absolute = std::path::absolute(path).map_err(|error| error.to_string())?;
    if let Some(parent) = absolute.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&absolute)
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::AlreadyExists {
                "Ce fichier existe déjà. Choisir un autre nom.".into()
            } else {
                error.to_string()
            }
        })?;
    if let Err(error) = file.write_all(&bytes) {
        drop(file);
        let _ = fs::remove_file(&absolute);
        return Err(error.to_string());
    }
    Ok(absolute)
}

#[cfg(target_os = "windows")]
fn open(path: &Path) -> std::io::Result<()> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            window: *mut c_void,
            verb: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }

    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // The UTF-16 path stays alive for the call. A null verb selects the
    // registered default action, and no shell command line is assembled.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            ptr::null(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    if result > 32 {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "Impossible d’ouvrir cette destination (Windows {result}). Ouvre l’éditeur ou le jeu séparément et sélectionne le fichier exporté."
        )))
    }
}

#[cfg(not(target_os = "windows"))]
fn open(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let command = "open";
    #[cfg(not(target_os = "macos"))]
    let command = "xdg-open";
    let mut child = std::process::Command::new(command).arg(path).spawn()?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
