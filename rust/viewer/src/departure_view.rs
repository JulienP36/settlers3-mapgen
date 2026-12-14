use std::{
    collections::HashMap,
    sync::{mpsc, Arc},
};

use eframe::egui::{self, Color32, Context, TextureHandle};
use mapgen_edm::{
    relief::{Admission, DepartureContext, DepartureMask, DepartureNation},
    Map,
};

const GREEN: Color32 = Color32::from_rgb(50, 255, 100);
const YELLOW: Color32 = Color32::from_rgb(255, 210, 45);

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Filter {
    nation: DepartureNation,
    context: DepartureContext,
}

impl Filter {
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        use DepartureNation::*;
        let nations = [
            (All, "Toutes les civilisations"),
            (Roman, "Romains"),
            (Egyptian, "Égyptiens"),
            (Asian, "Chinois"),
            (Amazon, "Amazones"),
        ];
        let label = nations
            .iter()
            .find(|(nation, _)| *nation == self.nation)
            .unwrap()
            .1;
        egui::ComboBox::from_id_salt("departure nation")
            .selected_text(label)
            .show_ui(ui, |ui| {
                for (value, label) in nations {
                    ui.selectable_value(&mut self.nation, value, label);
                }
            });
        ui.selectable_value(&mut self.context, DepartureContext::Terrain, "Terrain seul");
        ui.selectable_value(
            &mut self.context,
            DepartureContext::Current,
            "Avec les objets",
        );
    }
}

struct Preview {
    mask: DepartureMask,
    image: egui::ColorImage,
    counts: [usize; 4],
}

impl Preview {
    fn build(map: &Map, filter: Filter) -> Result<Self, String> {
        let mask = DepartureMask::from_map(map, filter.nation, filter.context)
            .map_err(|error| error.to_string())?;
        let mut counts = [0; 4];
        let pixels = mask
            .cells
            .iter()
            .zip(map.global_rgb().chunks_exact(3))
            .map(|(&cell, rgb)| {
                counts[cell as usize] += 1;
                match cell {
                    Admission::Both | Admission::Editor => GREEN,
                    Admission::Game if mask.editor_available => YELLOW,
                    _ => Color32::from_rgb(rgb[0] / 3, rgb[1] / 3, rgb[2] / 3),
                }
            })
            .collect();
        let image = egui::ColorImage {
            size: [map.side(), map.side()],
            pixels,
        };
        Ok(Self {
            mask,
            image,
            counts,
        })
    }
}

pub(crate) fn pixels(map: &Map, filter: Filter) -> Result<Vec<Color32>, String> {
    Ok(Preview::build(map, filter)?.image.pixels)
}

struct Ready {
    mask: DepartureMask,
    texture: TextureHandle,
    counts: [usize; 4],
}

type Pending = (Filter, mpsc::Receiver<Result<Preview, String>>);

#[derive(Default)]
pub struct DepartureView {
    cached: HashMap<Filter, Result<Ready, String>>,
    pending: Option<Pending>,
}

impl DepartureView {
    pub fn request(&mut self, ctx: &Context, map: &Arc<Map>, filter: Filter) {
        if let Some((key, rx)) = &self.pending {
            let result = match rx.try_recv() {
                Ok(result) => result,
                Err(mpsc::TryRecvError::Disconnected) => Err("Échec du calcul des départs.".into()),
                Err(mpsc::TryRecvError::Empty) => return,
            };
            let ready = result.map(|preview| Ready {
                mask: preview.mask,
                counts: preview.counts,
                texture: ctx.load_texture(
                    "Départs valides",
                    preview.image,
                    egui::TextureOptions::NEAREST,
                ),
            });
            self.cached.insert(*key, ready);
            self.pending = None;
        }
        if self.cached.contains_key(&filter) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let map = Arc::clone(map);
        let ctx = ctx.clone();
        let worker = std::thread::Builder::new()
            .name("departure mask".into())
            .spawn(move || {
                let _ = tx.send(Preview::build(&map, filter));
                ctx.request_repaint();
            });
        match worker {
            Ok(_) => self.pending = Some((filter, rx)),
            Err(error) => {
                self.cached.insert(filter, Err(error.to_string()));
            }
        }
    }

    pub fn texture(&self, filter: Filter) -> Option<&TextureHandle> {
        self.cached
            .get(&filter)?
            .as_ref()
            .ok()
            .map(|ready| &ready.texture)
    }

    pub fn legend(&self, ui: &mut egui::Ui, filter: Filter) {
        match self.cached.get(&filter) {
            Some(Ok(ready)) if ready.mask.editor_available => {
                let [_, editor, game, both] = ready.counts;
                ui.colored_label(GREEN, format!("Éditeur · {}", editor + both));
                ui.colored_label(YELLOW, format!("Jeu seul · {game}"));
                ui.weak(format!(
                    "{editor} emplacements verts refusés à la position exacte en jeu"
                ));
            }
            Some(Ok(ready)) => {
                ui.label(format!(
                    "Jeu · {} positions exactes",
                    ready.counts[Admission::Game as usize]
                ));
                ui.weak("Éditeur indisponible pour les objets de cette carte.");
            }
            Some(Err(error)) => {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            None => {
                ui.spinner();
                ui.label("Calcul des départs valides…");
            }
        }
    }

    pub fn inspect(&self, ui: &mut egui::Ui, filter: Filter, side: usize, x: usize, y: usize) {
        if let Some(Ok(ready)) = self.cached.get(&filter) {
            let label = match (ready.mask.cells[y * side + x], ready.mask.editor_available) {
                (Admission::Both, _) => "Éditeur et jeu · position exacte admissible",
                (Admission::Editor, _) => {
                    "Éditeur accepté · jeu : position exacte refusée, recherche voisine possible"
                }
                (Admission::Game, true) => "Jeu accepté · éditeur refusé",
                (Admission::Game, false) => "Jeu accepté · éditeur indisponible",
                (Admission::Neither, true) => "Éditeur et jeu · position exacte refusée",
                (Admission::Neither, false) => "Jeu refusé · éditeur indisponible",
            };
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("Case {x}, {y}"));
                ui.label(label).on_hover_text(
                    "Contrôle local. L’espacement entre joueurs est évalué séparément.",
                );
            });
        }
    }
}
