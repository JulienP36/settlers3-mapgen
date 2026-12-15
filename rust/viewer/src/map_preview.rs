//! Shared real-map previews for batch results and the Session detail pane.
use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicU64, Ordering},
        OnceLock,
    },
    time::Duration,
};

use crate::{
    appearance::{read_ui_text, tr, write_ui_text},
    camera::{Camera, Projection},
    draw_raster, PLAYER_COLORS,
};
use eframe::egui::{
    self, pos2, vec2, Color32, Context, Pos2, Rect, Stroke, TextureHandle, Ui, Vec2, ViewportId,
};

const DELAY: f64 = 0.7;
static NEXT_PREVIEW: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, PartialEq, Eq)]
enum MarkerSize {
    Hidden,
    Tiny,
    Small,
    Normal,
}

impl MarkerSize {
    fn label(self) -> &'static str {
        match self {
            Self::Hidden => "Masqués",
            Self::Tiny => "Très petits",
            Self::Small => "Petits",
            Self::Normal => "Normaux",
        }
    }
    fn radius(self) -> f32 {
        match self {
            Self::Hidden => 0.,
            Self::Tiny => 3.,
            Self::Small => 6.,
            Self::Normal => 9.,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct PreviewOptions {
    pub projection: Projection,
    markers: MarkerSize,
    circles: bool,
}

impl PreviewOptions {
    pub fn new(projection: Projection, show_starts: bool) -> Self {
        let markers = match read_ui_text("preview-markers").as_deref() {
            Some("0") => MarkerSize::Hidden,
            Some("1") => MarkerSize::Tiny,
            Some("3") => MarkerSize::Normal,
            _ => MarkerSize::Small,
        };
        Self {
            projection,
            markers: if show_starts {
                markers
            } else {
                MarkerSize::Hidden
            },
            circles: crate::appearance::read_ui_flag("preview-circles", false),
        }
    }

    pub fn controls(&mut self, ui: &mut Ui) {
        let old = self.markers;
        egui::ComboBox::from_id_salt("preview-marker-size")
            .selected_text(tr(ui, self.markers.label()))
            .width(100.)
            .show_ui(ui, |ui| {
                for size in [
                    MarkerSize::Hidden,
                    MarkerSize::Tiny,
                    MarkerSize::Small,
                    MarkerSize::Normal,
                ] {
                    ui.selectable_value(&mut self.markers, size, tr(ui, size.label()));
                }
            })
            .response
            .on_hover_text(tr(ui, "Taille des marqueurs de départ"));
        if self.markers != old {
            write_ui_text("preview-markers", &(self.markers as u8).to_string());
        }
        if ui
            .checkbox(&mut self.circles, tr(ui, "Cercles"))
            .on_hover_text(tr(ui, "Contour du territoire initial"))
            .changed()
        {
            crate::appearance::write_ui_flag("preview-circles", self.circles);
        }
    }
}

#[derive(Clone)]
pub(crate) struct PreviewMap {
    pub id: u128,
    pub title: String,
    pub side: usize,
    pub texture: TextureHandle,
    pub starts: Vec<(usize, (u32, u32))>,
}

struct Hover {
    map: PreviewMap,
    anchor: Rect,
    since: f64,
}

struct Pinned {
    map: PreviewMap,
    id: ViewportId,
    initial: egui::ViewportBuilder,
    size: Vec2,
    projection: Projection,
    drag_offset: Option<Vec2>,
}

pub(crate) struct MapPreview {
    hover: Option<Hover>,
    seen: bool,
    pinned: Option<Pinned>,
    pub options: PreviewOptions,
}

impl MapPreview {
    pub fn new(options: PreviewOptions) -> Self {
        Self {
            hover: None,
            seen: false,
            pinned: None,
            options,
        }
    }

    pub fn begin(&mut self, ctx: &Context) {
        self.seen = false;
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.close();
        }
    }

    pub fn close(&mut self) {
        self.hover = None;
        self.pinned = None;
    }

    pub fn thumbnail(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        response: egui::Response,
        map: PreviewMap,
    ) {
        let ctx = ui.ctx();
        let hovered = response.hovered();
        let now = ctx.input(|i| i.time);
        if hovered {
            self.seen = true;
            if self.hover.as_ref().map(|h| h.map.id) != Some(map.id) {
                self.hover = Some(Hover {
                    map: map.clone(),
                    anchor: rect,
                    since: now,
                });
            } else if let Some(hover) = &mut self.hover {
                hover.anchor = rect;
                hover.map = map.clone();
            }
            if self.pinned.is_none() {
                let since = self.hover.as_ref().unwrap().since;
                let remaining = DELAY - (now - since);
                if remaining > 0. {
                    ctx.request_repaint_after(Duration::from_secs_f64(remaining));
                }
            }
        }

        if response.clicked() {
            if let Some(pinned) = &mut self.pinned {
                if pinned.map.id == map.id {
                    self.close();
                } else {
                    pinned.map = map.clone();
                }
            } else {
                self.pinned = Some(pin(ctx, map.clone(), rect, self.options.projection));
                self.hover = None;
            }
            ctx.request_repaint_of(ViewportId::ROOT);
        }

        let pinned_here = self.pinned.as_ref().is_some_and(|p| p.map.id == map.id);
        let temporary = self.pinned.is_none()
            && hovered
            && self.hover.as_ref().is_some_and(|h| now - h.since >= DELAY);
        draw_map(ui.painter(), rect, &map, self.options, true);
        magnifier(
            ui.painter(),
            rect,
            match (pinned_here, hovered, temporary) {
                (true, true, _) => Loupe::Close,
                (true, false, _) => Loupe::Pinned,
                (_, true, true) => Loupe::Preview,
                (_, true, false) => Loupe::Hover,
                _ => Loupe::Idle,
            },
        );
        if hovered {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    /// Non-interactive transparent silhouette, placed inside the available host surface.
    pub fn finish(&mut self, ctx: &Context) {
        if !self.seen {
            self.hover = None;
        }
        if self.pinned.is_some() {
            return;
        }
        let Some(hover) = &self.hover else {
            return;
        };
        if ctx.input(|i| i.time) - hover.since < DELAY {
            return;
        }
        let screen = ctx.screen_rect().shrink(8.);
        let desired = preferred_height(hover.map.side);
        let rect = hover_rect(screen, hover.anchor, desired, self.options.projection);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("large map preview"),
        ));
        draw_map(&painter, rect, &hover.map, self.options, false);
    }

    /// Render from the root viewport, so the floating preview has its own native window.
    pub fn show_pinned(&mut self, ctx: &Context) {
        let Some(pinned) = &mut self.pinned else {
            return;
        };
        let options = self.options;
        let lang = crate::appearance::Language::current(ctx);
        let mut close = false;
        let mut resize = None;
        let title = format!("{} — {}", lang.text("Aperçu"), pinned.map.title);
        let id = pinned.id;
        let builder = pinned.initial.clone().with_title(title);
        ctx.show_viewport_immediate(id, builder, |child, _| {
            if child.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                close = true;
                return;
            }
            let screen = child.screen_rect();
            let size = screen.size();
            if size.y > 36. && size.x > 32. {
                pinned.size = size;
            }
            let map_rect =
                Rect::from_min_max(screen.min + vec2(4., 33.), screen.max - vec2(4., 4.));
            if pinned.projection != options.projection {
                resize = Some(fitted_size(
                    pinned.size.y - 37.,
                    options.projection,
                    available_monitor(child),
                ));
                pinned.projection = options.projection;
            }
            egui::TopBottomPanel::top("preview-title")
                .exact_height(30.)
                .show(child, |ui| {
                    ui.horizontal(|ui| {
                        let percent =
                            ((pinned.size.y - 37.) / pinned.map.side as f32 * 100.).round();
                        let width = (ui.available_width() - 82.).max(20.);
                        let response = ui.add_sized(
                            [width, 24.],
                            egui::Label::new(&pinned.map.title)
                                .truncate()
                                .sense(egui::Sense::drag()),
                        );
                        ui.label(format!("{percent:.0} %"));
                        if ui.button("×").on_hover_text(tr(ui, "Fermer")).clicked() {
                            close = true;
                        }
                        move_window(child, &response, &mut pinned.drag_offset);
                    });
                });
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(child.style().visuals.extreme_bg_color))
                .show(child, |ui| {
                    let rect = ui.max_rect().intersect(map_rect);
                    let response = ui.allocate_rect(rect, egui::Sense::drag());
                    draw_map(ui.painter(), rect, &pinned.map, options, false);
                    move_window(child, &response, &mut pinned.drag_offset);
                    if response.hovered() {
                        let wheel = child.input(|i| i.raw_scroll_delta.y);
                        if wheel != 0. {
                            let height =
                                (pinned.size.y - 37.) * (wheel.clamp(-150., 150.) * 0.0025).exp();
                            let size =
                                fitted_size(height, options.projection, available_monitor(child));
                            resize = Some(size);
                            write_ui_text("preview-height", &(size.y - 37.).to_string());
                        }
                    }
                });
            if !child.input(|i| i.pointer.primary_down()) {
                pinned.drag_offset = None;
            }
            if let Some(size) = resize {
                if let Some(position) = child.input(|i| i.viewport().outer_rect.map(|r| r.min)) {
                    let adjusted = clamp_to_monitor(position, size, available_monitor(child));
                    if adjusted != position {
                        child.send_viewport_cmd(egui::ViewportCommand::OuterPosition(adjusted));
                    }
                }
                child.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                pinned.size = size;
            }
        });
        if close {
            self.close();
            ctx.request_repaint();
        }
    }
}

