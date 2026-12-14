use std::sync::{mpsc, Arc};

use eframe::egui::{self, Color32, Context, TextureHandle};
use mapgen_edm::{
    analysis::{ore_family, LocalResource, MINERALS},
    Map,
};

const FILTERS: usize = MINERALS.len() + 3;
type Pending = (usize, mpsc::Receiver<Vec<Color32>>);

#[derive(Default)]
pub struct HeatmapView {
    textures: [Option<TextureHandle>; FILTERS],
    pending: Option<Pending>,
    failed: Option<usize>,
}

impl HeatmapView {
    pub fn controls(ui: &mut egui::Ui, filter: &mut usize) {
        egui::ComboBox::from_id_salt("heatmap filter")
            .selected_text(label(*filter))
            .show_ui(ui, |ui| {
                for index in 0..FILTERS {
                    ui.selectable_value(filter, index, label(index));
                }
            });
    }

    pub fn request(&mut self, ctx: &Context, map: &Arc<Map>, filter: usize) {
        if let Some((index, receive)) = &self.pending {
            match receive.try_recv() {
                Ok(pixels) => {
                    let side = map.side();
                    self.textures[*index] = Some(ctx.load_texture(
                        label(*index),
                        egui::ColorImage {
                            size: [side, side],
                            pixels,
                        },
                        egui::TextureOptions::NEAREST,
                    ));
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.failed = Some(*index);
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => return,
            }
        }
        if self.textures[filter].is_some() || self.failed == Some(filter) {
            return;
        }
        let (send, receive) = mpsc::channel();
        let map = Arc::clone(map);
        let ctx = ctx.clone();
        let worker = std::thread::Builder::new()
            .name("heatmap".into())
            .spawn(move || {
                let _ = send.send(render(&map, filter));
                ctx.request_repaint();
            });
        if worker.is_ok() {
            self.pending = Some((filter, receive));
        } else {
            self.failed = Some(filter);
        }
    }

    pub fn texture(&self, filter: usize) -> Option<&TextureHandle> {
        self.textures[filter].as_ref()
    }

    pub fn status(&self, ui: &mut egui::Ui, filter: usize) {
        if self.failed == Some(filter) {
            ui.label("Calcul du calque interrompu.");
        } else if self.texture(filter).is_none() {
            ui.spinner();
            ui.weak("Calcul du calque…");
        } else {
            ui.weak("Densité faible → forte");
        }
    }
}

fn label(index: usize) -> &'static str {
    match index {
        0 => "Arbres",
        1 => "Pierres de construction",
        2 => "Poissons",
        _ => MINERALS[index - 3],
    }
}

pub(crate) fn render(map: &Map, filter: usize) -> Vec<Color32> {
    let side = map.side();
    let values: Vec<_> = map
        .area()
        .chunks_exact(6)
        .map(|cell| match filter {
            0 => usize::from(matches!(cell[2], 68..=81 | 84)),
            1 => LocalResource::Stones.units(cell),
            2 => LocalResource::Fish.units(cell),
            ore => usize::from(if ore_family(cell[5]) == Some(ore - 3) {
                cell[5] & 15
            } else {
                0
            }),
        } as f32)
        .collect();
    let sigma = (side as f64 / 96.0).max(4.0);
    let radius = (4.0 * sigma + 0.5) as i32;
    let mut weights: Vec<_> = (-radius..=radius)
        .map(|x| (-0.5 * (x as f64 / sigma).powi(2)).exp())
        .collect();
    let sum: f64 = weights.iter().sum();
    for weight in &mut weights {
        *weight /= sum;
    }
    // Same nearest-edge extension and separable Gaussian as the Python viewer.
    let vertical = blur(&values, side, radius, &weights, true);
    let density = blur(&vertical, side, radius, &weights, false);
    let mut positive: Vec<_> = density
        .iter()
        .copied()
        .filter(|&value| value > 0.0)
        .collect();
    positive.sort_unstable_by(f32::total_cmp);
    let hi = if let Some(&max) = positive.last() {
        let rank = (positive.len() - 1) as f64 * 0.99;
        let lo = f64::from(positive[rank.floor() as usize]);
        let upper = f64::from(positive[rank.ceil() as usize]);
        (lo + rank.fract() * (upper - lo))
            .max(f64::from(max) * 0.25)
            .max(1e-6) as f32
    } else {
        1.0
    };
    density
        .into_iter()
        .map(|value| {
            if value <= 0.0 {
                return Color32::from_rgb(25, 28, 32);
            }
            let x = (value / hi).clamp(0.0, 1.0);
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round_ties_even() as u8;
            Color32::from_rgb(
                byte(1.7 * x - 0.45),
                byte((1.8 * x).clamp(0.0, 1.0) * (1.6 - 1.1 * x).clamp(0.0, 1.0)),
                byte(1.25 - 1.5 * x),
            )
        })
        .collect()
}

fn blur(values: &[f32], side: usize, radius: i32, weights: &[f64], vertical: bool) -> Vec<f32> {
    let last = side as i32 - 1;
    let stride = if vertical { side } else { 1 };
    (0..values.len())
        .map(|i| {
            let coordinate = (if vertical { i / side } else { i % side }) as i32;
            let base = i - coordinate as usize * stride;
            (-radius..=radius)
                .zip(weights)
                .map(|(offset, weight)| {
                    let address = base + (coordinate + offset).clamp(0, last) as usize * stride;
                    f64::from(values[address]) * weight
                })
                .sum::<f64>() as f32
        })
        .collect()
}
