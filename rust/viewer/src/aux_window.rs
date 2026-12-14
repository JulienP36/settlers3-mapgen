//! Saved geometry for the independent native auxiliary viewports.
use crate::appearance;
use eframe::egui::{self, Context, ViewportBuilder, ViewportId};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_WINDOW: AtomicU64 = AtomicU64::new(0);

pub(crate) struct AuxWindow {
    key: &'static str,
    id: ViewportId,
    initial: ViewportBuilder,
    last: Option<String>,
}

impl AuxWindow {
    pub fn new(key: &'static str, size: [f32; 2], minimum: [f32; 2]) -> Self {
        let mut initial = ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size(minimum)
            .with_resizable(true);
        let saved = appearance::read_ui_text(key);
        if let Some(text) = &saved {
            let numbers = text
                .split_whitespace()
                .map(str::parse::<f32>)
                .collect::<Result<Vec<_>, _>>();
            if let Ok(values) = numbers {
                if let [w, h, x, y] = values.as_slice() {
                    if values.iter().all(|v| v.is_finite()) && *w > 0. && *h > 0. {
                        initial = initial
                            .with_inner_size([w.max(minimum[0]), h.max(minimum[1])])
                            .with_position([*x, *y]);
                    }
                }
            }
        }
        Self {
            key,
            id: ViewportId::from_hash_of((key, NEXT_WINDOW.fetch_add(1, Ordering::Relaxed))),
            initial,
            last: saved,
        }
    }
    pub fn id(&self) -> ViewportId {
        self.id
    }
    pub fn builder(&self, title: &str) -> ViewportBuilder {
        self.initial.clone().with_title(title)
    }
    pub fn record(&mut self, ctx: &Context) {
        let scale = ctx.zoom_factor();
        if let Some(geometry) = ctx.input(|input| {
            let viewport = input.viewport();
            if viewport.maximized == Some(true) || viewport.minimized == Some(true) {
                return None;
            }
            let inner = viewport.inner_rect?;
            let outer = viewport.outer_rect?;
            if inner.width() <= 0. || inner.height() <= 0. {
                return None;
            }
            Some(format!(
                "{} {} {} {}",
                inner.width() * scale,
                inner.height() * scale,
                outer.min.x * scale,
                outer.min.y * scale
            ))
        }) {
            self.last = Some(geometry);
        }
    }
    pub fn save(&self) {
        if let Some(geometry) = &self.last {
            appearance::write_ui_text(self.key, geometry);
        }
    }
    pub fn focus(&self, ctx: &Context) {
        ctx.send_viewport_cmd_to(self.id(), egui::ViewportCommand::Focus);
    }
}
