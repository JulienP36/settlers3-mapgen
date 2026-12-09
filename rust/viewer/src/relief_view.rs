use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{
    select_classic_starts_with_mirror, ClassicRelief, ClassicSlot, FinishedRelief, MirrorMode,
    NativeContent, TerrainStages,
};

pub(crate) const SIZES_AND_PLAYERS: [(usize, usize); 9] = [
    (256, 4),
    (320, 6),
    (384, 8),
    (448, 11),
    (512, 15),
    (576, 19),
    (640, 20),
    (704, 20),
    (768, 20),
];
pub(crate) const NATIONS: [(u8, &str); 5] = [
    (255, "Choisir"),
    (0, "Romains"),
    (1, "Égyptiens"),
    (2, "Asiatiques"),
    (3, "Amazones"),
];

const MIRRORS: [(MirrorMode, &str); 4] = [
    (MirrorMode::None, "Aucun"),
    (MirrorMode::Long, "Axe long"),
    (MirrorMode::Short, "Axe court"),
    (MirrorMode::Both, "Les deux"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Departure {
    Classic,
    Automatic,
    Spacing,
    Fair,
    Teams,
}

impl Departure {
    const ALL: [Self; 5] = [
        Self::Classic,
        Self::Automatic,
        Self::Spacing,
        Self::Fair,
        Self::Teams,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classique",
            Self::Automatic => "Automatique",
            Self::Spacing => "Éloignement",
            Self::Fair => "Équilibré",
            Self::Teams => "Par équipes",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReliefStage {
    Raw,
    Normalized,
    Sculpted,
    Relaxed,
    Terrain,
    Rivers,
    Transitions,
    Surface,
    Content,
}

impl ReliefStage {
    const ALL: [Self; 9] = [
        Self::Raw,
        Self::Normalized,
        Self::Sculpted,
        Self::Relaxed,
        Self::Terrain,
        Self::Rivers,
        Self::Transitions,
        Self::Surface,
        Self::Content,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Raw => "Brut",
            Self::Normalized => "Normalisé",
            Self::Sculpted => "Sculpté",
            Self::Relaxed => "Relaxé",
            Self::Terrain => "Terrains",
            Self::Rivers => "Rivières",
            Self::Transitions => "Transitions",
            Self::Surface => "Surface",
            Self::Content => "Contenu",
        }
    }

    fn image(self, data: &ReliefGrids) -> ColorImage {
        let grid = &data.grid;
        let dimensions = [grid.initial.side(); 2];
        match self {
            Self::Raw => ColorImage::from_gray(dimensions, grid.initial.raw()),
            Self::Normalized => ColorImage::from_gray(dimensions, grid.initial.normalized()),
            Self::Sculpted => ColorImage::from_gray(dimensions, grid.sculpted()),
            Self::Relaxed => ColorImage::from_gray(dimensions, grid.relaxed()),
            Self::Terrain => ColorImage::from_rgb(dimensions, &data.terrain.primary.rgb()),
            Self::Rivers => ColorImage::from_rgb(dimensions, &data.terrain.rivers.rgb()),
            Self::Transitions => ColorImage::from_rgb(dimensions, &data.terrain.transitions.rgb()),
            Self::Surface => ColorImage::from_rgb(dimensions, &data.terrain.surface.rgb()),
            Self::Content => ColorImage::from_rgb(
                dimensions,
                &data.terrain.surface.rgb_with_content(&data.content),
            ),
        }
    }
}

struct ReliefGrids {
    grid: FinishedRelief,
    terrain: TerrainStages,
    content: NativeContent,
    content_counts: (usize, usize, usize),
    departure: Departure,
    starts: Result<Vec<Option<(u32, u32)>>, String>,
}

pub struct ReliefPreview {
    pub seed: u32,
    data: ReliefGrids,
    textures: [TextureHandle; ReliefStage::ALL.len()],
}

impl ReliefPreview {
    fn new(ctx: &Context, seed: u32, data: ReliefGrids) -> Self {
        let textures = ReliefStage::ALL.map(|stage| {
            ctx.load_texture(stage.label(), stage.image(&data), TextureOptions::NEAREST)
        });
        Self {
            seed,
            data,
            textures,
        }
    }

    pub fn grid(&self) -> &FinishedRelief {
        &self.data.grid
    }

    pub fn terrain_at(&self, stage: ReliefStage, index: usize) -> u8 {
        match stage {
            ReliefStage::Rivers => self.data.terrain.rivers.ids()[index],
            ReliefStage::Transitions => self.data.terrain.transitions.ids()[index],
            ReliefStage::Surface | ReliefStage::Content => self.data.terrain.surface.ids()[index],
            _ => self.data.terrain.primary.ids()[index],
        }
    }

    pub fn content(&self) -> &NativeContent {
        &self.data.content
    }

    pub fn starts(&self) -> impl Iterator<Item = (usize, (u32, u32))> + '_ {
        self.data
            .starts
            .iter()
            .flatten()
            .enumerate()
            .filter_map(|(slot, &point)| point.map(|point| (slot, point)))
    }

    pub fn texture(&self, stage: ReliefStage) -> &TextureHandle {
        &self.textures[stage as usize]
    }
}

struct Pending {
    seed: u32,
    receiver: Receiver<Result<ReliefGrids, String>>,
}

pub struct ReliefView {
    side: usize,
    seed: u32,
    players: usize,
    nations: [u8; 20],
    mirror: MirrorMode,
    departure: Departure,
    teams: [u8; 20],
    pending: Option<Pending>,
    error: Option<String>,
    pub preview: Option<ReliefPreview>,
    pub stage: ReliefStage,
}

impl Default for ReliefView {
    fn default() -> Self {
        Self {
            side: 768,
            seed: 2026101010,
            players: 4,
            nations: [255; 20],
            mirror: MirrorMode::None,
            departure: Departure::Classic,
            teams: [0; 20],
            pending: None,
            error: None,
            preview: None,
            stage: ReliefStage::Content,
        }
    }
}

impl ReliefView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Relief Classique");
        ui.label("Du relief brut aux départs natifs.");
        ui.separator();
        let working = self.pending.is_some();
        ui.add_enabled_ui(!working, |ui| {
            egui::Grid::new("relief options").show(ui, |ui| {
                ui.label("Taille");
                let label = format!("{} × {}", self.side, self.side);
                egui::ComboBox::from_id_salt("relief side")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for (side, limit) in SIZES_AND_PLAYERS {
                            if ui
                                .selectable_value(&mut self.side, side, format!("{side} × {side}"))
                                .clicked()
                            {
                                self.players = self.players.min(limit);
                            }
                        }
                    });
                ui.end_row();
                ui.label("Graine");
                ui.add(
                    egui::DragValue::new(&mut self.seed)
                        .range(0..=u32::MAX)
                        .speed(1.0),
                );
                ui.end_row();
                ui.label("Joueurs");
                let limit = SIZES_AND_PLAYERS[(self.side - 256) / 64].1;
                ui.add(egui::DragValue::new(&mut self.players).range(2..=limit));
                ui.end_row();
                ui.label("Miroir");
                egui::ComboBox::from_id_salt("relief mirror")
                    .selected_text(MIRRORS[self.mirror as usize].1)
                    .show_ui(ui, |ui| {
                        for (mode, label) in MIRRORS {
                            ui.selectable_value(&mut self.mirror, mode, label);
                        }
                    });
                ui.end_row();
                ui.label("Départs");
                egui::ComboBox::from_id_salt("relief departure")
                    .selected_text(self.departure.label())
                    .show_ui(ui, |ui| {
                        for mode in Departure::ALL {
                            ui.selectable_value(&mut self.departure, mode, mode.label());
                        }
                    });
                ui.end_row();
            });
            if ui.button("Calculer le relief").clicked() {
                self.start(ui.ctx());
            }
            if self.departure == Departure::Classic {
                ui.collapsing("Civilisations", |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            egui::Grid::new("relief nations").show(ui, |ui| {
                                for (slot, nation) in
                                    self.nations[..self.players].iter_mut().enumerate()
                                {
                                    ui.label(format!("Joueur {}", slot + 1));
                                    let index = if *nation == 255 {
                                        0
                                    } else {
                                        usize::from(*nation) + 1
                                    };
                                    egui::ComboBox::from_id_salt(("relief nation", slot))
                                        .selected_text(NATIONS[index].1)
                                        .show_ui(ui, |ui| {
                                            for (id, name) in NATIONS {
                                                ui.selectable_value(nation, id, name);
                                            }
                                        });
                                    ui.end_row();
                                }
                            });
                        });
                });
            } else if self.departure == Departure::Teams {
                ui.collapsing("Équipes", |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            egui::Grid::new("relief teams").show(ui, |ui| {
                                for (i, team) in self.teams[..self.players].iter_mut().enumerate() {
                                    ui.label(format!("Joueur {}", i + 1));
                                    ui.add(egui::DragValue::new(team).range(0..=20));
                                    ui.end_row();
                                }
                            });
                            ui.weak("0 · Sans équipe");
                        });
                });
            }
        });
        if working {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Calcul du relief…");
            });
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        ui.separator();
        ui.add_enabled_ui(self.preview.is_some(), |ui| {
            ui.horizontal_wrapped(|ui| {
                for stage in ReliefStage::ALL {
                    ui.selectable_value(&mut self.stage, stage, stage.label());
                }
            });
        });
        if let Some(preview) = &self.preview {
            ui.weak(format!(
                "Aperçu affiché · {} × {} · graine {}",
                preview.grid().initial.side(),
                preview.grid().initial.side(),
                preview.seed
            ));
            ui.weak(format!(
                "Miroir · {}   Relaxation · {} passes",
                MIRRORS[preview.grid().mirror as usize].1,
                preview.grid().passes
            ));
            if self.stage == ReliefStage::Content {
                match &preview.data.starts {
                    Ok(positions) => {
                        let found = preview.starts().count();
                        ui.weak(format!(
                            "Départs {} · {found}/{}",
                            preview.data.departure.label(),
                            positions.len()
                        ));
                        if found < positions.len() {
                            let missing = positions
                                .iter()
                                .enumerate()
                                .filter_map(|(slot, p)| p.is_none().then(|| (slot + 1).to_string()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            ui.label(format!("Joueurs sans départ · {missing}"));
                        }
                    }
                    Err(error) => {
                        ui.colored_label(ui.visuals().error_fg_color, error);
                    }
                }
                let (objects, minerals, fish) = preview.data.content_counts;
                ui.weak(format!(
                    "Objets {objects} · cases de minerai {minerals} · cases avec poissons {fish}"
                ));
            }
        }
    }

    fn start(&mut self, ctx: &Context) {
        let side = self.side;
        let seed = self.seed;
        let mirror = self.mirror;
        let departure = self.departure;
        let teams = self.teams[..self.players].to_vec();
        let slots: Vec<_> = self.nations[..self.players]
            .iter()
            .map(|&nation| ClassicSlot { nation, kind: 1 })
            .collect();
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.error = None;
        match thread::Builder::new().name("relief".into()).spawn(move || {
            let result = (|| {
                let grid = ClassicRelief::generate_finished_with_mirror(side, seed, mirror)
                    .map_err(|error| error.to_string())?;
                let mut terrain = grid.terrain_stages().map_err(|error| error.to_string())?;
                let surface = &mut terrain.surface;
                let (content, starts) = match departure {
                    Departure::Fair => {
                        let (content, selection) = surface
                            .finish_content_with_fair_starts(seed, slots.len())
                            .map_err(|error| error.to_string())?;
                        (content, Ok(selection.positions))
                    }
                    Departure::Spacing | Departure::Automatic => {
                        let content = surface.finish_content();
                        let starts = surface
                            .spacing_starts(&content, seed, slots.len())
                            .map(|selection| selection.positions)
                            .map_err(|error| error.to_string());
                        (content, starts)
                    }
                    Departure::Teams => {
                        let content = surface.finish_content();
                        let starts = surface
                            .team_starts(&content, seed, &teams)
                            .map(|selection| selection.positions)
                            .map_err(|error| error.to_string());
                        (content, starts)
                    }
                    Departure::Classic => {
                        let content = surface.finish_content();
                        let starts = surface
                            .start_area(&content)
                            .and_then(|area| {
                                select_classic_starts_with_mirror(area, seed, &slots, 2, mirror)
                            })
                            .map(|selection| selection.positions)
                            .map_err(|error| error.to_string());
                        (content, starts)
                    }
                };
                let content_counts = (
                    content.objects().iter().filter(|&&id| id != 0).count(),
                    content.resources().iter().filter(|&&id| id >= 16).count(),
                    content
                        .resources()
                        .iter()
                        .filter(|&&id| (1..16).contains(&id))
                        .count(),
                );
                Ok(ReliefGrids {
                    grid,
                    terrain,
                    content,
                    content_counts,
                    departure,
                    starts,
                })
            })();
            let _ = sender.send(result);
            ctx.request_repaint();
        }) {
            Ok(_) => self.pending = Some(Pending { seed, receiver }),
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    /// Returns whether the camera needs fitting for a new grid size.
    pub fn poll(&mut self, ctx: &Context) -> bool {
        let Some(pending) = &self.pending else {
            return false;
        };
        let seed = pending.seed;
        let result = match pending.receiver.try_recv() {
            Ok(grid) => grid,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("Calcul du relief interrompu.".to_owned()),
        };
        self.pending = None;
        match result {
            Ok(data) => {
                let old_side = self
                    .preview
                    .as_ref()
                    .map(|preview| preview.grid().initial.side());
                let fit = old_side != Some(data.grid.initial.side());
                self.preview = Some(ReliefPreview::new(ctx, seed, data));
                fit
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }
}
