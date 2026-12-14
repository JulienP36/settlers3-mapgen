use eframe::egui::{self, Color32, RichText};
use mapgen_edm::analysis::{
    local_slope, object_name, ore_family, terrain_name, MapStats, MINERALS,
};

use crate::{
    appearance::tr,
    chart_view,
    mining_view::{ChartView, MapHighlight},
    session::ComparisonSlots,
    Analysis, MapImage,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Diagnostics,
    Statistics,
    Charts,
}

const RESOURCE_OVERLAY_COLORS: [Color32; 5] = [
    Color32::from_rgb(99, 112, 132),
    Color32::from_rgb(211, 135, 67),
    Color32::from_rgb(215, 187, 80),
    Color32::from_rgb(196, 86, 116),
    Color32::from_rgb(155, 159, 93),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Global,
    Height,
    Resources,
    Departures,
    Territories,
    Paths,
    Crops,
    Heatmap,
}

impl Layer {
    pub fn label(self) -> &'static str {
        match self {
            Self::Global => "Vue globale",
            Self::Height => "Altitudes",
            Self::Resources => "Ressources",
            Self::Departures => "Départs valides",
            Self::Territories => "Territoires",
            Self::Paths => "Chemins",
            Self::Crops => "Cultures",
            Self::Heatmap => "Carte thermique",
        }
    }

    pub fn texture(self, map: &mapgen_edm::Map, ctx: &egui::Context) -> egui::TextureHandle {
        let side = map.side();
        let pixels = self.pixels(map);
        ctx.load_texture(
            self.label(),
            egui::ColorImage {
                size: [side, side],
                pixels,
            },
            egui::TextureOptions::NEAREST,
        )
    }

    pub(crate) fn pixels(self, map: &mapgen_edm::Map) -> Vec<Color32> {
        let base = matches!(self, Self::Paths | Self::Crops).then(|| map.global_rgb());
        map.area()
            .chunks_exact(6)
            .enumerate()
            .map(|(index, cell)| {
                let (height, terrain, object, resource) = (cell[0], cell[1], cell[2], cell[5]);
                match self {
                    Self::Height if terrain <= 7 => Color32::from_rgb(28, 62, 102),
                    Self::Height => Color32::from_gray(height),
                    Self::Resources => {
                        if let Some(ore) = ore_family(resource).filter(|_| resource & 15 != 0) {
                            RESOURCE_OVERLAY_COLORS[ore]
                        } else if terrain <= 7 && (1..=15).contains(&resource) {
                            Color32::from_rgb(70, 165, 215)
                        } else if (115..127).contains(&object) {
                            Color32::from_rgb(215, 221, 225)
                        } else if matches!(object, 68..=81 | 84 | 216..=222 | 224..=230) {
                            Color32::from_rgb(92, 175, 109)
                        } else if terrain <= 7 {
                            Color32::from_rgb(22, 38, 58)
                        } else {
                            Color32::from_gray(37)
                        }
                    }
                    Self::Paths if terrain == 28 => Color32::from_rgb(235, 175, 85),
                    Self::Crops if (85..=93).contains(&object) => Color32::from_rgb(235, 205, 75),
                    Self::Crops if (94..=102).contains(&object) => Color32::from_rgb(165, 85, 185),
                    Self::Crops if (103..=110).contains(&object) => Color32::from_rgb(80, 205, 110),
                    Self::Crops if (247..=253).contains(&object) => Color32::from_rgb(205, 118, 24),
                    Self::Paths | Self::Crops => {
                        let factor = if self == Self::Paths { 0.35 } else { 0.28 };
                        let rgb = &base.as_ref().unwrap()[index * 3..][..3];
                        let dim = |v| (v as f32 * factor) as u8;
                        Color32::from_rgb(dim(rgb[0]), dim(rgb[1]), dim(rgb[2]))
                    }
                    Self::Global | Self::Departures | Self::Territories | Self::Heatmap => {
                        unreachable!()
                    }
                }
            })
            .collect()
    }
}

pub fn inspect(ui: &mut egui::Ui, x: usize, y: usize, map: &mapgen_edm::Map, cell: [u8; 6]) {
    let [height, ground, object, claim, access, resource] = cell;
    let quantity = resource & 15;
    let stock = if let Some(i) = ore_family(resource) {
        format!("{} · {quantity}", MINERALS[i])
    } else if resource == 0 {
        "Aucune ressource".into()
    } else if ground <= 7 && resource <= 15 {
        format!("Poissons · {quantity}")
    } else {
        "Ressource hors support ou inconnue".into()
    };
    let owner = if claim == 255 {
        "libre".to_owned()
    } else {
        format!("J{}", usize::from(claim) + 1)
    };
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("Case {x}, {y}"));
        ui.label(format!("Altitude {height}"));
        if let Some(slope) = local_slope(map, x, y) {
            ui.label(format!("Pente max. {slope}"))
                .on_hover_text("Écart d’altitude maximal avec les six cases voisines.");
        }
        ui.label(format!("{} [0x{ground:02X}]", terrain_name(ground)));
        ui.label(format!("{} [0x{object:02X}]", object_name(object)));
        if (115..127).contains(&object) {
            ui.label(format!("{} pierres", 127 - object));
        }
        ui.label(format!("{stock} [0x{resource:02X}]"));
        ui.weak(format!("Territoire {owner} · Accès 0x{access:02X}"));
    });
}

