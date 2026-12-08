use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{ClassicRelief, InvalidSide};

pub struct ReliefPreview {
    pub seed: u32,
    pub grid: ClassicRelief,
    raw: TextureHandle,
    normalized: TextureHandle,
}

impl ReliefPreview {
    fn new(ctx: &Context, seed: u32, grid: ClassicRelief) -> Self {
        let dimensions = [grid.side(); 2];
        let raw = ctx.load_texture(
            "Hauteur brute",
            ColorImage::from_gray(dimensions, grid.raw()),
            TextureOptions::NEAREST,
        );
        let normalized = ctx.load_texture(
            "Hauteur normalisée",
            ColorImage::from_gray(dimensions, grid.normalized()),
            TextureOptions::NEAREST,
        );
        Self {
            seed,
            grid,
            raw,
            normalized,
        }
    }

    pub fn texture(&self, normalized: bool) -> &TextureHandle {
        if normalized {
            &self.normalized
        } else {
            &self.raw
        }
    }
}

struct Pending {
    seed: u32,
    receiver: Receiver<Result<ClassicRelief, InvalidSide>>,
}

pub struct ReliefView {
    side: usize,
    seed: u32,
    pending: Option<Pending>,
    error: Option<String>,
    pub preview: Option<ReliefPreview>,
    pub normalized: bool,
}

impl Default for ReliefView {
    fn default() -> Self {
        Self {
            side: 768,
            seed: 2026101010,
            pending: None,
            error: None,
            preview: None,
            normalized: true,
        }
    }
}

impl ReliefView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Relief Classique");
        ui.label("Aperçu des hauteurs avant sculpture, relaxation et terrains.");
        ui.separator();
        let working = self.pending.is_some();
        ui.add_enabled_ui(!working, |ui| {
            egui::Grid::new("relief options").show(ui, |ui| {
                ui.label("Taille");
                let label = format!("{} × {}", self.side, self.side);
                egui::ComboBox::from_id_salt("relief side")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for side in (256..=768).step_by(64) {
                            ui.selectable_value(&mut self.side, side, format!("{side} × {side}"));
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
            });
            if ui.button("Calculer le relief").clicked() {
                self.start(ui.ctx());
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
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.normalized, false, "Brut");
                ui.selectable_value(&mut self.normalized, true, "Normalisé");
            });
        });
        if let Some(preview) = &self.preview {
            ui.weak(format!(
                "Aperçu affiché · {} × {} · graine {}",
                preview.grid.side(),
                preview.grid.side(),
                preview.seed
            ));
        }
    }

    fn start(&mut self, ctx: &Context) {
        let side = self.side;
        let seed = self.seed;
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.error = None;
        match thread::Builder::new().name("relief".into()).spawn(move || {
            let _ = sender.send(ClassicRelief::generate(side, seed));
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
            Ok(grid) => grid.map_err(|error| error.to_string()),
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("Calcul du relief interrompu.".to_owned()),
        };
        self.pending = None;
        match result {
            Ok(grid) => {
                let old_side = self.preview.as_ref().map(|preview| preview.grid.side());
                let fit = old_side != Some(grid.side());
                self.preview = Some(ReliefPreview::new(ctx, seed, grid));
                fit
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }
}
