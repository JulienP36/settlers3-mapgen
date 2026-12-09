use eframe::egui::{self, Color32, RichText};
use mapgen_edm::analysis::{
    height_percentile, local_slope, object_name, ore_family, terrain_name, MapStats, Stocks,
    FAMILIES, MINERALS, OBJECT_FAMILIES,
};

use crate::{Analysis, MapImage};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Generation,
    Diagnostics,
    Statistics,
    Charts,
}

const CHARTS: [&str; 16] = [
    "Familles de terrain",
    "Stock minier",
    "Pierres de construction",
    "Arbres et pousses",
    "Familles d’objets",
    "Hauteurs terrestres",
    "Agriculture",
    "Distance au joueur le plus proche",
    "Arbres proches",
    "Pierres proches",
    "Poissons proches",
    "Minerais proches",
    "Taille des îles",
    "Taille des massifs",
    "Taille des lacs",
    "Taille des rivières",
];

const COLORS: [Color32; 5] = [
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
}

impl Layer {
    pub fn label(self) -> &'static str {
        match self {
            Self::Global => "Vue globale",
            Self::Height => "Altitudes",
            Self::Resources => "Ressources",
            Self::Departures => "Départs valides",
        }
    }

    pub fn texture(self, map: &mapgen_edm::Map, ctx: &egui::Context) -> egui::TextureHandle {
        let side = map.side();
        let pixels = map
            .area()
            .chunks_exact(6)
            .map(|cell| {
                let (height, terrain, object, resource) = (cell[0], cell[1], cell[2], cell[5]);
                match self {
                    Self::Height if terrain <= 7 => Color32::from_rgb(28, 62, 102),
                    Self::Height => Color32::from_gray(height),
                    Self::Resources => {
                        if let Some(ore) = ore_family(resource).filter(|_| resource & 15 != 0) {
                            COLORS[ore]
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
                    Self::Global | Self::Departures => unreachable!(),
                }
            })
            .collect();
        ctx.load_texture(
            self.label(),
            egui::ColorImage {
                size: [side, side],
                pixels,
            },
            egui::TextureOptions::NEAREST,
        )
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

pub fn show(ui: &mut egui::Ui, image: &MapImage, panel: Panel, selected_chart: &mut usize) {
    let stats = match &image.stats {
        Analysis::Ready(stats) => stats,
        Analysis::Failed => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                "Le calcul de l’analyse a échoué.",
            );
            return;
        }
        Analysis::Idle | Analysis::Pending(_) => {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Analyse de la carte…");
            });
            return;
        }
    };
    egui::ScrollArea::vertical()
        .id_salt("map analysis scroll")
        .show(ui, |ui| match panel {
            Panel::Diagnostics => diagnostics(ui, image, stats),
            Panel::Statistics => statistics(ui, image, stats),
            Panel::Charts => charts(ui, stats, selected_chart),
            Panel::Generation => unreachable!(),
        });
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
    ui.heading("Statistiques");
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