fn move_window(ctx: &Context, response: &egui::Response, offset: &mut Option<Vec2>) {
    if response.drag_started() {
        *offset = ctx.input(|i| i.pointer.press_origin()).map(|p| p.to_vec2());
    }
    if response.dragged() {
        if let (Some(offset), Some(pointer), Some(position)) = (
            *offset,
            response.interact_pointer_pos(),
            ctx.input(|i| i.viewport().outer_rect.map(|r| r.min)),
        ) {
            let target = position + pointer.to_vec2() - offset;
            if (target - position).length_sq() > 0.25 {
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(target));
            }
        }
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if response.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::Grab);
    }
}

fn preferred_height(side: usize) -> f32 {
    read_ui_text("preview-height")
        .and_then(|v| v.trim().parse::<f32>().ok())
        .filter(|v| v.is_finite() && *v >= 120.)
        .unwrap_or(side as f32)
}

fn aspect(projection: Projection) -> f32 {
    if projection == Projection::Oblique {
        1.5
    } else {
        1.
    }
}

fn available_monitor(ctx: &Context) -> Vec2 {
    ctx.input(|i| i.viewport().monitor_size)
        .unwrap_or(vec2(1600., 900.))
}

fn fitted_size(height: f32, projection: Projection, monitor: Vec2) -> Vec2 {
    let ratio = aspect(projection);
    let max_height = ((monitor.x - 40.) / ratio).min(monitor.y - 82.).max(120.);
    let height = height.clamp(120., max_height);
    vec2(height * ratio + 8., height + 37.)
}

