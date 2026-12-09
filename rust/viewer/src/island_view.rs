use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{IslandContent, IslandGeometry, IslandKind, IslandRelief, IslandTerrain};

use crate::{
    relief_view::{NATIONS, SIZES_AND_PLAYERS},
    PLAYER_COLORS,
};

fn name(kind: IslandKind) -> &'static str {
    match kind {
        IslandKind::Individual => "Îles individuelles — relief ondulé",
        IslandKind::IndividualSimplex => "Îles individuelles",
        IslandKind::Teams => "Îles par équipe",
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IslandStage {
    Contours,
    Relief,
    Terrain,
    Content,
}

impl IslandStage {
    pub fn shows_starts(self) -> bool {
        matches!(self, Self::Terrain | Self::Content)
    }
}

struct IslandLayers {
    grid: IslandTerrain,
    relief: TextureHandle,
    terrain: TextureHandle,
    content: Option<(IslandContent, TextureHandle)>,
}

pub struct IslandPreview {
    pub geometry: IslandGeometry,
    contour_texture: TextureHandle,
    layers: Option<IslandLayers>,
    kind: IslandKind,
    seed: u32,
}

impl IslandPreview {
    pub fn texture(&self, stage: IslandStage) -> &TextureHandle {
        match (&self.layers, stage) {
            (Some(layers), IslandStage::Relief) => &layers.relief,
            (Some(layers), IslandStage::Terrain) => &layers.terrain,
            (Some(layers), IslandStage::Content) => layers
                .content
                .as_ref()
                .map_or(&layers.terrain, |(_, texture)| texture),
            _ => &self.contour_texture,
        }
    }

    pub fn starts(&self) -> impl Iterator<Item = (usize, (u32, u32))> + '_ {
        self.layers.iter().flat_map(|layers| {
            layers
                .grid
                .starts
                .players
                .positions
                .iter()
                .enumerate()
                .filter_map(|(slot, &point)| point.map(|point| (slot, point)))
        })
    }

    pub fn describe_cell(&self, index: usize, stage: IslandStage) -> String {
        let contour_label = self.geometry.labels()[index];
        let geographic_label = if contour_label == 0 {
            "Eau extérieure".into()
        } else {
            format!("Île {contour_label}")
        };
        let Some(layers) = self
            .layers
            .as_ref()
            .filter(|_| stage != IslandStage::Contours)
        else {
            return geographic_label;
        };
        let relief = &layers.grid.relief;
        if stage.shows_starts() {
            let final_area = layers
                .content
                .as_ref()
                .map(|(content, _)| &content.area)
                .filter(|_| stage == IslandStage::Content);
            let terrain =
                final_area.map_or(layers.grid.transitions.ids()[index], |a| a.terrain()[index]);
            let label = if (0x60..=0x63).contains(&terrain) {
                "Rivière".into()
            } else if (0x30..=0x31).contains(&terrain) {
                "Rivage".into()
            } else if terrain <= 7 && contour_label != 0 {
                format!("Île {contour_label} · eau")
            } else {
                geographic_label
            };
            let height = final_area.map_or(relief.height[index], |a| a.height()[index]);
            return if let Some(area) = final_area {
                let object = area.objects()[index];
                let resource = area.resources()[index];
                format!("{label} · terrain 0x{terrain:02X} · hauteur {height} · objet 0x{object:02X} · ressource 0x{resource:02X}")
            } else {
                format!("{label} · terrain 0x{terrain:02X} · hauteur {height}")
            };
        }
        if contour_label != 0 && relief.labels[index] == 0 {
            format!("Île {contour_label} · lac intérieur")
        } else if contour_label == 0 {
            geographic_label
        } else {
            format!("{geographic_label} · hauteur {}", relief.height[index])
        }
    }
}

struct IslandResult {
    geometry: IslandGeometry,
    layers: Result<(IslandTerrain, Result<IslandContent, String>), String>,
    kind: IslandKind,
    seed: u32,
}

type IslandJob = Result<IslandResult, String>;

pub struct IslandView {
    side: usize,
    seed: u32,
    players: usize,
    kind: IslandKind,
    teams: [u8; 20],
    nations: [u8; 20],
    pending: Option<Receiver<IslandJob>>,
    error: Option<String>,
    pub preview: Option<IslandPreview>,
    pub stage: IslandStage,
}

impl Default for IslandView {
    fn default() -> Self {
        Self {
            side: 768,
            seed: 2026101010,
            players: 6,
            kind: IslandKind::IndividualSimplex,
            teams: [0; 20],
            nations: [255; 20],
            pending: None,
            error: None,
            preview: None,
            stage: IslandStage::Content,
        }
    }
}

