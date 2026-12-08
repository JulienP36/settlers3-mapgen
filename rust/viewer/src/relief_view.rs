use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use eframe::egui::{self, ColorImage, Context, TextureHandle, TextureOptions};
use mapgen_edm::relief::{
    ClassicRelief, FinishedRelief, NativeContent, ReliefError, TerrainStages,
};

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

    pub fn texture(&self, stage: ReliefStage) -> &TextureHandle {
        &self.textures[stage as usize]
    }
}

struct Pending {
    seed: u32,
    receiver: Receiver<Result<ReliefGrids, ReliefError>>,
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
            stage: ReliefStage::Content,
        }
    }
}

impl ReliefView {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Relief Classique");
        ui.label("Du relief brut aux objets et ressources.");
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
                preview.grid().initial.side(),
                preview.grid().initial.side(),
                preview.seed
            ));
            ui.weak(format!("Relaxation · {} passes", preview.grid().passes));
            if self.stage == ReliefStage::Content {
                let counts = &preview.content().counts;
                ui.weak(format!(
                    "Objets {} · cases de minerai {} · cases avec poissons {}",
                    counts.fixed_objects + counts.ranged_objects,
                    counts.mineral_cells.iter().sum::<usize>(),
                    counts.fish_cells
                ));
            }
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
                let mut terrain = grid.terrain_stages()?;
                let content = terrain.surface.finish_content();
                Ok(ReliefGrids {
                    grid,
                    terrain,
                    content,
                })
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