// ViewportInfo exposes monitor dimensions but not its origin. Clamp when
// the window is on the primary coordinate range; leave other monitor positions
// to the window manager instead of assuming a monitor arrangement.
fn clamp_to_monitor(position: Pos2, size: Vec2, monitor: Vec2) -> Pos2 {
    if position.x >= 0. && position.y >= 0. && position.x < monitor.x && position.y < monitor.y {
        pos2(
            position.x.min((monitor.x - size.x).max(0.)),
            position.y.min((monitor.y - size.y - 40.).max(0.)),
        )
    } else {
        position
    }
}

fn pin(ctx: &Context, map: PreviewMap, anchor: Rect, projection: Projection) -> Pinned {
    let size = fitted_size(
        preferred_height(map.side),
        projection,
        available_monitor(ctx),
    );
    let host = ctx.screen_rect();
    let local = hover_rect(host, anchor, size.y - 37., projection);
    let origin = ctx
        .input(|i| i.viewport().inner_rect.map(|r| r.min))
        .unwrap_or(Pos2::ZERO);
    let position = clamp_to_monitor(origin + local.min.to_vec2(), size, available_monitor(ctx));
    let id =
        ViewportId::from_hash_of(("map preview", NEXT_PREVIEW.fetch_add(1, Ordering::Relaxed)));
    let initial = egui::ViewportBuilder::default()
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size(size)
        .with_position(position)
        .with_always_on_top();
    Pinned {
        map,
        id,
        initial,
        size,
        projection,
        drag_offset: None,
    }
}