impl IslandView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Génération des îles");
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            egui::Grid::new("island parameters").show(ui, |ui| {
                ui.label("Géographie");
                egui::ComboBox::from_id_salt("island kind")
                    .selected_text(name(self.kind))
                    .show_ui(ui, |ui| {
                        for kind in [
                            IslandKind::IndividualSimplex,
                            IslandKind::Teams,
                            IslandKind::Individual,
                        ] {
                            ui.selectable_value(&mut self.kind, kind, name(kind));
                        }
                    });
                ui.end_row();
                ui.label("Taille");
                egui::ComboBox::from_id_salt("island size")
                    .selected_text(self.side.to_string())
                    .show_ui(ui, |ui| {
                        for (side, players) in SIZES_AND_PLAYERS {
                            if ui
                                .selectable_value(&mut self.side, side, side.to_string())
                                .clicked()
                            {
                                self.players = self.players.min(players);
                            }
                        }
                    });
                ui.end_row();
                ui.label("Graine");
                ui.add(egui::DragValue::new(&mut self.seed).range(0..=u32::MAX));
                ui.end_row();
                ui.label("Joueurs");
                let limit = SIZES_AND_PLAYERS[(self.side - 256) / 64].1;
                ui.add(egui::DragValue::new(&mut self.players).range(2..=limit));
                ui.end_row();
            });
            if self.kind == IslandKind::Teams {
                ui.collapsing("Équipes", |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(130.0)
                        .show(ui, |ui| {
                            egui::Grid::new("island teams").show(ui, |ui| {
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
            if ui.button("Calculer les îles").clicked() {
                let (side, seed, kind) = (self.side, self.seed, self.kind);
                let teams = self.teams[..self.players].to_vec();
                let nations = self.nations[..self.players].to_vec();
                let (sender, receiver) = mpsc::channel();
                let ctx = ui.ctx().clone();
                match std::thread::Builder::new()
                    .name("island relief".into())
                    .spawn(move || {
                        let result = IslandGeometry::generate(side, seed, kind, &teams)
                            .map(|geometry| {
                                let layers = IslandTerrain::generate(&geometry)
                                    .map(|grid| {
                                        let content = grid
                                            .finish_content(&nations)
                                            .map_err(|error| error.to_string());
                                        (grid, content)
                                    })
                                    .map_err(|error| error.to_string());
                                IslandResult {
                                    geometry,
                                    layers,
                                    kind,
                                    seed,
                                }
                            })
                            .map_err(|error| error.to_string());
                        let _ = sender.send(result);
                        ctx.request_repaint();
                    }) {
                    Ok(_) => {
                        self.error = None;
                        self.pending = Some(receiver);
                    }
                    Err(error) => self.error = Some(error.to_string()),
                }
            }
            ui.collapsing("Civilisations", |ui| {
                egui::ScrollArea::vertical()
                    .max_height(155.0)
                    .show(ui, |ui| {
                        egui::Grid::new("island nations").show(ui, |ui| {
                            for (slot, nation) in
                                self.nations[..self.players].iter_mut().enumerate()
                            {
                                ui.label(format!("Joueur {}", slot + 1));
                                let index = if *nation == 255 {
                                    0
                                } else {
                                    usize::from(*nation) + 1
                                };
                                egui::ComboBox::from_id_salt(("island nation", slot))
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
        });
        if self.pending.is_some() {
            ui.spinner();
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some(preview) = &self.preview {
            let g = &preview.geometry;
            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.stage, IslandStage::Contours, "Contours");
                ui.add_enabled_ui(preview.layers.is_some(), |ui| {
                    ui.selectable_value(&mut self.stage, IslandStage::Relief, "Relief et lacs");
                    ui.selectable_value(&mut self.stage, IslandStage::Terrain, "Terrain");
                    ui.add_enabled_ui(
                        preview.layers.as_ref().is_some_and(|p| p.content.is_some()),
                        |ui| {
                            ui.selectable_value(&mut self.stage, IslandStage::Content, "Contenu");
                        },
                    );
                });
            });
            ui.weak(format!(
                "{} · {} × {} · graine {}",
                name(preview.kind),
                g.side(),
                g.side(),
                preview.seed
            ));
            ui.label(format!(
                "{} îles · chenaux {} cases",
                g.contour_sizes.len(),
                g.channel
            ));
            if let Some(layers) = &preview.layers {
                let placed = preview.starts().count();
                ui.label(format!("{placed}/{} départs", g.player_labels.len()));
                let missing: Vec<_> = layers
                    .grid
                    .starts
                    .players
                    .positions
                    .iter()
                    .enumerate()
                    .filter(|(_, position)| position.is_none())
                    .map(|(slot, _)| format!("J{}", slot + 1))
                    .collect();
                if !missing.is_empty() {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!("Sans départ · {}", missing.join(", ")),
                    );
                }
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.stage == IslandStage::Content {
                    if let Some((content, _)) = preview
                        .layers
                        .as_ref()
                        .and_then(|layer| layer.content.as_ref())
                    {
                        let counts = &content.content.counts;
                        let deposits: usize = counts.mineral_cells.iter().sum();
                        let swamps = content
                            .swamp_cells_by_slot
                            .iter()
                            .filter(|&&count| count > 0)
                            .count();
                        ui.weak(format!(
                            "{deposits} cases de minerai · {} cases de poisson",
                            counts.fish_cells
                        ));
                        ui.weak(format!("{swamps} départs avec mini-marais"));
                        let passed = content.checks.iter().filter(|check| check.passed).count();
                        ui.collapsing(
                            format!("{passed}/{} contrôles", content.checks.len()),
                            |ui| {
                                for check in &content.checks {
                                    if check.passed {
                                        ui.label(check.label);
                                    } else {
                                        ui.colored_label(ui.visuals().warn_fg_color, check.label);
                                    }
                                }
                            },
                        );
                    }
                }
                for (i, (&cells, profile)) in g.contour_sizes.iter().zip(&g.calibration).enumerate()
                {
                    let slots = g
                        .player_labels
                        .iter()
                        .enumerate()
                        .filter(|&(_, &label)| usize::from(label) == i + 1)
                        .map(|(slot, _)| (slot + 1).to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    let (r, g, b) = PLAYER_COLORS[i];
                    ui.colored_label(
                        egui::Color32::from_rgb(r, g, b),
                        format!("Île {} · {cells} cases · J {slots}", i + 1),
                    );
                    if let Some(layers) = &preview.layers {
                        let relief = &layers.grid.relief;
                        let lakes = relief.lake_counts[i];
                        let lake_cells = relief.lake_cells[i];
                        if lakes != 0 {
                            ui.weak(format!("{lakes} lac(s) · {lake_cells} cases d’eau"));
                        }
                    }
                    ui.weak(format!(
                        "Amplitude {} % · montagne {} · neige {}",
                        profile.amplitude_percent, profile.mountain, profile.snow
                    ));
                }
            });
        }
    }

    pub fn poll(&mut self, ctx: &Context) -> bool {
        let Some(pending) = &self.pending else {
            return false;
        };
        let result = match pending.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("Calcul du relief interrompu.".into()),
        };
        self.pending = None;
        match result {
            Ok(IslandResult {
                geometry,
                layers,
                kind,
                seed,
            }) => {
                let side = geometry.side();
                let rgb: Vec<_> = geometry
                    .labels()
                    .iter()
                    .flat_map(|&id| {
                        let (r, g, b) = if id == 0 {
                            (17, 69, 143)
                        } else {
                            PLAYER_COLORS[usize::from(id - 1)]
                        };
                        [r, g, b]
                    })
                    .collect();
                let image = ColorImage::from_rgb([side, side], &rgb);
                let reset = self
                    .preview
                    .as_ref()
                    .is_none_or(|p| p.geometry.side() != side);
                let contour_texture =
                    ctx.load_texture("Island contours", image, TextureOptions::NEAREST);
                let layers = match layers {
                    Ok((grid, content)) => {
                        let relief = ctx.load_texture(
                            "Island relief",
                            relief_image(&geometry, &grid.relief),
                            TextureOptions::NEAREST,
                        );
                        let terrain = ctx.load_texture(
                            "Island terrain",
                            ColorImage::from_rgb([side, side], &grid.transitions.rgb()),
                            TextureOptions::NEAREST,
                        );
                        let content = match content {
                            Ok(content) => {
                                let texture = ctx.load_texture(
                                    "Island content",
                                    ColorImage::from_rgb([side, side], &content.rgb()),
                                    TextureOptions::NEAREST,
                                );
                                Some((content, texture))
                            }
                            Err(error) => {
                                if self.stage == IslandStage::Content {
                                    self.stage = IslandStage::Terrain;
                                }
                                self.error = Some(error);
                                None
                            }
                        };
                        Some(IslandLayers {
                            grid,
                            relief,
                            terrain,
                            content,
                        })
                    }
                    Err(error) => {
                        self.stage = IslandStage::Contours;
                        self.error = Some(error);
                        None
                    }
                };
                self.preview = Some(IslandPreview {
                    geometry,
                    contour_texture,
                    layers,
                    kind,
                    seed,
                });
                reset
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }
}

fn relief_image(geometry: &IslandGeometry, relief: &IslandRelief) -> ColorImage {
    let side = geometry.side();
    let rgb: Vec<_> = relief
        .labels
        .iter()
        .enumerate()
        .flat_map(|(i, &id)| {
            let h = relief.height[i];
            if id == 0 {
                return if geometry.labels()[i] == 0 {
                    [17, 69, 143]
                } else {
                    [33, 117, 184]
                };
            }
            let calibration = geometry.calibration[usize::from(id - 1)];
            if h >= calibration.snow {
                [231, 235, 238]
            } else if h >= calibration.mountain {
                let grey = 110 + (h - calibration.mountain) / 2;
                [grey, grey, grey.saturating_sub(6)]
            } else {
                let shade = h / 4;
                [43 + shade, 100 + shade, 51 + shade / 2]
            }
        })
        .collect();
    ColorImage::from_rgb([side, side], &rgb)
}
