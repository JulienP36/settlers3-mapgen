use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{
    ClassicRelief, ClassifiedTerrain, FinishedRelief, ReliefError, RiverTerrain,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReliefStage {
    Raw,
    Normalized,
    Sculpted,
    Relaxed,
    Terrain,
    Rivers,
}

impl ReliefStage {
    const ALL: [Self; 6] = [
        Self::Raw,
        Self::Normalized,
        Self::Sculpted,
        Self::Relaxed,
        Self::Terrain,
        Self::Rivers,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Raw => "Brut",
            Self::Normalized => "Normalisé",
            Self::Sculpted => "Sculpté",
            Self::Relaxed => "Relaxé",
            Self::Terrain => "Terrains",
            Self::Rivers => "Rivières",
        }
    }

    fn image(
        self,
        grid: &FinishedRelief,
        terrain: &ClassifiedTerrain,
        rivers: &RiverTerrain,
    ) -> ColorImage {
        let dimensions = [grid.initial.side(); 2];
        match self {
            Self::Raw => ColorImage::from_gray(dimensions, grid.initial.raw()),
            Self::Normalized => ColorImage::from_gray(dimensions, grid.initial.normalized()),
            Self::Sculpted => ColorImage::from_gray(dimensions, grid.sculpted()),
            Self::Relaxed => ColorImage::from_gray(dimensions, grid.relaxed()),
            Self::Terrain => ColorImage::from_rgb(dimensions, &terrain.rgb()),
            Self::Rivers => ColorImage::from_rgb(dimensions, &rivers.rgb()),
        }
    }
}

pub struct ReliefPreview {
    pub seed: u32,
    pub grid: FinishedRelief,
    terrain: ClassifiedTerrain,
    rivers: RiverTerrain,
    textures: [TextureHandle; 6],
}

impl ReliefPreview {
    fn new(
        ctx: &Context,
        seed: u32,
        grid: FinishedRelief,
        terrain: ClassifiedTerrain,
        rivers: RiverTerrain,
    ) -> Self {
        let textures = ReliefStage::ALL.map(|stage| {
            ctx.load_texture(
                stage.label(),
                stage.image(&grid, &terrain, &rivers),
                TextureOptions::NEAREST,
            )
        });
        Self {
            seed,
            grid,
            terrain,
            rivers,
            textures,
        }
    }

    pub fn terrain_at(&self, stage: ReliefStage, index: usize) -> u8 {
        if stage == ReliefStage::Rivers {
            self.rivers.ids()[index]
        } else {
            self.terrain.ids()[index]
        }
    }

    pub fn texture(&self, stage: ReliefStage) -> &TextureHandle {
        &self.textures[stage as usize]
    }
}

struct Pending {
    seed: u32,
    receiver: Receiver<Result<(FinishedRelief, ClassifiedTerrain, RiverTerrain), ReliefError>>,
}

pub struct ReliefView {
    side: usize,
    seed: u32,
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
            pending: None,
            error: None,
            preview: None,
            stage: ReliefStage::Rivers,
        }
    }
}

impl ReliefView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Relief Classique");
        ui.label("Relief, terrains et rivières avant les transitions.");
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
            ui.horizontal_wrapped(|ui| {
                for stage in ReliefStage::ALL {
                    ui.selectable_value(&mut self.stage, stage, stage.label());
                }
            });
        });
        if let Some(preview) = &self.preview {
            ui.weak(format!(
                "Aperçu affiché · {} × {} · graine {}",
                preview.grid.initial.side(),
                preview.grid.initial.side(),
                preview.seed
            ));
            ui.weak(format!("Relaxation · {} passes", preview.grid.passes));
        }
    }

    fn start(&mut self, ctx: &Context) {
        let side = self.side;
        let seed = self.seed;
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.error = None;
        match thread::Builder::new().name("relief".into()).spawn(move || {
            let result = ClassicRelief::generate_finished(side, seed).and_then(|grid| {
                let (terrain, rivers) = grid.route_rivers()?;
                Ok((grid, terrain, rivers))
            });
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
            Ok(grid) => grid.map_err(|error| error.to_string()),
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err("Calcul du relief interrompu.".to_owned()),
        };
        self.pending = None;
        match result {
            Ok((grid, terrain, rivers)) => {
                let old_side = self
                    .preview
                    .as_ref()
                    .map(|preview| preview.grid.initial.side());
                let fit = old_side != Some(grid.initial.side());
                self.preview = Some(ReliefPreview::new(ctx, seed, grid, terrain, rivers));
                fit
            }
            Err(error) => {
                self.error = Some(error);
                false
            }
        }
    }
}