fn hover_rect(screen: Rect, anchor: Rect, desired: f32, projection: Projection) -> Rect {
    let gap = 10.;
    let ratio = aspect(projection);
    let regions = [
        Rect::from_min_max(
            screen.min,
            pos2((anchor.left() - gap).max(screen.left()), screen.bottom()),
        ),
        Rect::from_min_max(
            pos2((anchor.right() + gap).min(screen.right()), screen.top()),
            screen.max,
        ),
        Rect::from_min_max(
            screen.min,
            pos2(screen.right(), (anchor.top() - gap).max(screen.top())),
        ),
        Rect::from_min_max(
            pos2(screen.left(), (anchor.bottom() + gap).min(screen.bottom())),
            screen.max,
        ),
    ];
    let mut largest = Rect::from_min_size(screen.min, Vec2::ZERO);
    for (index, region) in regions.into_iter().enumerate() {
        let height = desired
            .min(region.height())
            .min(region.width() / ratio)
            .max(0.);
        if height <= largest.height() {
            continue;
        }
        let size = vec2(height * ratio, height);
        let x = match index {
            0 => region.right() - size.x,
            1 => region.left(),
            _ => (anchor.center().x - size.x / 2.)
                .clamp(region.left(), (region.right() - size.x).max(region.left())),
        };
        let y = match index {
            2 => region.bottom() - size.y,
            3 => region.top(),
            _ => (anchor.center().y - size.y / 2.)
                .clamp(region.top(), (region.bottom() - size.y).max(region.top())),
        };
        largest = Rect::from_min_size(pos2(x, y), size);
    }
    largest
}

fn boundary() -> &'static [(i32, i32)] {
    static BOUNDARY: OnceLock<Vec<(i32, i32)>> = OnceLock::new();
    BOUNDARY.get_or_init(|| {
        let offsets = mapgen_edm::relief::initial_territory_offsets();
        let cells: HashSet<_> = offsets.iter().copied().collect();
        let hex = [(1, 0), (1, 1), (0, 1), (-1, 0), (-1, -1), (0, -1)];
        offsets
            .iter()
            .copied()
            .filter(|&(x, y)| {
                hex.iter()
                    .any(|&(dx, dy)| !cells.contains(&(x + dx, y + dy)))
            })
            .collect()
    })
}

