use std::sync::Arc;

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontId, Painter, Rect, Sense, Stroke, StrokeKind,
};
use mapgen_edm::analysis::{MapStats, MINERALS};

use crate::{
    appearance::tr,
    chart_data::{
        self as data, player_color, total, Detail, Figure, Group, Segment, COMPARISON, TITLES,
    },
    mining_view::{format_number, ChartView, MapHighlight},
    Analysis, MapImage,
};

struct ComparisonMap {
    name: String,
    stats: Arc<MapStats>,
}

#[derive(Default)]
pub struct ComparisonSlots([Option<ComparisonMap>; 2]);

impl ComparisonSlots {
    pub fn menu(&mut self, ui: &mut egui::Ui, image: &MapImage) {
        let current = match &image.stats {
            Analysis::Ready(stats) => Some(stats),
            _ => None,
        };
        for (i, slot) in self.0.iter_mut().enumerate() {
            let letter = if i == 0 { 'A' } else { 'B' };
            let name = slot
                .as_ref()
                .map_or_else(|| tr(ui, "Vide"), |m| m.name.as_str());
            ui.label(format!("{letter} · {name}"));
            ui.horizontal(|ui| {
                let key = if i == 0 {
                    "Affecter la carte à A"
                } else {
                    "Affecter la carte à B"
                };
                let assign = ui
                    .add_enabled(current.is_some(), egui::Button::new(tr(ui, key)))
                    .clicked();
                if let Some(stats) = current.filter(|_| assign) {
                    *slot = Some(ComparisonMap {
                        name: image.name.clone(),
                        stats: Arc::clone(stats),
                    });
                }
                if ui
                    .add_enabled(slot.is_some(), egui::Button::new(tr(ui, "Vider")))
                    .clicked()
                {
                    *slot = None;
                }
            });
        }
        if current.is_none() {
            ui.weak(tr(ui, "Analyse de la carte…"));
        }
    }

    fn pair(&self) -> Option<(&ComparisonMap, &ComparisonMap)> {
        Some((self.0[0].as_ref()?, self.0[1].as_ref()?))
    }
}

pub fn show(
    ui: &mut egui::Ui,
    stats: &MapStats,
    selected: &mut usize,
    controls: &mut ChartView,
    map_name: &str,
    comparison: &ComparisonSlots,
) -> Option<MapHighlight> {
    let pair = comparison.pair();
    let mut export = false;
    ui.horizontal_wrapped(|ui| {
        let localized_width = |key| {
            ui.painter()
                .layout_no_wrap(
                    tr(ui, key).to_owned(),
                    FontId::proportional(13.0),
                    ui.visuals().text_color(),
                )
                .size()
                .x
        };
        let reserved = localized_width("Exporter…")
            + 18.0
            + if *selected == COMPARISON {
                0.0
            } else {
                localized_width("Lier à la vue") + 25.0
            };
        let width = (ui.available_width() - reserved).max(145.0);
        egui::ComboBox::from_id_salt("analysis chart choice")
            .width(width)
            .truncate()
            .selected_text(tr(ui, TITLES[*selected]))
            .show_ui(ui, |ui| {
                for (i, title) in TITLES.iter().enumerate() {
                    ui.selectable_value(selected, i, tr(ui, title));
                }
            });
        let comparing = *selected == COMPARISON;
        if !comparing {
            controls.link_control(ui);
        }
        export = controls.export_control(ui, !comparing || pair.is_some());
    });

    let title = TITLES[*selected];
    let comparing = *selected == COMPARISON;
    if comparing && pair.is_none() {
        ui.heading(tr(ui, title));
        ui.label(tr(
            ui,
            "Affecte deux cartes aux emplacements A et B dans Session.",
        ));
        return None;
    }
    let figure = if comparing {
        let (a, b) = pair.expect("both slots checked above");
        data::comparison(&a.stats, &b.stats)
    } else {
        data::figure(*selected, stats)
    };
    let plot_height = (ui.available_height() - 210.0).clamp(170.0, 330.0);
    let response = egui::ScrollArea::vertical()
        .id_salt(("analysis chart", *selected))
        .show(ui, |ui| {
            let dark = ui.visuals().dark_mode;
            let surface = if dark {
                Color32::from_rgb(32, 36, 40)
            } else {
                Color32::from_rgb(247, 249, 250)
            };
            let frame = egui::Frame::new()
                .fill(surface)
                .inner_margin(egui::Margin::same(12));
            frame.show(ui, |ui| {
                ui.visuals_mut().override_text_color = Some(chart_ink(ui));
                ui.heading(egui::RichText::new(tr(ui, title)).strong());
                if !figure.unit.is_empty() {
                    ui.colored_label(chart_muted(ui), tr(ui, figure.unit));
                }
                let focus = if comparing {
                    let (a, b) = pair.expect("both slots checked above");
                    paired_chart(ui, &figure, &a.name, &b.name);
                    None
                } else {
                    vertical_chart(ui, &figure, *selected, plot_height)
                };
                if !figure.legend.is_empty() {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for &(label, color) in &figure.legend {
                            let (rect, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                            paint_swatch(ui.painter(), rect.center(), color);
                            ui.label(
                                egui::RichText::new(tr(ui, label))
                                    .small()
                                    .color(chart_muted(ui)),
                            );
                        }
                    });
                }
                if !figure.note.is_empty() {
                    ui.colored_label(chart_muted(ui), tr(ui, figure.note));
                }
                focus
            })
        })
        .inner;
    controls.finish(
        ui,
        export,
        response.response.rect,
        if comparing { "A-B" } else { map_name },
        title,
        response.inner,
    )
}

