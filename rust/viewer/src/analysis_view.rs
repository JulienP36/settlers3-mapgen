use eframe::egui::{self, Color32, RichText};
use mapgen_edm::analysis::{
    height_percentile, local_slope, object_name, ore_family, terrain_name, ComponentSelection,
    LocalResource, MapStats, Stocks, FAMILIES, MINERALS, OBJECT_FAMILIES,
};

use crate::{
    appearance::tr,
    mining_view::{format_number, ChartView, MapHighlight, MapScope},
    Analysis, MapImage,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Panel {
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
        let base = matches!(self, Self::Paths | Self::Crops).then(|| map.global_rgb());
        let pixels = map
            .area()
            .chunks_exact(6)
            .enumerate()
            .map(|(index, cell)| {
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

pub fn show(
    ui: &mut egui::Ui,
    image: &MapImage,
    panel: Panel,
    selected_chart: &mut usize,
    mining: &mut ChartView,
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
    egui::ScrollArea::vertical()
        .id_salt("map analysis scroll")
        .show(ui, |ui| {
            match panel {
                Panel::Diagnostics => diagnostics(ui, image, stats),
                Panel::Statistics => statistics(ui, image, stats),
                Panel::Charts => return charts(ui, stats, selected_chart, mining, &image.name),
            }
            None
        })
        .inner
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

struct Bar {
    label: String,
    segments: Vec<(f64, Color32, &'static str)>,
    focus: Vec<Option<MapScope>>,
}

impl Bar {
    fn new(label: String, segments: Vec<(f64, Color32, &'static str)>) -> Self {
        Self {
            label,
            segments,
            focus: Vec::new(),
        }
    }

    fn with_focus(mut self, focus: Vec<Option<MapScope>>) -> Self {
        self.focus = focus;
        self
    }

    fn sum(&self) -> f64 {
        self.segments.iter().map(|segment| segment.0).sum()
    }
}

fn simple(label: impl Into<String>, value: impl Into<f64>, color: Color32) -> Bar {
    Bar::new(label.into(), vec![(value.into(), color, "")])
}

fn number(label: impl Into<String>, value: usize, color: Color32) -> Bar {
    simple(label, value as f64, color)
}

fn charts(
    ui: &mut egui::Ui,
    s: &MapStats,
    selected: &mut usize,
    mining: &mut ChartView,
    name: &str,
) -> Option<MapHighlight> {
    ui.heading(tr(ui, "Graphiques"));
    egui::ComboBox::from_id_salt("analysis chart choice")
        .selected_text(tr(ui, CHARTS[*selected]))
        .show_ui(ui, |ui| {
            for (i, title) in CHARTS.iter().enumerate() {
                ui.selectable_value(selected, i, tr(ui, title));
            }
        });
    if *selected == 1 {
        return mining.show_minerals(ui, s, name);
    }
    let basic = COLORS[0];
    let mut group = Vec::new();
    let mut note = None;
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
                    _ => (
                        name.to_owned(),
                        vec![(v as f64, COLORS[i % COLORS.len()], "")],
                    ),
                };
                group.push(Bar::new(bar.0, bar.1).with_focus(terrain_focus(i)));
            }
            "cases"
        }
        2 => {
            for id in 115..=127 {
                let label = if id == 127 {
                    "Épuisé".into()
                } else {
                    format!("{} unités", 127 - id)
                };
                group.push(
                    number(label, s.objects[id], COLORS[(id - 115) * 4 / 12])
                        .with_focus(vec![Some(MapScope::ObjectRange(id as u8, id as u8))]),
                );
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
                group.push(
                    number(label, s.count_objects(ids), COLORS[group.len() % 5])
                        .with_focus(vec![Some(MapScope::Objects(ids))]),
                );
            }
            "objets"
        }
        4 => {
            for (i, &(label, ids)) in OBJECT_FAMILIES.iter().enumerate() {
                group.push(
                    number(label, s.count_objects(ids), COLORS[i % 5])
                        .with_focus(vec![Some(MapScope::Objects(ids))]),
                );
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
                let value = height_percentile(&s.heights, p);
                let upper = p == 100.0;
                let scope = MapScope::Height {
                    threshold: value.floor() as u8,
                    upper,
                };
                group.push(simple(label, value, basic).with_focus(vec![Some(scope)]));
            }
            note = Some("Sur la carte : altitude inférieure ou égale au percentile. Maximum : altitude maximale.");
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
                let scope = MapScope::ObjectRange(ids.start as u8, (ids.end - 1) as u8);
                group.push(
                    number(name, ids.map(|id| s.objects[id]).sum(), COLORS[i + 1])
                        .with_focus(vec![Some(scope)]),
                );
            }
            "cases"
        }
        7 => {
            for p in &s.players {
                if let Some((dist, other)) = p.nearest {
                    let scope = s
                        .players
                        .iter()
                        .find(|other_player| other_player.slot == other)
                        .map(|other_player| MapScope::Starts(p.position, other_player.position));
                    group.push(
                        number(format!("J{} → J{}", p.slot + 1, other + 1), dist, basic)
                            .with_focus(vec![scope]),
                    );
                }
            }
            "HEX entre les bordures"
        }
        8..=10 => {
            let (measure, resource): (fn(&Stocks) -> usize, LocalResource) = match *selected {
                8 => (|m| m.trees, LocalResource::Trees),
                9 => (|m| m.stone, LocalResource::Stones),
                _ => (|m| m.fish, LocalResource::Fish),
            };
            for p in &s.players {
                group.push(
                    Bar::new(
                        format!("J{}", p.slot + 1),
                        vec![
                            (measure(&p.inner) as f64, COLORS[0], "0–50 HEX"),
                            (measure(&p.outer) as f64, COLORS[3], "51–100 HEX"),
                        ],
                    )
                    .with_focus(
                        [true, false]
                            .into_iter()
                            .map(|inner| {
                                Some(MapScope::Nearby {
                                    position: p.position,
                                    inner,
                                    resource,
                                })
                            })
                            .collect(),
                    ),
                );
            }
            if *selected == 8 {
                "arbres et pousses"
            } else {
                "unités"
            }
        }
        11 => {
            for p in &s.players {
                for (inner, radius, ores) in
                    [(true, "0–50", p.inner.ore), (false, "51–100", p.outer.ore)]
                {
                    group.push(
                        Bar::new(
                            format!("J{} · {radius} HEX", p.slot + 1),
                            (0..5)
                                .map(|i| (ores[i] as f64, COLORS[i], MINERALS[i]))
                                .collect(),
                        )
                        .with_focus(
                            (0..5)
                                .map(|i| {
                                    Some(MapScope::Nearby {
                                        position: p.position,
                                        inner,
                                        resource: LocalResource::Ore(i),
                                    })
                                })
                                .collect(),
                        ),
                    );
                }
            }
            "unités à ciel ouvert"
        }
        key => {
            let (sizes, scope, label): (_, fn(usize) -> ComponentSelection, _) = match key {
                12 => (&s.islands, ComponentSelection::Island, "Île"),
                13 => (&s.mountains, ComponentSelection::Mountain, "Massif"),
                14 => (&s.lakes, ComponentSelection::Lake, "Lac"),
                _ => (&s.rivers, ComponentSelection::River, "Rivière"),
            };
            for (i, &size) in sizes.iter().take(20).enumerate() {
                group.push(
                    number(format!("{label} {}", i + 1), size, COLORS[key - 12])
                        .with_focus(vec![Some(MapScope::Component(scope(i)))]),
                );
            }
            if sizes.len() > 20 {
                note = Some("20 plus grandes composantes");
            }
            "cases"
        }
    };
    if group.is_empty() {
        ui.weak(tr(ui, "Aucune donnée pour cette carte."));
        return None;
    }
    let linked = group
        .iter()
        .any(|bar| bar.focus.iter().any(Option::is_some));
    let export = mining.controls(ui, linked);
    let figure = ui.scope(|ui| {
        ui.heading(tr(ui, CHARTS[*selected]));
        ui.weak(unit);
        if let Some(note) = note {
            ui.weak(note);
        }
        horizontal_chart(ui, &group, unit)
    });
    let (active, description) = figure.inner;
    ui.label(description.unwrap_or_else(|| "Survole une barre pour lire sa valeur.".to_owned()));
    mining.finish(
        ui,
        export,
        figure.response.rect,
        name,
        CHARTS[*selected],
        active,
    )
}

fn terrain_focus(family: usize) -> Vec<Option<MapScope>> {
    match family {
        0 => vec![
            Some(MapScope::Terrain(&[16])),
            Some(MapScope::Terrain(&[18, 19])),
            Some(MapScope::Terrain(&[24])),
        ],
        1 => vec![
            Some(MapScope::Terrain(&[17, 32, 33, 34])),
            Some(MapScope::Terrain(&[35, 128, 129])),
        ],
        7 => vec![
            Some(MapScope::Component(ComponentSelection::Ocean)),
            Some(MapScope::Component(ComponentSelection::AllLakes)),
        ],
        _ => vec![Some(MapScope::TerrainFamily(family))],
    }
}

fn display_value(value: f64) -> String {
    if value.fract() == 0.0 {
        format_number(value as usize)
    } else {
        format!("{value:.2}")
            .trim_end_matches('0')
            .replace('.', ",")
    }
}

fn axis_step(max: f64) -> f64 {
    let fraction = (max / 4.0).max(0.25);
    let magnitude = 10_f64.powf(fraction.log10().floor());
    let ratio = fraction / magnitude;
    [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .find(|step| *step >= ratio)
        .unwrap_or(10.0)
        * magnitude
}

fn horizontal_chart(
    ui: &mut egui::Ui,
    bars: &[Bar],
    unit: &str,
) -> (Option<MapHighlight>, Option<String>) {
    use egui::{pos2, vec2, Align2, FontId, Rect, Sense};
    let width = ui.available_width();
    let row_height = if bars.len() <= 12 { 24.0 } else { 18.0 };
    let (response, painter) = ui.allocate_painter(
        vec2(width, bars.len() as f32 * row_height + 22.0),
        Sense::hover(),
    );
    let bounds = response.rect;
    let labels = (width * 0.32).min(155.0);
    let plot = Rect::from_min_max(
        bounds.min + vec2(labels, 0.0),
        bounds.max - vec2(64.0, 22.0),
    );
    let step = axis_step(bars.iter().map(Bar::sum).fold(0.0, f64::max));
    let scale = 4.0 * step;
    let font = FontId::proportional(11.0);
    let foreground = ui.visuals().text_color();
    for tick in 0..=4 {
        let x = plot.left() + plot.width() * tick as f32 / 4.0;
        painter.vline(
            x,
            plot.y_range(),
            ui.visuals().widgets.noninteractive.bg_stroke,
        );
        let value = step * f64::from(tick);
        painter.text(
            pos2(x, plot.bottom() + 6.0),
            Align2::CENTER_TOP,
            display_value(value),
            font.clone(),
            foreground,
        );
    }
    let mut focus = None;
    let mut description = None;
    let mut legend = Vec::new();
    for (row, bar) in bars.iter().enumerate() {
        let y = plot.top() + row_height * (row as f32 + 0.5);
        let label_rect = Rect::from_min_max(
            pos2(bounds.left(), y - row_height / 2.0),
            pos2(plot.left() - 6.0, y + row_height / 2.0),
        );
        let clipped = painter.with_clip_rect(label_rect.intersect(ui.clip_rect()));
        clipped.text(
            label_rect.left_center(),
            Align2::LEFT_CENTER,
            &bar.label,
            font.clone(),
            foreground,
        );
        ui.interact(
            label_rect,
            ui.id().with(("chart-label", row)),
            Sense::hover(),
        )
        .on_hover_text(&bar.label);
        painter.text(
            pos2(plot.right() + 8.0, y),
            Align2::LEFT_CENTER,
            display_value(bar.sum()),
            font.clone(),
            foreground,
        );
        let mut x = plot.left();
        for (index, &(value, color, label)) in bar.segments.iter().enumerate() {
            if !label.is_empty() && !legend.contains(&(label, color)) {
                legend.push((label, color));
            }
            let scope = bar.focus.get(index).copied().flatten();
            if value <= 0.0 && !(bar.segments.len() == 1 && scope.is_some()) {
                continue;
            }
            let right = x + plot.width() * (value / scale) as f32;
            let hit_edge = if bar.segments.len() == 1 {
                right.max(x + 2.0)
            } else {
                right
            };
            let rect = Rect::from_min_max(pos2(x, y - 5.0), pos2(hit_edge, y + 5.0));
            let hit = ui
                .interact(
                    rect,
                    ui.id().with(("chart-segment", row, index)),
                    Sense::hover(),
                )
                .hovered();
            painter.rect_filled(
                rect,
                0.0,
                if hit {
                    color.gamma_multiply(1.12)
                } else {
                    color
                },
            );
            if hit {
                let name = if label.is_empty() {
                    bar.label.clone()
                } else {
                    format!("{} · {label}", bar.label)
                };
                description = Some(format!("{name} · {} {unit}", display_value(value)));
                focus = bar
                    .focus
                    .get(index)
                    .copied()
                    .flatten()
                    .map(|scope| MapHighlight {
                        scope,
                        color,
                        label: name,
                    });
            }
            x = right;
        }
    }
    if !legend.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for (label, color) in legend {
                ui.colored_label(color, "■");
                ui.label(label);
            }
        });
    }
    (focus, description)
}