type Bar = (String, Vec<(f64, Color32, &'static str)>);

fn simple(label: impl Into<String>, value: impl Into<f64>, color: Color32) -> Bar {
    (label.into(), vec![(value.into(), color, "")])
}

fn number(label: impl Into<String>, value: usize, color: Color32) -> Bar {
    simple(label, value as f64, color)
}

fn charts(ui: &mut egui::Ui, s: &MapStats, selected: &mut usize) {
    ui.heading("Graphiques");
    egui::ComboBox::from_id_salt("analysis chart choice")
        .selected_text(CHARTS[*selected])
        .show_ui(ui, |ui| {
            for (i, title) in CHARTS.iter().enumerate() {
                ui.selectable_value(selected, i, *title);
            }
        });
    let basic = COLORS[0];
    let mut group = Vec::new();
    let unit = match *selected {
        0 => {
            for (i, &name) in FAMILIES.iter().enumerate() {
                let v = s.families[i];
                if v == 0 {
                    continue;
                }
                let snow = [35, 128, 129]
                    .into_iter()
                    .map(|id| s.terrain[id])
                    .sum::<usize>();
                let bar = match i {
                    0 => (
                        name.to_owned(),
                        vec![
                            (
                                s.terrain[16] as f64,
                                Color32::from_rgb(78, 159, 92),
                                "Herbe verte",
                            ),
                            (
                                (s.terrain[18] + s.terrain[19]) as f64,
                                Color32::from_rgb(123, 191, 107),
                                "Détails",
                            ),
                            (s.terrain[24] as f64, COLORS[2], "Herbe sèche"),
                        ],
                    ),
                    1 => (
                        name.to_owned(),
                        vec![
                            ((v - snow) as f64, basic, "Sans neige"),
                            (snow as f64, Color32::LIGHT_GRAY, "Neige"),
                        ],
                    ),
                    7 => (
                        name.to_owned(),
                        vec![
                            (s.ocean as f64, Color32::from_rgb(41, 104, 174), "Océan"),
                            (
                                (v - s.ocean) as f64,
                                Color32::from_rgb(85, 170, 215),
                                "Lacs",
                            ),
                        ],
                    ),
                    _ => number(name, v, COLORS[i % COLORS.len()]),
                };
                group.push(bar);
            }
            "cases"
        }
        1 => {
            for (i, m) in s.minerals.iter().enumerate() {
                group.push((
                    MINERALS[i].to_owned(),
                    vec![
                        (m.open_stock as f64, COLORS[i], "À ciel ouvert"),
                        (m.snow_stock as f64, Color32::LIGHT_GRAY, "Sous neige"),
                    ],
                ));
            }
            "unités"
        }
        2 => {
            for id in 115..=127 {
                let label = if id == 127 {
                    "Épuisé".into()
                } else {
                    format!("{} unités", 127 - id)
                };
                group.push(number(label, s.objects[id], COLORS[(id - 115) * 4 / 12]));
            }
            "piles"
        }
        3 => {
            for (label, ids) in [
                ("Arbres adultes", OBJECT_FAMILIES[0].1),
                ("Plantations", &[84]),
                ("Pousses stade 2", &[216, 217, 218, 219, 220, 221, 222]),
                ("Pousses stade 1", &[224, 225, 226, 227, 228, 229, 230]),
            ] {
                group.push(number(label, s.count_objects(ids), COLORS[group.len() % 5]));
            }
            "objets"
        }
        4 => {
            for (i, &(label, ids)) in OBJECT_FAMILIES.iter().enumerate() {
                group.push(number(label, s.count_objects(ids), COLORS[i % 5]));
            }
            "objets"
        }
        5 => {
            for (label, p) in [
                ("P10", 10.0),
                ("P25", 25.0),
                ("Médiane", 50.0),
                ("P75", 75.0),
                ("P90", 90.0),
                ("P95", 95.0),
                ("P99", 99.0),
                ("Maximum", 100.0),
            ] {
                group.push(simple(label, height_percentile(&s.heights, p), basic));
            }
            "hauteur"
        }
        6 => {
            for (i, (name, ids)) in [
                ("Blé", 85..94),
                ("Vigne", 94..103),
                ("Riz", 103..111),
                ("Nids d’abeilles", 247..254),
            ]
            .into_iter()
            .enumerate()
            {
                group.push(number(
                    name,
                    ids.map(|id| s.objects[id]).sum(),
                    COLORS[i + 1],
                ));
            }
            "cases"
        }
        7 => {
            for p in &s.players {
                if let Some((dist, other)) = p.nearest {
                    group.push(number(
                        format!("J{} → J{}", p.slot + 1, other + 1),
                        dist,
                        basic,
                    ));
                }
            }
            "HEX entre les bordures"
        }
        8..=10 => {
            let measure: fn(&Stocks) -> usize = match *selected {
                8 => |m| m.trees,
                9 => |m| m.stone,
                _ => |m| m.fish,
            };
            for p in &s.players {
                group.push((
                    format!("J{}", p.slot + 1),
                    vec![
                        (measure(&p.inner) as f64, COLORS[0], "0–50 HEX"),
                        (measure(&p.outer) as f64, COLORS[3], "50–100 HEX"),
                    ],
                ));
            }
            ui.weak("Sombre · 0–50 HEX    Rose · 50–100 HEX");
            if *selected == 8 {
                "arbres et pousses"
            } else {
                "unités"
            }
        }
        11 => {
            for p in &s.players {
                for (radius, ores) in [("0–50", p.inner.ore), ("50–100", p.outer.ore)] {
                    group.push((
                        format!("J{} · {radius} HEX", p.slot + 1),
                        (0..5)
                            .map(|i| (ores[i] as f64, COLORS[i], MINERALS[i]))
                            .collect(),
                    ));
                }
            }
            "unités à ciel ouvert"
        }
        key => {
            let sizes = match key {
                12 => &s.islands,
                13 => &s.mountains,
                14 => &s.lakes,
                _ => &s.rivers,
            };
            for (i, &size) in sizes.iter().take(20).enumerate() {
                group.push(number(format!("#{}", i + 1), size, COLORS[key - 12]));
            }
            if sizes.len() > 20 {
                ui.weak("20 plus grandes composantes");
            }
            "cases"
        }
    };
    if group.is_empty() {
        ui.weak("Aucune donnée pour cette carte.");
        return;
    }
    ui.weak(unit);
    let scale = group
        .iter()
        .map(|(_, v)| v.iter().map(|s| s.0).sum::<f64>())
        .fold(1.0, f64::max);
    for (name, segments) in group {
        let sum: f64 = segments.iter().map(|s| s.0).sum();
        ui.horizontal(|ui| {
            ui.add(
                egui::Label::new(name)
                    .truncate()
                    .sense(egui::Sense::hover()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.monospace(if sum.fract() == 0.0 {
                    format!("{sum:.0}")
                } else {
                    format!("{sum:.1}")
                });
            });
        });
        let (response, painter) =
            ui.allocate_painter(egui::vec2(ui.available_width(), 10.0), egui::Sense::hover());
        painter.rect_filled(response.rect, 2.0, ui.visuals().faint_bg_color);
        let mut left = response.rect.left();
        for &(value, color, _) in &segments {
            if value <= 0.0 {
                continue;
            }
            let right = left + response.rect.width() * (value / scale) as f32;
            painter.rect_filled(
                egui::Rect::from_min_max(
                    egui::pos2(left, response.rect.top()),
                    egui::pos2(right, response.rect.bottom()),
                ),
                0.0,
                color,
            );
            left = right;
        }
        let details = segments
            .iter()
            .filter(|&&(value, _, label)| value != 0.0 && !label.is_empty())
            .map(|&(value, _, label)| format!("{label} · {value:.0} {unit}"))
            .collect::<Vec<_>>()
            .join("\n");
        if !details.is_empty() {
            response.on_hover_text(details);
        }
        ui.add_space(4.0);
    }
}