fn value_text(value: f64) -> String {
    if value.fract().abs() < 1e-8 {
        format_number(value.round() as usize)
    } else {
        format!("{value:.2}")
            .trim_end_matches('0')
            .replace('.', ",")
    }
}

fn axis(max: f64) -> (f64, u32) {
    if max == 0.0 {
        return (1.0, 1);
    }
    let raw = max * 1.1 / 6.0;
    let magnitude = 10_f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|n| n * magnitude)
        .find(|&n| n >= raw)
        .unwrap_or(10.0 * magnitude)
        .max(if max.fract() == 0.0 { 1.0 } else { 0.0 });
    (step, (max * 1.1 / step).ceil() as u32)
}

fn chart_ink(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(237, 240, 242)
    } else {
        Color32::from_rgb(32, 41, 46)
    }
}

fn chart_muted(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(185, 195, 202)
    } else {
        Color32::from_rgb(77, 91, 101)
    }
}

fn paint_swatch(painter: &Painter, center: egui::Pos2, color: Color32) {
    let rect = Rect::from_center_size(center, vec2(8.0, 8.0));
    painter.rect_filled(rect, 1, color);
    painter.rect_stroke(rect, 1, Stroke::new(0.7, Color32::GRAY), StrokeKind::Inside);
}

fn group_label(ui: &egui::Ui, index: usize, group: &Group) -> String {
    if index == 2 {
        match group.label.as_str() {
            "0" => tr(ui, "Épuisé").into(),
            "1" => tr(ui, "1 pierre").into(),
            n => format!("{n} {}", tr(ui, "pierres")),
        }
    } else {
        tr(ui, &group.label).to_owned()
    }
}

fn id_ranges(ids: &[u8]) -> String {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    let mut parts = Vec::new();
    let mut rest = ids.as_slice();
    while let Some((&first, tail)) = rest.split_first() {
        let len = tail
            .iter()
            .enumerate()
            .take_while(|(i, n)| usize::from(**n) == usize::from(first) + i + 1)
            .count();
        parts.push(if len >= 2 {
            format!("{first}–{}", tail[len - 1])
        } else if len == 1 {
            format!("{first}, {}", tail[0])
        } else {
            first.to_string()
        });
        rest = &tail[len..];
    }
    parts.join(", ")
}

fn show_tooltip(ui: &egui::Ui, name: &str, segment: &Segment, unit: &str) {
    if let Some(pointer) = ui.ctx().input(|input| input.pointer.hover_pos()) {
        // A plot has exactly one hovered segment. Keep its popover separate
        // from the scroll area so the chart boundary cannot clip its content.
        egui::Area::new(ui.id().with("chart segment details"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .fixed_pos(pointer + vec2(15.0, 15.0))
            .constrain_to(ui.ctx().screen_rect().shrink(4.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_max_width(320.0);
                    ui.visuals_mut().override_text_color = Some(chart_ink(ui));
                    tooltip(ui, name, segment, unit);
                });
            });
    }
}