fn draw_map(
    painter: &egui::Painter,
    rect: Rect,
    map: &PreviewMap,
    options: PreviewOptions,
    miniature: bool,
) {
    if rect.width() < 1. || rect.height() < 1. {
        return;
    }
    let painter = painter.with_clip_rect(rect);
    let camera = Camera::fit(
        rect.expand(if miniature { 12. } else { 16. }),
        map.side,
        options.projection,
    );
    draw_raster(
        &painter,
        rect,
        &camera,
        options.projection,
        map.side,
        &map.texture,
    );
    for &(slot, (x, y)) in &map.starts {
        if x as usize >= map.side || y as usize >= map.side {
            continue;
        }
        let (r, g, b) = PLAYER_COLORS[slot % PLAYER_COLORS.len()];
        let color = Color32::from_rgb(r, g, b);
        if options.circles {
            let side = map.side as i32;
            for &(dx, dy) in boundary() {
                let px = (x as i32 + dx).rem_euclid(side) as f32 + 0.5;
                let py = (y as i32 + dy).rem_euclid(side) as f32 + 0.5;
                let p = camera.screen(pos2(px, py), rect, options.projection);
                painter.circle_filled(p, (camera.scale * 0.48).clamp(0.38, 1.4), color);
            }
        }
        if options.markers != MarkerSize::Hidden {
            let p = camera.screen(
                pos2(x as f32 + 0.5, y as f32 + 0.5),
                rect,
                options.projection,
            );
            let radius = options.markers.radius() * if miniature { 0.48 } else { 1. };
            if miniature || options.markers == MarkerSize::Tiny {
                painter.circle(p, radius, color, Stroke::new(0.7, Color32::BLACK));
            } else {
                painter.circle(p, radius, Color32::from_gray(20), Stroke::new(1.4, color));
                painter.text(
                    p,
                    egui::Align2::CENTER_CENTER,
                    (slot + 1).to_string(),
                    egui::FontId::proportional(radius * 1.1),
                    Color32::WHITE,
                );
            }
        }
    }
}

enum Loupe {
    Idle,
    Hover,
    Preview,
    Pinned,
    Close,
}
fn magnifier(painter: &egui::Painter, rect: Rect, state: Loupe) {
    let short = rect.width().min(rect.height());
    let radius = (short * 0.17).max(12.);
    let center = rect.center() - vec2(4., 4.);
    let width = (short * 0.035).max(3.);
    let (r, g, b, a) = match state {
        Loupe::Idle => (245, 248, 252, 58),
        Loupe::Hover => (138, 190, 255, 205),
        Loupe::Pinned => (72, 210, 128, 238),
        Loupe::Preview => (178, 132, 255, 236),
        Loupe::Close => (255, 184, 92, 245),
    };
    let accent = Color32::from_rgba_unmultiplied(r, g, b, a);
    let shadow = Color32::from_black_alpha(135);
    let start = center + vec2(radius * 0.68, radius * 0.68);
    let end = start + Vec2::splat(short * 0.14);
    painter.circle_stroke(
        center + Vec2::splat(2.),
        radius,
        Stroke::new(width + 2., shadow),
    );
    painter.line_segment(
        [start + Vec2::splat(2.), end + Vec2::splat(2.)],
        Stroke::new(width + 2., shadow),
    );
    painter.circle(
        center,
        radius,
        Color32::from_black_alpha(if matches!(state, Loupe::Idle) { 22 } else { 50 }),
        Stroke::new(width, accent),
    );
    painter.line_segment([start, end], Stroke::new(width, accent));
    if matches!(state, Loupe::Pinned | Loupe::Preview) {
        painter.circle_stroke(center, radius / 3., Stroke::new(width / 2., Color32::WHITE));
        if matches!(state, Loupe::Preview) {
            painter.circle_filled(center, 2., Color32::WHITE);
        }
    } else if matches!(state, Loupe::Close) {
        let delta = Vec2::splat(radius / 5.);
        painter.line_segment(
            [center - delta, center + delta],
            Stroke::new(2., Color32::WHITE),
        );
        painter.line_segment(
            [
                center + vec2(-delta.x, delta.y),
                center + vec2(delta.x, -delta.y),
            ],
            Stroke::new(2., Color32::WHITE),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_territory_boundary_matches_r4_count() {
        assert_eq!(boundary().len(), 210);
    }
    #[test]
    fn hover_never_covers_source_and_respects_aspect() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(1260., 760.));
        let source = Rect::from_min_size(pos2(1100., 300.), vec2(136., 106.));
        let rect = hover_rect(screen, source, 768., Projection::Oblique);
        assert!(screen.contains_rect(rect));
        assert!(!rect.intersects(source));
        assert!((rect.width() / rect.height() - 1.5).abs() < 0.001);
        assert!(rect.height() > 500.);
    }
}
