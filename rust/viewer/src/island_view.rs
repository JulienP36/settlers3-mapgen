use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{IslandGeometry, IslandKind, IslandRelief};

use crate::{relief_view::SIZES_AND_PLAYERS, PLAYER_COLORS};

fn name(kind: IslandKind) -> &'static str {
    match kind {
        IslandKind::Individual => "Îles individuelles",
        IslandKind::Teams => "Îles par équipe",
    }
}

pub struct IslandPreview {
    pub geometry: IslandGeometry,
    contour_texture: TextureHandle,
    relief: Option<(IslandRelief, TextureHandle)>,
    kind: IslandKind,
    seed: u32,
}

impl IslandPreview {
    pub fn texture(&self, show_relief: bool) -> &TextureHandle {
        match (&self.relief, show_relief) {
            (Some((_, texture)), true) => texture,
            _ => &self.contour_texture,
        }
    }

    pub fn describe_cell(&self, index: usize, show_relief: bool) -> String {
        let contour_label = self.geometry.labels()[index];
        if contour_label == 0 {
            return "Eau extérieure".into();
        }
        let Some((relief, _)) = self.relief.as_ref().filter(|_| show_relief) else {
            return format!("Île {contour_label}");
        };
        let height = relief.height[index];
        if relief.labels[index] == 0 {
            format!("Île {contour_label} · lac intérieur")
        } else {
            format!("Île {contour_label} · hauteur {height}")
        }
    }
}

struct IslandResult {
    geometry: IslandGeometry,
    relief: Result<IslandRelief, String>,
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
    pending: Option<Receiver<IslandJob>>,
    error: Option<String>,
    pub preview: Option<IslandPreview>,
    pub show_relief: bool,
}

impl Default for IslandView {
    fn default() -> Self {
        Self {
            side: 768,
            seed: 2026101010,
            players: 6,
            kind: IslandKind::Individual,
            teams: [0; 20],
            pending: None,
            error: None,
            preview: None,
            show_relief: true,
        }
    }
}

impl IslandView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Relief des îles");
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            egui::Grid::new("island parameters").show(ui, |ui| {
                ui.label("Géographie");
                egui::ComboBox::from_id_salt("island kind")
                    .selected_text(name(self.kind))
                    .show_ui(ui, |ui| {
                        for kind in [IslandKind::Individual, IslandKind::Teams] {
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
                let (sender, receiver) = mpsc::channel();
                let ctx = ui.ctx().clone();
                match std::thread::Builder::new()
                    .name("island relief".into())
                    .spawn(move || {
                        let result = IslandGeometry::generate(side, seed, kind, &teams)
                            .map(|geometry| {
                                let relief = IslandRelief::generate(&geometry)
                                    .map_err(|error| error.to_string());
                                IslandResult {
                                    geometry,
                                    relief,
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
                ui.selectable_value(&mut self.show_relief, false, "Contours");
                ui.add_enabled_ui(preview.relief.is_some(), |ui| {
                    ui.selectable_value(&mut self.show_relief, true, "Relief et lacs");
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
            egui::ScrollArea::vertical().show(ui, |ui| {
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
                    if let Some((relief, _)) = &preview.relief {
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
                relief,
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
                let relief = match relief {
                    Ok(relief) => {
                        let image = relief_image(&geometry, &relief);
                        let texture =
                            ctx.load_texture("Island relief", image, TextureOptions::NEAREST);
                        Some((relief, texture))
                    }
                    Err(error) => {
                        self.show_relief = false;
                        self.error = Some(error);
                        None
                    }
                };
                self.preview = Some(IslandPreview {
                    geometry,
                    contour_texture,
                    relief,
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