fn tooltip(ui: &mut egui::Ui, name: &str, segment: &Segment, unit: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
        paint_swatch(ui.painter(), rect.center(), segment.color);
        ui.strong(name);
    });
    let text = if unit.is_empty() {
        value_text(segment.value)
    } else {
        format!("{} · {}", value_text(segment.value), tr(ui, unit))
    };
    ui.label(text);
    for &detail in &segment.details {
        let text = match detail {
            Detail::Terrain(ids) => format!("{} · {}", tr(ui, "IDs de terrain"), id_ranges(ids)),
            Detail::Object(ids) => format!("{} · {}", tr(ui, "IDs d’objet"), id_ranges(ids)),
            Detail::ObjectId(id) => format!("{} · {id} (0x{id:02X})", tr(ui, "IDs d’objet")),
            Detail::Mineral(i) => {
                let id = (i + 1) * 16;
                format!("{} · ID {id} (0x{id:02X})", tr(ui, MINERALS[i]))
            }
            Detail::Fish => format!("{} · 1–15", tr(ui, "IDs de ressource")),
        };
        ui.colored_label(chart_muted(ui), text);
    }
}

fn segment_name(ui: &egui::Ui, prefix: &str, segment: &Segment) -> String {
    let label = tr(ui, segment.label);
    if label.is_empty() || label == prefix {
        prefix.to_owned()
    } else {
        format!("{prefix} · {label}")
    }
}