pub fn show(
    ui: &mut egui::Ui,
    image: &MapImage,
    panel: Panel,
    selected_chart: &mut usize,
    mining: &mut ChartView,
    comparison: &ComparisonSlots,
) -> Option<MapHighlight> {
    let stats = match &image.stats {
        Analysis::Ready(stats) => stats,
        Analysis::Failed => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr(ui, "Le calcul de l’analyse a échoué."),
            );
            return None;
        }
        Analysis::Idle | Analysis::Pending(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(tr(ui, "Analyse de la carte…"));
            });
            return None;
        }
    };
    if panel == Panel::Charts {
        return chart_view::show(ui, stats, selected_chart, mining, &image.name, comparison);
    }
    egui::ScrollArea::vertical()
        .id_salt("map analysis scroll")
        .show(ui, |ui| {
            if panel == Panel::Diagnostics {
                diagnostics(ui, image, stats);
            } else {
                statistics(ui, image, stats);
            }
        });
    None
}

fn diagnostics(ui: &mut egui::Ui, image: &MapImage, stats: &MapStats) {
    ui.heading("Diagnostics");
    ui.label(format!("Version du format · {}", image.map.version()));
    ui.separator();
    ui.strong("Contrôles de la carte affichée");
    for &(label, count) in &stats.checks {
        let message = format!("{count} · {label}");
        if count == 0 {
            ui.label(message);
        } else {
            ui.colored_label(ui.visuals().warn_fg_color, message);
        }
    }
    if let Some(data) = &image.generated {
        ui.separator();
        let passed = data.checks.iter().filter(|check| check.passed).count();
        ui.collapsing(
            format!("Génération · {passed}/{}", data.checks.len()),
            |ui| {
                for check in &data.checks {
                    ui.label(if check.passed {
                        RichText::new(format!("✓ {}", check.label))
                    } else {
                        RichText::new(format!("! {}", check.label))
                            .color(ui.visuals().warn_fg_color)
                    });
                }
            },
        );
    }
}

fn statistics(ui: &mut egui::Ui, image: &MapImage, stats: &MapStats) {
    ui.heading(tr(ui, "Statistiques"));
    let side = image.map.side();
    let cells = side * side;
    let water = stats.families[7];
    let pct = |n: usize| 100.0 * n as f64 / cells as f64;
    let stones: usize = (115..127).map(|id| (127 - id) * stats.objects[id]).sum();
    ui.label(format!(
        "{side} × {side} · {cells} cases · {} départs",
        stats.players.len()
    ));
    ui.label(format!(
        "Terre {:.1} % · Eau {:.1} %",
        pct(cells - water),
        pct(water)
    ));
    ui.label(format!(
        "{} îles · {} lacs · {} rivières",
        stats.islands.len(),
        stats.lakes.len(),
        stats.rivers.len()
    ));
    ui.label(format!(
        "Océan {} cases · Lacs {} cases",
        stats.ocean,
        water - stats.ocean
    ));
    ui.label(format!(
        "Poissons {} unités · Pierres {stones} unités",
        stats.fish_stock
    ));
    ui.collapsing("Minerais · gisements et stock", |ui| {
        egui::Grid::new("mineral table")
            .striped(true)
            .show(ui, |ui| {
                for label in ["Minerai", "Cases", "À ciel ouvert", "Sous neige"] {
                    ui.strong(label);
                }
                ui.end_row();
                for (name, entry) in MINERALS.iter().zip(&stats.minerals) {
                    ui.label(*name);
                    ui.monospace(entry.cells.to_string());
                    ui.monospace(entry.open_stock.to_string());
                    ui.monospace(entry.snow_stock.to_string());
                    ui.end_row();
                }
            });
    });
    let count_table = |ui: &mut egui::Ui,
                       title,
                       counters: &[usize; 256],
                       name: fn(u8) -> &'static str,
                       first: usize| {
        ui.collapsing(title, |ui| {
            for (id, &count) in counters
                .iter()
                .enumerate()
                .skip(first)
                .filter(|(_, count)| **count != 0)
            {
                ui.label(format!("0x{id:02X} · {} · {count}", name(id as u8)));
            }
        });
    };
    count_table(
        ui,
        "Identifiants des terrains",
        &stats.terrain,
        terrain_name,
        0,
    );
    count_table(
        ui,
        "Identifiants des objets",
        &stats.objects,
        object_name,
        1,
    );
    ui.collapsing("Départs et voisinage", |ui| {
        for p in &stats.players {
            ui.label(format!(
                "J{} · {}, {} · {} arbres et pousses / {} pierres / {} poissons à 50 HEX",
                p.slot + 1,
                p.position.0,
                p.position.1,
                p.inner.trees,
                p.inner.stone,
                p.inner.fish
            ));
        }
    });
}
