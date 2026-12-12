use crate::appearance::tr;
use std::{
    cell::{OnceCell, RefCell},
    collections::VecDeque,
    fs,
    path::PathBuf,
};

use eframe::egui::{self, Color32, Context, Rect, TextureHandle};
use mapgen_edm::{
    analysis::{hex_distance, ore_family, snowy, ComponentSelection, LocalResource, MapStats},
    Map,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeightBand {
    AtMost(u8),
    AtLeast(u8),
    Equal(u8),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapScope {
    Mineral {
        ore: usize,
        snow: bool,
    },
    Terrain(&'static [u8]),
    Objects(&'static [u8]),
    ObjectRange(u8, u8),
    Component(ComponentSelection),
    Height(HeightBand),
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
            Self::Mineral { ore, snow } => {
                ore_family(cell[5]) == Some(ore) && cell[5] & 15 != 0 && snowy(cell[1]) == snow
            }
            Self::Terrain(ids) => ids.contains(&cell[1]),
            Self::Objects(ids) => ids.contains(&cell[2]),
            Self::ObjectRange(first, last) => (first..=last).contains(&cell[2]),
            Self::Component(selection) => {
                stats.is_some_and(|s| s.component_contains(selection, index))
            }
            Self::Height(band) => {
                cell[1] > 7
                    && match band {
                        HeightBand::AtMost(threshold) => cell[0] <= threshold,
                        HeightBand::AtLeast(threshold) => cell[0] >= threshold,
                        HeightBand::Equal(threshold) => cell[0] == threshold,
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
    pub collapsed: [bool; 17],
    pub density: usize,
    pub export_pending: Option<usize>,
    pub navigation_target: Option<usize>,
    pub scroll_offset: f32,
}

impl Default for ChartView {
    fn default() -> Self {
        let mut collapsed = [false; 17];
        if let Some(saved) = crate::appearance::read_ui_text("chart-collapsed") {
            for (v, ch) in collapsed.iter_mut().zip(saved.chars()) {
                *v = ch == '1';
            }
        }
        Self {
            link: true,
            capture: None,
            saved: None,
            collapsed,
            density: crate::appearance::read_ui_text("chart-density")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .min(2),
            export_pending: None,
            navigation_target: None,
            scroll_offset: crate::appearance::read_ui_text("chart-scroll")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0),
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
            self.saved = match save_png(&image, capture) {
                Ok(Some(path)) => Some(Ok(path)),
                Ok(None) => None,
                Err(error) => Some(Err(error.to_string())),
            };
            self.capture = None;
            self.export_pending = None;
        }
    }

    pub fn cancel_export(&mut self) {
        self.capture = None;
        self.export_pending = None;
    }

    pub fn is_capturing(&self) -> bool {
        self.capture.is_some()
    }

    pub fn link_control(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.link, tr(ui, "Lier à la vue"));
    }

    pub fn export_control(&self, ui: &mut egui::Ui, available: bool) -> bool {
        ui.add_enabled(
            available && self.capture.is_none(),
            egui::Button::new(tr(ui, "Exporter…")),
        )
        .clicked()
    }

    pub fn capture(&mut self, ui: &egui::Ui, figure: Rect, name: &str, title: &str) -> bool {
        if self.capture.is_some() {
            return false;
        }
        if !ui.clip_rect().contains_rect(figure) || !ui.ctx().screen_rect().contains_rect(figure) {
            return false;
        }
        self.capture = Some(Capture {
            rect: figure,
            pixels_per_point: ui.ctx().pixels_per_point(),
            map_name: name.to_owned(),
            chart_slug: chart_slug(title),
        });
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        true
    }

    pub fn status(&self, ui: &mut egui::Ui) {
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
    }

    pub fn linked(&self, focus: Option<MapHighlight>) -> Option<MapHighlight> {
        if self.link {
            focus
        } else {
            None
        }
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
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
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
    let suggested = folder.join(format!("{stem}-{}-{timestamp}.png", capture.chart_slug));
    let Some(path) = crate::file_dialog::save_png(&suggested)? else {
        return Ok(None);
    };
    let path = if path.extension().is_none() {
        path.with_extension("png")
    } else {
        path
    };
    if !path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        return Err("L’extension doit être PNG.".into());
    }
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
    Ok(Some(path))
}