fn vertical_chart(
    ui: &mut egui::Ui,
    figure: &Figure,
    key: usize,
    height: f32,
) -> Option<MapHighlight> {
    let width = ui.available_width();
    let (response, painter) = ui.allocate_painter(vec2(width, height + 75.0), Sense::hover());
    let bounds = response.rect;
    let max = figure
        .groups
        .iter()
        .flat_map(|g| &g.columns)
        .map(|s| total(s))
        .fold(0.0, f64::max);
    let (step, ticks) = axis(max);
    let tick_font = FontId::proportional(10.0);
    let label_font = FontId::proportional(11.0);
    let fg = ui.visuals().text_color();
    let muted = chart_muted(ui);
    let grid = ui.visuals().widgets.noninteractive.bg_stroke;
    let axis_stroke = Stroke::new(1.0, muted.gamma_multiply(0.65));
    let label_width = painter
        .layout_no_wrap(value_text(step * ticks as f64), tick_font.clone(), muted)
        .size()
        .x;
    let plot = Rect::from_min_max(
        bounds.min + vec2(label_width + 13.0, 28.0),
        pos2(bounds.right() - 7.0, bounds.top() + height + 28.0),
    );
    let y = |value: f64| plot.bottom() - plot.height() * (value / (step * f64::from(ticks))) as f32;
    if figure.groups.is_empty() || (key == 6 && max == 0.0) {
        painter.text(
            plot.center(),
            Align2::CENTER_CENTER,
            tr(ui, figure.empty),
            label_font.clone(),
            muted,
        );
    }
    for tick in 0..=ticks {
        if max == 0.0 && tick > 0 {
            break;
        }
        let value = step * f64::from(tick);
        painter.hline(
            plot.x_range(),
            y(value),
            if tick == 0 { axis_stroke } else { grid },
        );
        painter.text(
            pos2(plot.left() - 6.0, y(value)),
            Align2::RIGHT_CENTER,
            value_text(value),
            tick_font.clone(),
            muted,
        );
    }
    if max > 0.0 {
        painter.vline(plot.left(), plot.y_range(), axis_stroke);
    }

    let slot = plot.width() / figure.groups.len().max(1) as f32;
    let mut focus = None;
    for (i, group) in figure.groups.iter().enumerate() {
        let center = plot.left() + slot * (i as f32 + 0.5);
        let paired = group.columns.len() == 2;
        let label = group_label(ui, key, group);
        for (j, column) in group.columns.iter().enumerate() {
            let center = if paired {
                center + (j as f32 - 0.5) * slot * 0.37
            } else {
                center
            };
            let bar_width = (slot * if paired { 0.29 } else { 0.53 }).clamp(2.0, 70.0);
            let sum = total(column);
            let mut accumulator = 0.0;
            let mut bottom = plot.bottom();
            let stacked = column.iter().filter(|s| s.value > 0.0).count() > 1;
            let mut small_labels = Vec::new();
            for (k, segment) in column.iter().enumerate() {
                let zero_bar = sum == 0.0 && column.len() == 1 && (key == 6 || key == 7);
                if segment.value == 0.0 && !zero_bar {
                    continue;
                }
                accumulator += segment.value;
                let top = y(accumulator).min(bottom - if zero_bar { 3.0 } else { 1.0 });
                let rect = Rect::from_min_max(
                    pos2(center - bar_width / 2.0, top),
                    pos2(center + bar_width / 2.0, bottom),
                );
                let hit = ui.interact(rect, response.id.with((i, j, k)), Sense::hover());
                if !zero_bar {
                    painter.rect_filled(rect, 0, segment.color);
                }
                if hit.hovered() {
                    painter.rect_stroke(rect, 0, Stroke::new(1.0, fg), StrokeKind::Inside);
                    let prefix = if paired {
                        format!(
                            "{label} · {}",
                            tr(ui, if j == 0 { "0–50 HEX" } else { "51–100 HEX" })
                        )
                    } else if let Some(other) = group.nearest {
                        format!("{label} → P{}", other + 1)
                    } else {
                        label.clone()
                    };
                    let title = segment_name(ui, &prefix, segment);
                    show_tooltip(ui, &title, segment, figure.unit);
                    focus = segment.scope.map(|scope| MapHighlight {
                        scope,
                        color: segment.color,
                        label: title,
                    });
                }
                if stacked {
                    let txt = value_text(segment.value);
                    let tw = painter
                        .layout_no_wrap(txt.clone(), tick_font.clone(), fg)
                        .size()
                        .x;
                    if rect.height() >= 14.0 && rect.width() >= tw + 3.0 {
                        let [r, g, b, _] = segment.color.to_array();
                        let luminance =
                            299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
                        let ink = if luminance > 132_000 {
                            Color32::from_gray(20)
                        } else {
                            Color32::WHITE
                        };
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            txt,
                            tick_font.clone(),
                            ink,
                        );
                    } else if matches!(key, 0 | 1) && slot >= 61.0 {
                        small_labels.push((rect, txt, segment.color));
                    }
                }
                bottom = top;
            }
            let mut last = plot.bottom() + 11.0;
            for (rect, txt, color) in small_labels {
                let py = rect.center().y.min(last - 11.0);
                let right = i == 0;
                let x = if right { rect.right() } else { rect.left() };
                let sign = if right { 1.0 } else { -1.0 };
                painter.line_segment(
                    [pos2(x, rect.center().y), pos2(x + 5.0 * sign, py)],
                    Stroke::new(1.0, color),
                );
                painter.text(
                    pos2(x + 7.0 * sign, py),
                    if right {
                        Align2::LEFT_CENTER
                    } else {
                        Align2::RIGHT_CENTER
                    },
                    txt,
                    tick_font.clone(),
                    fg,
                );
                last = py;
            }
            let text = value_text(sum);
            let total_width = painter
                .layout_no_wrap(text.clone(), tick_font.clone(), fg)
                .size()
                .x;
            let aw = if paired { slot * 0.48 } else { slot * 0.94 };
            if (sum > 0.0 || matches!(key, 6..=11)) && total_width <= aw {
                painter.text(
                    pos2(center, bottom - 4.0),
                    Align2::CENTER_BOTTOM,
                    text,
                    tick_font.clone(),
                    fg,
                );
            }
            if let Some(other) = group.nearest.filter(|_| slot >= 38.0) {
                let at = pos2(center, bottom - 21.0);
                painter.text(
                    at - vec2(14.0, 0.0),
                    Align2::CENTER_CENTER,
                    "→",
                    tick_font.clone(),
                    fg,
                );
                paint_swatch(&painter, at - vec2(3.0, 0.0), player_color(other));
                painter.text(
                    at + vec2(4.0, 0.0),
                    Align2::LEFT_CENTER,
                    format!("P{}", other + 1),
                    tick_font.clone(),
                    fg,
                );
            }
        }
        let label_at = pos2(center, plot.bottom() + 9.0);
        if let Some(rank) = group.medal {
            let medal = data::color([(218, 172, 35), (190, 195, 202), (176, 112, 64)][rank]);
            let at = label_at + vec2(0.0, 7.0);
            painter.circle_filled(at, 7.5, medal);
            painter.text(
                at,
                Align2::CENTER_CENTER,
                (rank + 1).to_string(),
                tick_font.clone(),
                Color32::BLACK,
            );
        } else if let Some(player) = group.player {
            if slot >= 28.0 {
                let size = painter
                    .layout_no_wrap(label.clone(), tick_font.clone(), muted)
                    .size()
                    .x;
                paint_swatch(
                    &painter,
                    label_at + vec2(-size / 2.0 - 4.0, 6.0),
                    player_color(player),
                );
                painter.text(
                    label_at + vec2(5.0, 0.0),
                    Align2::CENTER_TOP,
                    &label,
                    tick_font.clone(),
                    muted,
                );
            } else {
                painter.text(
                    label_at,
                    Align2::CENTER_TOP,
                    &label,
                    FontId::proportional(9.0),
                    player_color(player),
                );
            }
        } else {
            let galley = painter.layout(
                label.clone(),
                label_font.clone(),
                muted,
                (slot - 3.0).max(14.0),
            );
            let x = center - galley.size().x / 2.0;
            let clip = Rect::from_min_max(
                pos2(center - slot / 2.0, label_at.y),
                pos2(center + slot / 2.0, bounds.bottom()),
            );
            painter
                .with_clip_rect(clip.intersect(ui.clip_rect()))
                .galley(pos2(x, label_at.y), galley, muted);
            ui.interact(clip, response.id.with(("label", i)), Sense::hover())
                .on_hover_text(label);
        }
    }
    focus
}

