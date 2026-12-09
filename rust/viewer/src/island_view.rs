use std::sync::mpsc::{self, Receiver, TryRecvError};

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{IslandGeometry, IslandKind};

use crate::{relief_view::SIZES_AND_PLAYERS, PLAYER_COLORS};

fn name(kind: IslandKind) -> &'static str {
    match kind {
        IslandKind::Individual => "Îles individuelles",
        IslandKind::Teams => "Îles par équipe",
    }
}

pub struct IslandPreview {
    pub geometry: IslandGeometry,
    pub texture: TextureHandle,
    kind: IslandKind,
    seed: u32,
}

type IslandJob = Result<(IslandGeometry, IslandKind, u32), String>;

pub struct IslandView {
    side: usize,
    seed: u32,
    players: usize,
    kind: IslandKind,
    teams: [u8; 20],
    pending: Option<Receiver<IslandJob>>,
    error: Option<String>,
    pub preview: Option<IslandPreview>,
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
        }
    }
}

impl IslandView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Contours des îles");
        ui.label("Géographie source avant relief et lacs.");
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
            if ui.button("Calculer les contours").clicked() {
                let (side, seed, kind) = (self.side, self.seed, self.kind);
                let teams = self.teams[..self.players].to_vec();
                let (sender, receiver) = mpsc::channel();
                let ctx = ui.ctx().clone();
                match std::thread::Builder::new()
                    .name("island contours".into())
                    .spawn(move || {
                        let result = IslandGeometry::generate(side, seed, kind, &teams)
                            .map(|geometry| (geometry, kind, seed))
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
            Err(TryRecvError::Disconnected) => Err("Calcul des contours interrompu.".into()),
        };
        self.pending = None;
        match result {
            Ok((geometry, kind, seed)) => {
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
                let texture = ctx.load_texture("Island contours", image, TextureOptions::NEAREST);
                self.preview = Some(IslandPreview {
                    geometry,
                    texture,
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
