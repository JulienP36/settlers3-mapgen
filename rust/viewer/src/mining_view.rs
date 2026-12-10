use crate::appearance::tr;
use std::{
    cell::{OnceCell, RefCell},
    collections::VecDeque,
    fs,
    path::PathBuf,
};

use eframe::egui::{self, pos2, vec2, Color32, Context, Rect, TextureHandle};
use mapgen_edm::{
    analysis::{
        hex_distance, ore_family, snowy, terrain_family, ComponentSelection, LocalResource,
        MapStats, MINERALS,
    },
    Map,
};

const ORE_COLORS: [[Color32; 2]; 5] = [
    [
        Color32::from_rgb(120, 131, 141),
        Color32::from_rgb(190, 198, 207),
    ],
    [
        Color32::from_rgb(202, 140, 80),
        Color32::from_rgb(236, 196, 155),
    ],
    [
        Color32::from_rgb(211, 182, 76),
        Color32::from_rgb(239, 225, 164),
    ],
    [
        Color32::from_rgb(206, 118, 155),
        Color32::from_rgb(236, 192, 212),
    ],
    [
        Color32::from_rgb(169, 160, 88),
        Color32::from_rgb(216, 210, 167),
    ],
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MineralScope {
    ore: usize,
    snow: bool,
}

impl MineralScope {
    fn color(self) -> Color32 {
        ORE_COLORS[self.ore][usize::from(self.snow)]
    }

    pub fn label(self) -> String {
        format!(
            "{} · {}",
            MINERALS[self.ore],
            if self.snow {
                "Sous neige"
            } else {
                "À ciel ouvert"
            }
        )
    }

    fn includes(self, cell: &[u8]) -> bool {
        ore_family(cell[5]) == Some(self.ore) && cell[5] & 15 != 0 && snowy(cell[1]) == self.snow
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapScope {
    Mineral(MineralScope),
    Terrain(&'static [u8]),
    TerrainFamily(usize),
    Objects(&'static [u8]),
    ObjectRange(u8, u8),
    Component(ComponentSelection),
    Height {
        threshold: u8,
        upper: bool,
    },
    Nearby {
        position: (u32, u32),
        inner: bool,
        resource: LocalResource,
    },
    Starts((u32, u32), (u32, u32)),
}

impl MapScope {
    fn includes(self, index: usize, side: usize, cell: &[u8], stats: Option<&MapStats>) -> bool {
        match self {
            Self::Mineral(scope) => scope.includes(cell),
            Self::Terrain(ids) => ids.contains(&cell[1]),
            Self::TerrainFamily(family) => terrain_family(cell[1]) == family,
            Self::Objects(ids) => ids.contains(&cell[2]),
            Self::ObjectRange(first, last) => (first..=last).contains(&cell[2]),
            Self::Component(selection) => {
                stats.is_some_and(|s| s.component_contains(selection, index))
            }
            Self::Height { threshold, upper } => {
                cell[1] > 7
                    && if upper {
                        cell[0] >= threshold
                    } else {
                        cell[0] <= threshold
                    }
            }
            Self::Nearby {
                position,
                inner,
                resource,
            } => {
                let col = (index % side) as i32;
                let row = (index / side) as i32;
                let d = hex_distance((col, row), (position.0 as i32, position.1 as i32));
                (if inner {
                    d <= 50
                } else {
                    (51..=100).contains(&d)
                }) && resource.units(cell) > 0
            }
            Self::Starts(..) => false,
        }
    }
}

pub struct MapHighlight {
    pub scope: MapScope,
    pub color: Color32,
    pub label: String,
}

type HighlightTextures = VecDeque<(MapScope, Color32, TextureHandle)>;

#[derive(Default)]
pub struct HighlightCache {
    base: OnceCell<Vec<u8>>,
    textures: RefCell<HighlightTextures>,
}

impl HighlightCache {
    pub fn texture(
        &self,
        ctx: &Context,
        map: &Map,
        stats: Option<&MapStats>,
        focus: &MapHighlight,
    ) -> TextureHandle {
        let mut textures = self.textures.borrow_mut();
        if let Some(position) = textures
            .iter()
            .position(|(scope, color, _)| *scope == focus.scope && *color == focus.color)
        {
            let item = textures.remove(position).unwrap();
            let texture = item.2.clone();
            textures.push_back(item);
            return texture;
        }
        let pixels = map
            .area()
            .chunks_exact(6)
            .zip(self.base.get_or_init(|| map.global_rgb()).chunks_exact(3))
            .enumerate()
            .map(|(i, (cell, rgb))| {
                if focus.scope.includes(i, map.side(), cell, stats) {
                    focus.color
                } else {
                    Color32::from_rgb(rgb[0] / 3, rgb[1] / 3, rgb[2] / 3)
                }
            })
            .collect();
        let side = map.side();
        let texture = ctx.load_texture(
            &focus.label,
            egui::ColorImage {
                size: [side, side],
                pixels,
            },
            egui::TextureOptions::NEAREST,
        );
        if textures.len() >= 12 {
            textures.pop_front();
        }
        textures.push_back((focus.scope, focus.color, texture.clone()));
        texture
    }
}

struct Capture {
    rect: Rect,
    pixels_per_point: f32,
    map_name: String,
    chart_slug: String,
}

pub struct ChartView {
    link: bool,
    capture: Option<Capture>,
    saved: Option<Result<PathBuf, String>>,
}

impl Default for ChartView {
    fn default() -> Self {
        Self {
            link: true,
            capture: None,
            saved: None,
        }
    }
}

impl ChartView {
    pub fn poll(&mut self, ctx: &Context) {
        if self.capture.is_none() {
            return;
        }
        let image = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some((image, capture)) = image.zip(self.capture.as_ref()) {
            self.saved = Some(save_png(&image, capture).map_err(|e| e.to_string()));
            self.capture = None;
        }
    }

    pub fn controls(&mut self, ui: &mut egui::Ui, linked: bool) -> bool {
        ui.horizontal_wrapped(|ui| {
            if linked {
                ui.checkbox(&mut self.link, tr(ui, "Lier à la carte"));
            }
            ui.add_enabled(
                self.capture.is_none(),
                egui::Button::new(tr(ui, "Exporter la figure…")),
            )
            .clicked()
        })
        .inner
    }

    pub fn finish(
        &mut self,
        ui: &mut egui::Ui,
        export: bool,
        figure: Rect,
        name: &str,
        title: &str,
        focus: Option<MapHighlight>,
    ) -> Option<MapHighlight> {
        if export {
            // The figure may be partly hidden when the panel has been scrolled.
            if ui.clip_rect().contains_rect(figure) {
                self.capture = Some(Capture {
                    rect: figure,
                    pixels_per_point: ui.ctx().pixels_per_point(),
                    map_name: name.to_owned(),
                    chart_slug: chart_slug(title),
                });
                ui.ctx()
                    .send_viewport_cmd(
                        egui::ViewportCommand::Screenshot(egui::UserData::default()),
                    );
            } else {
                self.saved = Some(Err("Affiche la figure entière avant de l’exporter.".into()));
            }
        }
        if let Some(result) = &self.saved {
            match result {
                Ok(path) => {
                    ui.label(tr(ui, "Figure exportée"))
                        .on_hover_text(path.display().to_string());
                }
                Err(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
            }
        }
        if self.link {
            focus
        } else {
            None
        }
    }

    pub fn show_minerals(
        &mut self,
        ui: &mut egui::Ui,
        stats: &MapStats,
        name: &str,
    ) -> Option<MapHighlight> {
        let export = self.controls(ui, true);
        let (scope, figure) = self.figure(ui, stats);
        let focus = scope.map(|scope| MapHighlight {
            scope: MapScope::Mineral(scope),
            color: scope.color(),
            label: scope.label(),
        });
        self.finish(ui, export, figure, name, "Stock minier", focus)
    }

    fn figure(&self, ui: &mut egui::Ui, stats: &MapStats) -> (Option<MineralScope>, Rect) {
        let figure = ui.scope(|ui| {
            ui.heading(tr(ui, "Stock minier"));
            ui.weak(tr(ui, "Unités de minerai"));
            let (response, painter) =
                ui.allocate_painter(vec2(ui.available_width(), 240.0), egui::Sense::hover());
            let plot = Rect::from_min_max(
                response.rect.min + vec2(48.0, 15.0),
                response.rect.max - vec2(5.0, 24.0),
            );
            let max = stats
                .minerals
                .iter()
                .map(|m| m.open_stock + m.snow_stock)
                .max()
                .unwrap_or(0);
            let step = (max.div_ceil(4).div_ceil(5_000) * 5_000).max(5_000);
            let scale = (step * 4) as f32;
            let tick_font = egui::FontId::proportional(11.0);
            let color = ui.visuals().text_color();
            for tick in 0..=4 {
                let y = plot.bottom() - plot.height() * tick as f32 / 4.0;
                painter.hline(
                    plot.x_range(),
                    y,
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
                painter.text(
                    pos2(plot.left() - 6.0, y),
                    egui::Align2::RIGHT_CENTER,
                    format_number(tick * step),
                    tick_font.clone(),
                    color,
                );
            }
            let col = plot.width() / 5.0;
            let mut active = None;
            let mut description = None;
            for (ore, (name, counts)) in MINERALS.iter().zip(&stats.minerals).enumerate() {
                let x = plot.left() + col * (ore as f32 + 0.5);
                painter.text(
                    pos2(x, plot.bottom() + 8.0),
                    egui::Align2::CENTER_TOP,
                    tr(ui, name),
                    tick_font.clone(),
                    color,
                );
                let mut y = plot.bottom();
                for (snow, stock) in [(false, counts.open_stock), (true, counts.snow_stock)] {
                    if stock == 0 {
                        continue;
                    }
                    let scope = MineralScope { ore, snow };
                    let top = y - plot.height() * stock as f32 / scale;
                    let rect =
                        Rect::from_min_max(pos2(x - col * 0.29, top), pos2(x + col * 0.29, y));
                    let segment = ui.interact(
                        rect,
                        ui.id().with(("mineral", ore, snow)),
                        egui::Sense::click(),
                    );
                    if segment.clicked() {
                        segment.surrender_focus();
                    }
                    if segment.hovered() || segment.has_focus() {
                        active = Some(scope);
                        description = Some(format!(
                            "{} · {} unités",
                            scope.label(),
                            format_number(stock)
                        ));
                    }
                    painter.rect_filled(
                        rect,
                        0.0,
                        if segment.hovered() || segment.has_focus() {
                            scope.color().gamma_multiply(1.12)
                        } else {
                            scope.color()
                        },
                    );
                    y = top;
                }
                painter.text(
                    pos2(x, y - 3.0),
                    egui::Align2::CENTER_BOTTOM,
                    format_number(counts.open_stock + counts.snow_stock),
                    tick_font.clone(),
                    color,
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(ORE_COLORS[1][0], "■");
                ui.label(tr(ui, "À ciel ouvert"));
                ui.colored_label(ORE_COLORS[1][1], "■");
                ui.label(tr(ui, "Sous neige"));
            });
            (active, description)
        });
        ui.label(
            figure
                .inner
                .1
                .as_deref()
                .unwrap_or(tr(ui, "Survole un segment pour lire son stock.")),
        );
        (figure.inner.0, figure.response.rect)
    }
}

pub fn format_number(value: usize) -> String {
    let digits = value.to_string();
    let mut result = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            result.push(' ');
        }
        result.push(ch);
    }
    result
}

fn chart_slug(title: &str) -> String {
    title
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() {
                ch.to_lowercase().next().unwrap_or(ch)
            } else {
                '-'
            }
        })
        .collect()
}

fn save_png(
    image: &egui::ColorImage,
    capture: &Capture,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let ppp = capture.pixels_per_point;
    let x = (capture.rect.min.x * ppp).floor().max(0.0) as usize;
    let y = (capture.rect.min.y * ppp).floor().max(0.0) as usize;
    let right = ((capture.rect.max.x * ppp).ceil() as usize).min(image.size[0]);
    let bottom = ((capture.rect.max.y * ppp).ceil() as usize).min(image.size[1]);
    if x >= right || y >= bottom {
        return Err("La figure est hors de la fenêtre.".into());
    }
    let pixels = (y..bottom)
        .flat_map(|row| {
            image.pixels[row * image.size[0] + x..row * image.size[0] + right]
                .iter()
                .flat_map(|color| color.to_array())
        })
        .collect::<Vec<_>>();
    let folder = std::env::current_exe()?.with_file_name("output");
    fs::create_dir_all(&folder)?;
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis();
    let stem = std::path::Path::new(&capture.map_name)
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("Carte");
    let path = folder.join(format!("{stem}-{}-{timestamp}.png", capture.chart_slug));
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let mut encoder = png::Encoder::new(file, (right - x) as u32, (bottom - y) as u32);
    encoder.set_color(png::ColorType::Rgba);
    let result = encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&pixels));
    if let Err(error) = result {
        let _ = fs::remove_file(&path);
        return Err(error.into());
    }
    Ok(path)
}