fn paired_chart(ui: &mut egui::Ui, figure: &Figure, a: &str, b: &str) {
    let w = ui.available_width();
    let (response, painter) = ui.allocate_painter(vec2(w, 304.0), Sense::hover());
    let bounds = response.rect;
    let row_label = (w * 0.25).clamp(80.0, 155.0);
    let column = ((w - row_label - 12.0) / 2.0).max(16.0);
    let bar_width = (column - 7.0).max(7.0);
    let fg = ui.visuals().text_color();
    let muted = chart_muted(ui);
    let grid = ui.visuals().widgets.noninteractive.bg_stroke;
    let font = FontId::proportional(11.0);
    for (j, name) in [a, b].into_iter().enumerate() {
        let x = bounds.left() + row_label + column * j as f32;
        let label = format!("{} · {name}", if j == 0 { "A" } else { "B" });
        let clip = Rect::from_min_size(pos2(x, bounds.top()), vec2(column - 5.0, 20.0));
        painter.with_clip_rect(clip.intersect(ui.clip_rect())).text(
            clip.left_top(),
            Align2::LEFT_TOP,
            &label,
            FontId::proportional(12.0),
            fg,
        );
        ui.interact(clip, response.id.with(("map", j)), Sense::hover())
            .on_hover_text(label);
    }
    for (i, row) in figure.groups.iter().enumerate() {
        let y = bounds.top() + 22.0 + 34.0 * i as f32;
        let label = tr(ui, &row.label);
        let galley = painter.layout(label.to_owned(), font.clone(), muted, row_label - 6.0);
        painter.galley(
            pos2(bounds.left(), y + 9.0 - galley.size().y / 2.0),
            galley,
            muted,
        );
        let cap = row.columns.iter().map(|s| total(s)).fold(1.0, f64::max);
        for (j, stack) in row.columns.iter().enumerate() {
            let x = bounds.left() + row_label + column * j as f32;
            let rect = Rect::from_min_size(pos2(x, y), vec2(bar_width, 16.0));
            painter.rect_filled(rect, 0, ui.visuals().extreme_bg_color);
            let mut left = x;
            for (k, segment) in stack.iter().enumerate() {
                let right = left + bar_width * (segment.value / cap) as f32;
                if right - left < 0.01 {
                    continue;
                }
                let area = Rect::from_min_max(pos2(left, y), pos2(right, y + 16.0));
                painter.rect_filled(area, 0, segment.color);
                if ui
                    .interact(area, response.id.with((i, j, k)), Sense::hover())
                    .hovered()
                {
                    let key = format!("{} · {label}", if j == 0 { "A" } else { "B" });
                    let name = segment_name(ui, &key, segment);
                    show_tooltip(ui, &name, segment, "");
                }
                left = right;
            }
            painter.rect_stroke(rect, 0, grid, StrokeKind::Inside);
            painter.text(
                pos2(rect.right(), y + 17.0),
                Align2::RIGHT_TOP,
                value_text(total(stack)),
                font.clone(),
                fg,
            );
        }
    }
}
