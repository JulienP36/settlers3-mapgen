use crate::appearance::tr;
use std::{
    cell::{OnceCell, RefCell},
    collections::VecDeque,
};

use eframe::egui::{self, Color32, Context, TextureHandle};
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

pub struct ChartView {
    link: bool,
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
    pub fn cancel_export(&mut self) {
        self.export_pending = None;
    }
    pub fn link_control(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.link, tr(ui, "Lier à la vue"));
    }

    pub fn export_control(&self, ui: &mut egui::Ui, available: bool) -> bool {
        ui.add_enabled(available, egui::Button::new(tr(ui, "Exporter…")))
            .clicked()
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
