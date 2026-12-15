mod comparison;
mod snapshot;
mod store;

use std::collections::{HashMap, HashSet};

use eframe::egui::{self, vec2, Context, RichText, Sense, TextureHandle};

use crate::{
    appearance::tr,
    camera::{Camera, Projection},
    chart_data, chart_view, draw_raster, MapImage,
};
use comparison::letter;
pub use comparison::ComparisonSlots;
pub use snapshot::thumbnail;
pub(crate) use snapshot::Snapshot;
use snapshot::THUMB_SIDE;
pub(crate) use store::Id;
pub(crate) use store::Source;
use store::{Entry, Limits, Store, Trim, GIB, MIB};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    History,
    Comparison,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Generated,
    Imported,
}
impl Filter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "Toutes les origines",
            Self::Generated => "Générées",
            Self::Imported => "Importées",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Recent,
    Name,
    Origin,
    Side,
    Players,
    Format,
    Bytes,
}

struct Draft {
    persistent: bool,
    budget: f64,
    gib: bool,
    by_count: bool,
    count: usize,
}

impl From<Limits> for Draft {
    fn from(limits: Limits) -> Self {
        let gib = limits.budget >= GIB && limits.budget % GIB == 0;
        Self {
            persistent: limits.persistent,
            budget: limits.budget as f64 / if gib { GIB } else { MIB } as f64,
            gib,
            by_count: limits.count.is_some(),
            count: limits.count.unwrap_or(200),
        }
    }
}
impl Draft {
    fn limits(&self) -> Limits {
        let unit = if self.gib { GIB } else { MIB };
        Limits {
            persistent: self.persistent,
            budget: (self.budget * unit as f64).round() as u64,
            count: self.by_count.then_some(self.count),
        }
    }
}

pub enum Action {
    Close,
    Show(Id),
    ArchiveCurrent,
    Export(Vec<Id>),
    ExportComparison,
}

pub struct Session {
    store: Store,
    pub comparison: ComparisonSlots,
    pub active: Option<Id>,
    page: Page,
    selected: Option<Id>,
    query: String,
    origin: Filter,
    pinned: bool,
    newest: bool,
    sort: Sort,
    selected_many: HashSet<Id>,
    storage_open: bool,
    rename: Option<(Id, String)>,
    remove_many: Option<Vec<Id>>,
    metadata: HashMap<Id, (usize, &'static str)>,
    draft: Draft,
    trim: Option<(Limits, Trim)>,
    notice: Option<String>,
    previews: HashMap<Id, TextureHandle>,
    detail_preview: Option<(Id, Option<crate::map_preview::PreviewMap>)>,
    map_preview: crate::map_preview::MapPreview,
    row_drag: Option<Id>,
    comparison_slot: usize,
    shared_camera: bool,
    cameras: [Option<(usize, Camera)>; 4],
    common: Option<(usize, Camera)>,
    // Reset a private camera when the slot itself changes.
    camera_ids: [Option<Id>; 4],
}

impl Session {
    pub fn new() -> Self {
        Self::with_store(Store::open())
    }

    #[cfg(test)]
    pub(crate) fn memory_test() -> Self {
        Self::with_store(Store::default())
    }

    fn with_store(store: Store) -> Self {
        let notice = store.status.clone();

        let draft = Draft::from(store.limits());
        let selected = store
            .entries()
            .iter()
            .max_by_key(|e| e.touched)
            .map(|e| e.id);
        Self {
            store,
            comparison: ComparisonSlots::default(),
            active: None,
            page: Page::History,
            selected,
            query: String::new(),
            origin: Filter::All,
            pinned: false,
            newest: true,
            sort: Sort::Recent,
            selected_many: selected.into_iter().collect(),
            storage_open: crate::appearance::read_ui_flag("session-storage", true),
            rename: None,
            remove_many: None,
            metadata: HashMap::new(),
            draft,
            trim: None,
            notice,
            previews: HashMap::new(),
            detail_preview: None,
            map_preview: crate::map_preview::MapPreview::new(
                crate::map_preview::PreviewOptions::new(Projection::Square, true),
            ),
            row_drag: None,
            comparison_slot: 0,
            shared_camera: true,
            cameras: [None; 4],
            common: None,
            camera_ids: [None; 4],
        }
    }

    pub fn archive(&mut self, image: &MapImage, recipe: String) {
        self.active = None;
        if let Some(snapshot) = Snapshot::from_image(image) {
            let entry = Entry::new(
                image.name.clone(),
                recipe,
                image.map.side(),
                snapshot,
                image.preview.clone(),
            );
            match self.store.insert(entry) {
                Ok(id) => {
                    self.active = Some(id);
                    self.selected = Some(id);
                    self.selected_many.clear();
                    self.selected_many.insert(id);
                    self.notice = self.store.status.clone();
                }
                Err(error) => {
                    self.notice = Some(format!("Carte affichée hors historique · {error}"))
                }
            }
        }
    }

    /// Archive a completed batch result without changing the visible map.
    pub(crate) fn archive_batch(
        &mut self,
        name: String,
        recipe: String,
        side: usize,
        snapshot: Snapshot,
        preview: Vec<u8>,
    ) -> Result<Id, String> {
        let result = self
            .store
            .insert(Entry::new(name, recipe, side, snapshot, preview));
        self.notice = self.store.status.clone();
        if self.active.is_some_and(|id| self.store.find(id).is_none()) {
            self.active = None;
        }
        result.map_err(|e| e.to_string())
    }

    pub(crate) fn batch_cached_id(&self, side: usize, recipe: &str) -> Option<Id> {
        self.store
            .entries()
            .iter()
            .rev()
            .find(|e| e.generated && e.side == side && e.recipe == recipe)
            .map(|e| e.id)
    }

    pub(crate) fn batch_cached_image(&self, id: Id, ctx: &Context) -> Result<MapImage, String> {
        let entry = self.store.find(id).ok_or("Carte introuvable.")?;
        self.store
            .load(id)
            .map_err(|e| e.to_string())?
            .restore(ctx, entry.name.clone())
    }

    pub(crate) fn contains(&self, id: Id) -> bool {
        self.store.find(id).is_some()
    }

    pub(crate) fn batch_slots(&self) -> [Option<Id>; 4] {
        self.store.slots()
    }

    pub(crate) fn batch_assign(&mut self, slot: usize, id: Id) -> Result<(), String> {
        self.store.assign(slot, Some(id)).map_err(|e| e.to_string())
    }

    pub(crate) fn export_items(
        &self,
        ids: &[Id],
        ctx: &Context,
    ) -> Result<Vec<crate::export_center::MapItem>, String> {
        ids.iter()
            .map(|&id| {
                let entry = self.store.find(id).ok_or("Carte introuvable.")?;
                let source = self.store.source(id).map_err(|e| e.to_string())?;
                let preview = self.store.preview(id).map_err(|e| e.to_string())?;
                crate::export_center::MapItem::new(
                    ctx,
                    entry.name.clone(),
                    source,
                    &preview,
                    THUMB_SIDE,
                )
            })
            .collect()
    }

    pub(crate) fn export_comparison_sources(
        &self,
    ) -> Result<Vec<(char, String, std::sync::Arc<Snapshot>)>, String> {
        let slots = self.store.slots();
        slots
            .iter()
            .enumerate()
            .filter_map(|(i, id)| id.map(|id| (i, id)))
            .map(|(i, id)| {
                let entry = self.store.find(id).ok_or("Carte introuvable.")?;
                let snapshot = self.store.load(id).map_err(|e| e.to_string())?;
                Ok((letter(i), entry.name.clone(), snapshot))
            })
            .collect()
    }

    pub fn restore(&mut self, id: Id, ctx: &Context) -> Result<MapImage, String> {
        let name = self
            .store
            .find(id)
            .ok_or("Carte introuvable.")?
            .name
            .clone();
        let image = self
            .store
            .load(id)
            .map_err(|e| e.to_string())?
            .restore(ctx, name)?;
        let result = self.store.touch(id);
        self.report(result);
        self.active = Some(id);
        Ok(image)
    }

    pub fn poll(&mut self, ctx: &Context, open: bool, chart_comparison: bool) {
        self.comparison.poll(
            ctx,
            &self.store,
            chart_comparison || (open && self.page == Page::Comparison),
        );
        self.metadata.retain(|id, _| self.store.find(*id).is_some());
        let slots = self.store.slots();
        for (i, slot) in slots.into_iter().enumerate() {
            if self.camera_ids[i] != slot {
                self.cameras[i] = None;
                self.camera_ids[i] = slot;
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, current: &MapImage) -> Option<Action> {
        self.map_preview.begin(ui.ctx());
        let mut action = None;
        ui.spacing_mut().interact_size.y = 32.0;
        ui.horizontal(|ui| {
            ui.heading("Settlers III MapGen");
            ui.separator();
            ui.strong(tr(ui, "Session"));
            if self.page == Page::Comparison {
                ui.heading(tr(ui, "Comparaison"));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tr(ui, "Fermer")).clicked() {
                    self.page = Page::History;
                    action = Some(Action::Close);
                }
                if self.page == Page::Comparison
                    && ui.button(tr(ui, "Exporter les analyses…")).clicked()
                {
                    action = Some(Action::ExportComparison);
                }
                if self.page == Page::History
                    && ui
                        .add_enabled(
                            !self.selected_many.is_empty(),
                            egui::Button::new(tr(ui, "Exporter la sélection…")),
                        )
                        .clicked()
                {
                    let ids = self
                        .store
                        .entries()
                        .iter()
                        .filter(|entry| self.selected_many.contains(&entry.id))
                        .map(|entry| entry.id)
                        .collect();
                    action = Some(Action::Export(ids));
                }
                if self.page == Page::Comparison
                    && ui.button(tr(ui, "Retour à l’historique")).clicked()
                {
                    self.page = Page::History;
                }
            });
        });
        ui.separator();
        if let Some(notice) = &self.notice {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading(tr(ui, "Comparaison"));
            if self.page == Page::History {
                let count = self.store.slots().into_iter().flatten().count();
                if ui
                    .add_enabled(
                        count >= 2,
                        egui::Button::new(tr(ui, "Comparer les cartes")).selected(true),
                    )
                    .clicked()
                {
                    self.page = Page::Comparison;
                    ui.ctx().request_repaint();
                }
                if ui
                    .add_enabled(count > 0, egui::Button::new(tr(ui, "Vider la comparaison")))
                    .clicked()
                {
                    let result = self.store.clear_slots();
                    self.report(result);
                }
            }
        });
        self.slots(ui);
        if self.page == Page::Comparison && self.store.slots().iter().flatten().count() < 2 {
            self.page = Page::History;
        }
        if self.page == Page::Comparison {
            self.compare(ui);
        } else {
            if let Some(next) = self.history(ui, current) {
                action = Some(next);
            }
        }
        self.drag_preview(ui.ctx());
        self.dialogs(ui.ctx());
        self.map_preview.finish(ui.ctx());
        action
    }

    fn preview(&mut self, ui: &mut egui::Ui, id: Id, size: f32) {
        if !self.previews.contains_key(&id) {
            if self.previews.len() >= 128 {
                self.previews.clear();
            }
            if let Ok(rgb) = self.store.preview(id) {
                let pixels = egui::ColorImage::from_rgb([THUMB_SIDE; 2], &rgb);
                self.previews.insert(
                    id,
                    ui.ctx().load_texture(
                        "session thumbnail",
                        pixels,
                        egui::TextureOptions::NEAREST,
                    ),
                );
            }
        }
        if let Some(texture) = self.previews.get(&id) {
            ui.add(egui::Image::new(texture).fit_to_exact_size(vec2(size, size)));
        } else {
            ui.allocate_space(vec2(size, size));
        }
    }

    fn slot_badge(ui: &mut egui::Ui, slot: usize) {
        let colors = [
            egui::Color32::from_rgb(136, 207, 242),
            egui::Color32::from_rgb(237, 181, 117),
            egui::Color32::from_rgb(198, 179, 241),
            egui::Color32::from_rgb(156, 207, 176),
        ];
        let (rect, _) = ui.allocate_exact_size(vec2(24.0, 23.0), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, colors[slot]);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            letter(slot).to_string(),
            egui::FontId::proportional(13.0),
            egui::Color32::from_rgb(20, 22, 24),
        );
    }

    fn slots(&mut self, ui: &mut egui::Ui) {
        let slots = self.store.slots();
        let width = ((ui.available_width() - 3.0 * ui.spacing().item_spacing.x) / 4.0).max(130.0);
        ui.horizontal(|ui| {
            for (i, id) in slots.into_iter().enumerate() {
                let slot_rect =
                    egui::Rect::from_min_size(ui.next_widget_position(), vec2(width, 62.0));
                let payload = egui::DragAndDrop::payload::<Id>(ui.ctx()).map(|id| *id);
                let target = payload.filter(|drag| {
                    Some(*drag) != id
                        && ui
                            .ctx()
                            .pointer_latest_pos()
                            .is_some_and(|p| slot_rect.contains(p))
                });
                let frame = egui::Frame::group(ui.style()).fill(if target.is_some() {
                    ui.visuals().selection.bg_fill
                } else {
                    ui.visuals().faint_bg_color
                });
                let response = ui.dnd_drop_zone::<Id, _>(frame, |ui| {
                    ui.set_width((width - 16.0).max(100.0));
                    ui.set_min_height(46.0);
                    ui.horizontal(|ui| {
                        Self::slot_badge(ui, i);
                        if let Some(drag) = target {
                            self.preview(ui, drag, 38.0);
                            let verb = if id.is_some() && slots.contains(&Some(drag)) {
                                "Permuter"
                            } else if id.is_some() {
                                "Remplacer"
                            } else {
                                "Affecter à"
                            };
                            ui.vertical(|ui| {
                                ui.set_width((width - 128.0).max(25.0));
                                ui.strong(format!("{} {}", tr(ui, verb), letter(i)));
                                if let Some(entry) = self.store.find(drag) {
                                    ui.add(egui::Label::new(&entry.name).truncate());
                                }
                            });
                        } else if let Some(id) = id {
                            let name = self
                                .store
                                .find(id)
                                .map(|entry| entry.name.clone())
                                .unwrap_or_default();
                            ui.dnd_drag_source(ui.id().with(("slot", i)), id, |ui| {
                                self.preview(ui, id, 38.0);
                                ui.vertical(|ui| {
                                    ui.set_width((width - 128.0).max(25.0));
                                    ui.add(
                                        egui::Label::new(RichText::new(&name).strong()).truncate(),
                                    )
                                    .on_hover_text(&name);
                                    if let Some(e) = self.store.find(id) {
                                        ui.small(format!(
                                            "{} × {}{}",
                                            e.side,
                                            e.side,
                                            if self.active == Some(id) {
                                                " · Affichée"
                                            } else {
                                                ""
                                            }
                                        ));
                                    }
                                });
                            });
                            if ui.button("×").on_hover_text(tr(ui, "Vider")).clicked() {
                                let result = self.store.assign(i, None);
                                self.report(result);
                            }
                        } else {
                            ui.weak(tr(ui, "Vide"));
                        }
                    });
                });
                if let Some(id) = response.1 {
                    let result = self.store.assign(i, Some(*id));
                    self.report(result);
                }
            }
        });
    }

    fn storage_block(&mut self, ui: &mut egui::Ui) {
        let height: f32 = if !self.storage_open {
            48.0
        } else if ui.available_width() >= 1000.0 {
            151.0
        } else {
            186.0
        };
        egui::TopBottomPanel::bottom("session storage block")
            .exact_height(height.min(ui.available_height().max(48.0) * 0.75))
            .frame(egui::Frame::group(ui.style()).inner_margin(egui::Margin::same(8)))
            .show_inside(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(if self.storage_open { "−" } else { "+" })
                        .clicked()
                    {
                        self.storage_open = !self.storage_open;
                        crate::appearance::write_ui_flag("session-storage", self.storage_open);
                    }
                    self.usage(ui);
                });
                if self.storage_open {
                    ui.add_space(4.0);
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .max_height(ui.available_height())
                        .id_salt("storage block scroll")
                        .show(ui, |ui| self.storage(ui));
                }
            });
    }

    fn drag_preview(&mut self, ctx: &Context) {
        let Some(id) = self.row_drag else {
            return;
        };
        if !ctx.input(|i| i.pointer.primary_down())
            || egui::DragAndDrop::payload::<Id>(ctx).is_none()
        {
            self.row_drag = None;
            return;
        }
        let Some(pointer) = ctx.pointer_latest_pos() else {
            return;
        };
        let Some(entry) = self.store.find(id) else {
            return;
        };
        let name = entry.name.clone();
        let side = entry.side;
        let screen = ctx.screen_rect();
        let pos = egui::pos2(
            (pointer.x + 14.0)
                .min(screen.right() - 380.0)
                .max(screen.left()),
            (pointer.y + 14.0)
                .min(screen.bottom() - 68.0)
                .max(screen.top()),
        );
        egui::Area::new(egui::Id::new("session drag preview"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        self.preview(ui, id, 48.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(300.0);
                            ui.add(egui::Label::new(RichText::new(&name).strong()).wrap());
                            ui.small(format!("{side} × {side}"));
                        });
                    });
                });
            });
    }

    fn sort_header(&mut self, ui: &mut egui::Ui, label: &str, sort: Sort, width: f32) {
        let active = self.sort == sort;
        let response = ui.add_sized(
            [width, 26.0],
            egui::Button::new(format!("{}    ", tr(ui, label))).selected(active),
        );
        let center = egui::pos2(response.rect.right() - 9.0, response.rect.center().y);
        let color = if active {
            ui.visuals().selection.stroke.color
        } else {
            ui.visuals().weak_text_color()
        };
        let triangle = |y: f32, down: bool| {
            let sign = if down { 1.0 } else { -1.0 };
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(center.x - 4.0, y - 2.5 * sign),
                    egui::pos2(center.x + 4.0, y - 2.5 * sign),
                    egui::pos2(center.x, y + 3.0 * sign),
                ],
                color,
                egui::Stroke::NONE,
            ));
        };
        if active {
            triangle(center.y, self.newest);
        } else {
            triangle(center.y - 4.0, false);
            triangle(center.y + 4.0, true);
        }
        if response.clicked() {
            if active {
                self.newest = !self.newest;
            } else {
                self.sort = sort;
                self.newest = true;
            }
        }
        if active {
            response.on_hover_text(tr(
                ui,
                if self.newest {
                    "Tri décroissant"
                } else {
                    "Tri croissant"
                },
            ));
        }
    }

    fn info(&mut self, id: Id) -> (usize, &'static str) {
        if let Some(info) = self.metadata.get(&id) {
            return *info;
        }
        let info = self
            .store
            .load(id)
            .ok()
            .and_then(|snapshot| {
                let format = match &*snapshot {
                    Snapshot::Imported(format, _) => format.extension(),
                    Snapshot::Generated(..) => "—",
                };
                snapshot
                    .map()
                    .ok()
                    .map(|map| (snapshot.starts(&map).len(), format))
            })
            .unwrap_or((0, "—"));
        self.metadata.insert(id, info);
        info
    }

    fn history(&mut self, ui: &mut egui::Ui, current: &MapImage) -> Option<Action> {
        let mut action = None;
        let query = self.query.trim().to_lowercase();
        let mut rows: Vec<_> = self
            .store
            .entries()
            .iter()
            .filter(|e| {
                (!self.pinned || e.pinned)
                    && (self.origin == Filter::All
                        || e.generated == (self.origin == Filter::Generated))
                    && (query.is_empty()
                        || e.name.to_lowercase().contains(&query)
                        || e.recipe.to_lowercase().contains(&query))
            })
            .map(|e| e.id)
            .collect();
        if matches!(self.sort, Sort::Players | Sort::Format) {
            for &id in &rows {
                self.info(id);
            }
        }
        rows.sort_by(|a, b| {
            let a = self.store.find(*a).unwrap();
            let b = self.store.find(*b).unwrap();
            let order = match self.sort {
                Sort::Recent => a.touched.cmp(&b.touched),
                Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                Sort::Origin => a.generated.cmp(&b.generated),
                Sort::Side => a.side.cmp(&b.side),
                Sort::Players => self.metadata[&a.id].0.cmp(&self.metadata[&b.id].0),
                Sort::Format => self.metadata[&a.id].1.cmp(self.metadata[&b.id].1),
                Sort::Bytes => a.bytes.cmp(&b.bytes),
            };
            order.then(a.id.cmp(&b.id))
        });
        if self.newest {
            rows.reverse();
        }
        self.selected_many.retain(|id| rows.contains(id));
        if !self.selected.is_some_and(|id| rows.contains(&id)) {
            self.selected = None;
        }
        let sidebar = (ui.available_width() * 0.345).clamp(260.0, 650.0);
        let width = (ui.available_width() - sidebar - 38.0).max(300.0);
        let detail_height = (ui.available_height() - 18.0).max(60.0);
        let column = if width >= 820.0 { 1.0 } else { 0.0 };
        let name_width = (width - 315.0 - 240.0 * column).clamp(85.0, 520.0);
        let slots = self.store.slots();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.heading(tr(ui, "Historique des cartes"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.weak(format!(
                            "{} {}",
                            self.store.entries().len(),
                            tr(ui, "cartes")
                        ));
                    });
                });
                let previous_filter = (
                    self.query.clone(),
                    self.origin,
                    self.pinned,
                    self.sort,
                    self.newest,
                );
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text(tr(ui, "Rechercher un nom, une graine…"))
                            .desired_width(220.0),
                    );
                    egui::ComboBox::from_id_salt("session origin")
                        .selected_text(tr(ui, self.origin.label()))
                        .show_ui(ui, |ui| {
                            for filter in [Filter::All, Filter::Generated, Filter::Imported] {
                                ui.selectable_value(
                                    &mut self.origin,
                                    filter,
                                    tr(ui, filter.label()),
                                );
                            }
                        });
                    ui.checkbox(&mut self.pinned, tr(ui, "Épinglées uniquement"));
                    if ui
                        .add(
                            egui::Button::new(tr(ui, "Les plus récentes"))
                                .selected(self.sort == Sort::Recent),
                        )
                        .clicked()
                    {
                        self.sort = Sort::Recent;
                        self.newest = true;
                    }
                    if self.active.is_none()
                        && ui.button(tr(ui, "Ajouter la carte affichée")).clicked()
                    {
                        action = Some(Action::ArchiveCurrent);
                    }
                });
                if previous_filter
                    != (
                        self.query.clone(),
                        self.origin,
                        self.pinned,
                        self.sort,
                        self.newest,
                    )
                {
                    ui.ctx().request_repaint();
                }
                self.storage_block(ui);
                let height = (ui.available_height() - 112.0).max(40.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_width((width - 16.0).max(284.0));
                        ui.horizontal(|ui| {
                            let mut all = !rows.is_empty()
                                && rows.iter().all(|id| self.selected_many.contains(id));
                            if ui.checkbox(&mut all, "").changed() {
                                if all {
                                    self.selected_many.extend(rows.iter().copied());
                                    self.selected = rows.first().copied();
                                } else {
                                    self.selected_many.clear();
                                    self.selected = None;
                                }
                            }
                            ui.add_space(40.0);
                            self.sort_header(ui, "Carte", Sort::Name, name_width);
                            self.sort_header(ui, "Taille", Sort::Side, 76.0);
                            if column > 0.0 {
                                self.sort_header(ui, "Joueurs", Sort::Players, 68.0);
                                self.sort_header(ui, "Format", Sort::Format, 68.0);
                                self.sort_header(ui, "Origine", Sort::Origin, 76.0);
                            }
                            self.sort_header(ui, "Taille disque", Sort::Bytes, 76.0);
                            ui.label("A–D");
                        });
                        ui.separator();
                        egui::ScrollArea::vertical()
                            .id_salt("session history rows")
                            .max_height(height)
                            .auto_shrink([false, false])
                            .show_rows(ui, 40.0, rows.len(), |ui, range| {
                                for i in range {
                                    let id = rows[i];
                                    let Some(e) = self.store.find(id) else {
                                        continue;
                                    };
                                    let (name, side, generated, bytes, pinned, touched) = (
                                        e.name.clone(),
                                        e.side,
                                        e.generated,
                                        e.bytes,
                                        e.pinned,
                                        e.touched,
                                    );
                                    let info = if column > 0.0 { self.info(id) } else { (0, "") };
                                    ui.push_id(id, |ui| {
                                        let selected = self.selected_many.contains(&id);
                                        let fill = if selected {
                                            ui.visuals().selection.bg_fill
                                        } else {
                                            ui.visuals().faint_bg_color
                                        };
                                        let row = egui::Frame::new()
                                            .fill(fill)
                                            .stroke(if self.row_drag == Some(id) {
                                                egui::Stroke::new(
                                                    1.0,
                                                    ui.visuals().selection.stroke.color,
                                                )
                                            } else {
                                                egui::Stroke::NONE
                                            })
                                            .corner_radius(3)
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.set_min_width((width - 32.0).max(260.0));
                                                    let mut checked = selected;
                                                    if ui.checkbox(&mut checked, "").changed() {
                                                        if checked {
                                                            self.selected_many.insert(id);
                                                            self.selected = Some(id);
                                                        } else {
                                                            self.selected_many.remove(&id);
                                                            self.selected = self
                                                                .selected_many
                                                                .iter()
                                                                .next()
                                                                .copied();
                                                        }
                                                    }
                                                    self.preview(ui, id, 40.0);
                                                    ui.vertical(|ui| {
                                                        ui.set_width(name_width);
                                                        ui.add(
                                                            egui::Label::new(
                                                                RichText::new(&name).strong(),
                                                            )
                                                            .truncate(),
                                                        )
                                                        .on_hover_text(&name);
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} · {}",
                                                                tr(
                                                                    ui,
                                                                    if generated {
                                                                        "Générée"
                                                                    } else {
                                                                        "Importée"
                                                                    }
                                                                ),
                                                                age(ui, touched)
                                                            ))
                                                            .small(),
                                                        );
                                                    });
                                                    ui.add_sized(
                                                        [76.0, 24.0],
                                                        egui::Label::new(format!(
                                                            "{side} × {side}"
                                                        )),
                                                    );
                                                    if column > 0.0 {
                                                        ui.add_sized(
                                                            [68.0, 24.0],
                                                            egui::Label::new(info.0.to_string()),
                                                        );
                                                        ui.add_sized(
                                                            [68.0, 24.0],
                                                            egui::Label::new(info.1.to_uppercase()),
                                                        );
                                                        ui.add_sized(
                                                            [76.0, 24.0],
                                                            egui::Label::new(tr(
                                                                ui,
                                                                if generated {
                                                                    "Générée"
                                                                } else {
                                                                    "Importée"
                                                                },
                                                            )),
                                                        );
                                                    }
                                                    ui.add_sized(
                                                        [76.0, 24.0],
                                                        egui::Label::new(volume(bytes)),
                                                    );
                                                    if let Some(slot) =
                                                        slots.iter().position(|s| *s == Some(id))
                                                    {
                                                        Self::slot_badge(ui, slot);
                                                    }
                                                    if pinned {
                                                        ui.label("▣")
                                                            .on_hover_text(tr(ui, "Épinglée"));
                                                    }
                                                });
                                            });
                                        let rect = egui::Rect::from_min_max(
                                            row.response.rect.min + vec2(29.0, 0.0),
                                            row.response.rect.max,
                                        );
                                        let click = ui.interact(
                                            rect,
                                            ui.id().with("choose history row"),
                                            Sense::click_and_drag(),
                                        );
                                        if click.drag_started() {
                                            click.dnd_set_drag_payload(id);
                                            self.row_drag = Some(id);
                                        }
                                        if click.clicked() {
                                            let modifiers = ui.input(|i| i.modifiers);
                                            if modifiers.shift {
                                                if let Some(anchor) = self.selected.and_then(|id| {
                                                    rows.iter().position(|r| *r == id)
                                                }) {
                                                    self.selected_many.extend(
                                                        rows[anchor.min(i)..=anchor.max(i)]
                                                            .iter()
                                                            .copied(),
                                                    );
                                                } else {
                                                    self.selected_many.insert(id);
                                                }
                                            } else if modifiers.command {
                                                if !self.selected_many.insert(id) {
                                                    self.selected_many.remove(&id);
                                                }
                                            } else {
                                                self.selected_many.clear();
                                                self.selected_many.insert(id);
                                            }
                                            self.selected = if self.selected_many.contains(&id) {
                                                Some(id)
                                            } else {
                                                self.selected_many.iter().next().copied()
                                            };
                                        }
                                        if click.double_clicked() {
                                            action = Some(Action::Show(id));
                                        }
                                        click.context_menu(|ui| {
                                            if ui.button(tr(ui, "Afficher sur la carte")).clicked()
                                            {
                                                action = Some(Action::Show(id));
                                                ui.close_menu();
                                            }
                                            if ui.button(tr(ui, "Renommer…")).clicked() {
                                                self.rename = Some((id, name.clone()));
                                                ui.close_menu();
                                            }
                                            if ui
                                                .button(tr(
                                                    ui,
                                                    if pinned {
                                                        "Désépingler"
                                                    } else {
                                                        "Épingler"
                                                    },
                                                ))
                                                .clicked()
                                            {
                                                let result = self.store.pin(id);
                                                self.report(result);
                                                ui.close_menu();
                                            }
                                            self.assignment_buttons(ui, id);
                                            if ui
                                                .add_enabled(
                                                    !pinned && !slots.contains(&Some(id)),
                                                    egui::Button::new(tr(
                                                        ui,
                                                        "Retirer de l’historique",
                                                    )),
                                                )
                                                .clicked()
                                            {
                                                self.remove_many = Some(vec![id]);
                                                ui.close_menu();
                                            }
                                        });
                                    });
                                }
                                if rows.is_empty() {
                                    ui.weak(tr(ui, "Aucune carte dans cette liste."));
                                }
                            });
                        ui.horizontal(|ui| {
                            ui.weak(format!("{} / {}", rows.len(), self.store.entries().len()));
                            if self.selected_many.len() > 1
                                && ui.button(tr(ui, "Effacer la sélection")).clicked()
                            {
                                self.selected_many.clear();
                                self.selected = None;
                            }
                        });
                    });
                });
            });
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(sidebar);
                    egui::ScrollArea::vertical()
                        .max_height(detail_height)
                        .id_salt("session selection")
                        .show(ui, |ui| {
                            if self.selected_many.len() > 1 {
                                ui.heading(format!(
                                    "{} {}",
                                    self.selected_many.len(),
                                    tr(ui, "cartes sélectionnées")
                                ));
                                let ids: Vec<_> = self.selected_many.iter().copied().collect();
                                for &id in ids.iter().take(8) {
                                    if let Some(e) = self.store.find(id) {
                                        let name = e.name.clone();
                                        ui.horizontal(|ui| {
                                            self.preview(ui, id, 42.0);
                                            ui.add(egui::Label::new(name).truncate());
                                        });
                                    }
                                }
                                if ids.len() > 8 {
                                    ui.weak(format!("+ {}", ids.len() - 8));
                                }
                                for (pinned, label) in [
                                    (true, "Épingler la sélection"),
                                    (false, "Désépingler la sélection"),
                                ] {
                                    if ui
                                        .add_sized(
                                            [ui.available_width(), 34.0],
                                            egui::Button::new(tr(ui, label)),
                                        )
                                        .clicked()
                                    {
                                        let result = self.store.set_pinned(&ids, pinned);
                                        self.report(result);
                                    }
                                }
                                let removable = ids.iter().all(|id| {
                                    self.store.find(*id).is_some_and(|e| !e.pinned)
                                        && !slots.contains(&Some(*id))
                                });
                                if ui
                                    .add_enabled(
                                        removable,
                                        egui::Button::new(tr(ui, "Retirer la sélection")),
                                    )
                                    .clicked()
                                {
                                    self.remove_many = Some(ids);
                                }
                            } else if let Some(id) = self.selected {
                                if let Some(next) = self.entry_details(ui, id, current) {
                                    action = Some(next);
                                }
                            } else {
                                ui.label(tr(ui, "Sélectionne une carte."));
                            }
                        });
                });
            });
        });
        if !ui.ctx().wants_keyboard_input() && self.selected_many.len() == 1 {
            if let Some(id) = self.selected {
                if ui.input(|i| i.key_pressed(egui::Key::F2)) {
                    if let Some(e) = self.store.find(id) {
                        self.rename = Some((id, e.name.clone()));
                    }
                }
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    action = Some(Action::Show(id));
                }
            }
        }
        action
    }

    fn assignment_buttons(&mut self, ui: &mut egui::Ui, id: Id) {
        ui.label(tr(ui, "Affecter à la comparaison"));
        let slots = self.store.slots();
        ui.horizontal(|ui| {
            let width = ((ui.available_width() - 3.0 * ui.spacing().item_spacing.x) / 4.0)
                .clamp(35.0, 160.0);
            for i in 0..4 {
                if ui
                    .add_sized(
                        [width, 32.0],
                        egui::Button::new(letter(i).to_string()).selected(slots[i] == Some(id)),
                    )
                    .clicked()
                {
                    let result = self.store.assign(i, Some(id));
                    self.report(result);
                }
            }
        });
    }

    pub fn close_preview(&mut self) {
        self.map_preview.close();
    }
    pub fn show_pinned_preview(&mut self, ctx: &Context) {
        self.map_preview.show_pinned(ctx);
    }

    fn detail_preview(&mut self, ui: &mut egui::Ui, id: Id, size: f32, title: &str) {
        if self.detail_preview.as_ref().map(|(cached, _)| *cached) != Some(id) {
            let preview = self.store.load(id).ok().and_then(|snapshot| {
                let map = snapshot.map().ok()?;
                let side = map.side();
                let raster = egui::ColorImage::from_rgb([side; 2], &map.global_rgb());
                Some(crate::map_preview::PreviewMap {
                    id,
                    title: title.to_owned(),
                    side,
                    texture: ui.ctx().load_texture(
                        "session detail map",
                        raster,
                        egui::TextureOptions::LINEAR,
                    ),
                    starts: snapshot.starts(&map),
                })
            });
            self.detail_preview = Some((id, preview));
        }
        if let Some((_, Some(map))) = &self.detail_preview {
            let mut map = map.clone();
            map.title = title.to_owned();
            let (rect, response) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 2., ui.visuals().extreme_bg_color);
            self.map_preview.thumbnail(ui, rect, response, map);
        } else {
            self.preview(ui, id, size);
        }
    }

    fn entry_details(&mut self, ui: &mut egui::Ui, id: Id, _current: &MapImage) -> Option<Action> {
        let e = self.store.find(id)?.clone();
        ui.heading(tr(ui, "Carte sélectionnée"));
        ui.heading(&e.name);
        let (players, format) = self.info(id);
        ui.label(format!(
            "{} × {} · {} {}",
            e.side,
            e.side,
            players,
            tr(ui, "Joueurs")
        ));
        ui.horizontal_wrapped(|ui| self.map_preview.options.controls(ui));
        let remaining = ui.ctx().screen_rect().bottom() - ui.cursor().top();
        let recipe_space = if e.recipe.is_empty() { 0.0 } else { 95.0 };
        let preview_size = (ui.available_width() * 0.70)
            .min((remaining - 218.0 - recipe_space).max(90.0))
            .clamp(90.0, 440.0);
        ui.horizontal_top(|ui| {
            self.detail_preview(ui, id, preview_size, &e.name);
            ui.vertical(|ui| {
                if self.active == Some(id) {
                    ui.strong(tr(ui, "Carte affichée"));
                }
                ui.label(tr(
                    ui,
                    if e.generated {
                        "Générée"
                    } else {
                        "Importée"
                    },
                ));
                ui.label(format.to_uppercase());
                ui.label(volume(e.bytes));
                if let Some(slot) = self
                    .store
                    .slots()
                    .iter()
                    .position(|assigned| *assigned == Some(id))
                {
                    ui.add_space(8.0);
                    ui.label(tr(ui, "Comparaison"));
                    Self::slot_badge(ui, slot);
                }
            });
        });
        if ui
            .add_sized(
                [ui.available_width(), 36.0],
                egui::Button::new(tr(ui, "Afficher sur la carte")).selected(true),
            )
            .clicked()
        {
            return Some(Action::Show(id));
        }
        ui.horizontal(|ui| {
            let width = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).max(100.0);
            if ui
                .add_sized([width, 32.0], egui::Button::new(tr(ui, "Renommer…")))
                .clicked()
            {
                self.rename = Some((id, e.name.clone()));
            }
            if ui
                .add_sized(
                    [width, 32.0],
                    egui::Button::new(tr(
                        ui,
                        if e.pinned {
                            "Désépingler"
                        } else {
                            "Épingler"
                        },
                    )),
                )
                .clicked()
            {
                let result = self.store.pin(id);
                self.report(result);
            }
        });
        self.assignment_buttons(ui, id);
        if let Some((summary, details)) = e.recipe.split_once('\n') {
            ui.strong(tr(ui, "Réglages de cette carte"));
            ui.label(summary);
            ui.collapsing(tr(ui, "Civilisations et équipes"), |ui| {
                ui.label(details);
            });
        } else if !e.recipe.is_empty() {
            ui.strong(tr(ui, "Réglages de cette carte"));
            ui.label(&e.recipe);
        }
        if ui
            .add_enabled(
                !e.pinned && !self.store.slots().contains(&Some(id)),
                egui::Button::new(tr(ui, "Retirer de l’historique")),
            )
            .clicked()
        {
            self.remove_many = Some(vec![id]);
        }
        None
    }

    fn dialogs(&mut self, ctx: &Context) {
        if let Some((id, mut name)) = self.rename.take() {
            let mut close = false;
            let mut apply = false;
            egui::Window::new(crate::appearance::Language::current(ctx).text("Renommer…"))
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    let edit = ui.text_edit_singleline(&mut name);
                    if !edit.has_focus() && !ui.memory(|m| m.any_popup_open()) {
                        edit.request_focus();
                    }
                    ui.horizontal(|ui| {
                        close = ui.button(tr(ui, "Annuler")).clicked()
                            || ui.input(|i| i.key_pressed(egui::Key::Escape));
                        apply = ui
                            .add_enabled(
                                !name.trim().is_empty(),
                                egui::Button::new(tr(ui, "Enregistrer")),
                            )
                            .clicked()
                            || (edit.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                && !name.trim().is_empty());
                    });
                });
            if apply {
                let result = self.store.rename(id, name.clone());
                let ok = result.is_ok();
                self.report(result);
                if !ok {
                    self.rename = Some((id, name));
                }
            } else if !close {
                self.rename = Some((id, name));
            }
        }
        if let Some(ids) = self.remove_many.take() {
            let mut close = false;
            let mut apply = false;
            egui::Window::new(
                crate::appearance::Language::current(ctx).text("Retirer de l’historique"),
            )
            .collapsible(false)
            .show(ctx, |ui| {
                ui.label(format!("{} {}", ids.len(), tr(ui, "cartes à retirer")));
                ui.horizontal(|ui| {
                    close = ui.button(tr(ui, "Annuler")).clicked();
                    apply = ui.button(tr(ui, "Retirer")).clicked();
                });
            });
            if apply {
                let result = self.store.remove_many(&ids);
                if result.is_ok() {
                    if self.active.is_some_and(|id| ids.contains(&id)) {
                        self.active = None;
                    }
                    self.selected_many.retain(|id| !ids.contains(id));
                    self.selected = self.selected_many.iter().next().copied();
                }
                self.report(result);
            } else if !close {
                self.remove_many = Some(ids);
            }
        }
    }

    fn usage(&self, ui: &mut egui::Ui) {
        let used = self.store.used();
        let limits = self.store.limits();
        ui.strong(tr(ui, "Stockage local"));
        ui.label(format!("{} / {}", volume(used), volume(limits.budget)));
        ui.add(
            egui::ProgressBar::new((used as f64 / limits.budget.max(1) as f64).min(1.0) as f32)
                .desired_width(148.0)
                .desired_height(11.0),
        );
        let pinned = self
            .store
            .entries()
            .iter()
            .filter(|entry| entry.pinned)
            .count();
        ui.weak(format!(
            "{} {} · {pinned} {} · {} {}",
            self.store.entries().len(),
            tr(ui, "cartes"),
            tr(ui, "épinglées"),
            self.store.slots().iter().flatten().count(),
            tr(ui, "comparées")
        ));
    }

    fn storage(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut self.draft.persistent,
                tr(ui, "Conserver les nouvelles cartes après fermeture"),
            )
            .on_hover_text(tr(ui, "Les cartes déjà archivées restent disponibles."));
            ui.separator();
            ui.label(tr(ui, "Budget disque"));
            ui.add(
                egui::DragValue::new(&mut self.draft.budget)
                    .speed(0.1)
                    .range(0.01..=1_000_000.0),
            );
            let before = self.draft.gib;
            egui::ComboBox::from_id_salt("session storage unit")
                .selected_text(if self.draft.gib { "Gio" } else { "Mio" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.draft.gib, false, "Mio");
                    ui.selectable_value(&mut self.draft.gib, true, "Gio");
                });
            if before != self.draft.gib {
                if self.draft.gib {
                    self.draft.budget /= 1024.0;
                } else {
                    self.draft.budget *= 1024.0;
                }
            }
            ui.checkbox(
                &mut self.draft.by_count,
                tr(ui, "Limiter aussi le nombre de cartes"),
            );
            ui.add_enabled(
                self.draft.by_count,
                egui::DragValue::new(&mut self.draft.count).range(1..=usize::MAX),
            );
        });
        ui.horizontal_wrapped(|right| {
            if right
                .add_sized(
                    [128.0, 30.0],
                    egui::Button::new(tr(right, "Appliquer")).selected(true),
                )
                .on_hover_text(tr(
                    right,
                    "Les cartes libres les moins récemment consultées sont retirées en premier.",
                ))
                .clicked()
            {
                let limits = self.draft.limits();
                match self.store.plan(limits, self.active) {
                    Ok(plan) if plan.ids.is_empty() => {
                        let result = self.store.apply(limits, &plan, self.active);
                        self.report(result);
                        self.trim = None;
                    }
                    Ok(plan) => self.trim = Some((limits, plan)),
                    Err(error) => {
                        self.notice = Some(error.to_string());
                        self.trim = None;
                    }
                }
            }
            if right
                .add(egui::Button::new(tr(
                    right,
                    "Vider les cartes non protégées",
                )))
                .clicked()
            {
                let ids: Vec<_> = self
                    .store
                    .entries()
                    .iter()
                    .filter(|e| !e.pinned && !self.store.slots().contains(&Some(e.id)))
                    .map(|e| e.id)
                    .collect();
                if !ids.is_empty() {
                    self.remove_many = Some(ids);
                }
            }
            right
                .weak(tr(right, "Cartes épinglées ou comparées protégées."))
                .on_hover_text(tr(
                    right,
                    "Les cartes épinglées ou affectées à la comparaison sont protégées.",
                ));
        });
        if self
            .trim
            .as_ref()
            .is_some_and(|(limits, _)| *limits != self.draft.limits())
        {
            self.trim = None;
        }
        if let Some((limits, plan)) = &self.trim {
            let mut apply = false;
            let mut cancel = false;
            egui::Window::new(tr(ui, "Confirmer la réduction"))
                .collapsible(false)
                .show(ui.ctx(), |ui| {
                    ui.label(format!(
                        "{} {} · {} {}",
                        plan.ids.len(),
                        tr(ui, "cartes à retirer"),
                        volume(plan.bytes),
                        tr(ui, "à libérer")
                    ));
                    ui.horizontal(|ui| {
                        cancel = ui.button(tr(ui, "Annuler")).clicked();
                        apply = ui.button(tr(ui, "Appliquer la réduction")).clicked();
                    });
                });
            if apply {
                let result = self.store.apply(*limits, plan, self.active);
                self.report(result);
            }
            if apply || cancel {
                self.trim = None;
            }
        }
    }

    fn compare(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        let slots = self.store.slots();
        if !ui.ctx().wants_keyboard_input() {
            for (i, key) in [egui::Key::A, egui::Key::B, egui::Key::C, egui::Key::D]
                .into_iter()
                .enumerate()
            {
                if slots[i].is_some() && ui.input(|input| input.key_pressed(key)) {
                    self.comparison_slot = i;
                }
            }
        }
        if slots[self.comparison_slot.min(3)].is_none() {
            self.comparison_slot = slots.iter().position(Option::is_some).unwrap_or(0);
        }
        ui.horizontal(|ui| {
            ui.label(tr(ui, "Carte affichée"));
            for (i, _) in slots.iter().enumerate().filter(|(_, s)| s.is_some()) {
                ui.selectable_value(&mut self.comparison_slot, i, letter(i).to_string());
            }
            ui.checkbox(&mut self.shared_camera, tr(ui, "Cadrage commun"));
            if ui.button(tr(ui, "Recentrer")).clicked() {
                if self.shared_camera {
                    self.common = None;
                } else {
                    self.cameras[self.comparison_slot] = None;
                }
            }
        });
        for (letter, error) in self.comparison.failures() {
            ui.colored_label(ui.visuals().warn_fg_color, format!("{letter} · {error}"));
        }
        let height = (ui.available_height() - 34.0).max(310.0);
        ui.columns(2, |cols| {
            let [left, right] = cols else { return };
            let (response, painter) =
                left.allocate_painter(vec2(left.available_width(), height), Sense::drag());
            let rect = response.rect;
            painter.rect_filled(rect, 4, ui_background(left));
            if let Some((texture, side)) = self.comparison.image(self.comparison_slot, left.ctx()) {
                let camera = if self.shared_camera {
                    &mut self.common
                } else {
                    &mut self.cameras[self.comparison_slot]
                };
                let (previous, camera) = camera
                    .get_or_insert_with(|| (side, Camera::fit(rect, side, Projection::Square)));
                if *previous != side {
                    camera.retarget(*previous, side);
                    *previous = side;
                }
                camera.pan(response.drag_delta(), Projection::Square);
                if let Some(pointer) = response.hover_pos() {
                    let scroll = left.input(|input| input.smooth_scroll_delta.y);
                    if scroll != 0.0 {
                        camera.zoom((scroll * 0.004).exp(), pointer, rect, Projection::Square);
                    }
                }
                draw_raster(
                    &painter.with_clip_rect(rect),
                    rect,
                    camera,
                    Projection::Square,
                    side,
                    texture,
                );
            } else {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    tr(
                        left,
                        if self.comparison.loading() {
                            "Analyse de la carte…"
                        } else {
                            "Vide"
                        },
                    ),
                    egui::FontId::proportional(14.0),
                    left.visuals().weak_text_color(),
                );
            }
            right.heading(tr(right, "Mesures comparées"));
            let maps = self.comparison.maps();
            if maps.len() >= 2 && !self.comparison.loading() {
                let figure = chart_data::comparison(maps.iter().map(|(_, _, stats)| *stats));
                right.weak(tr(right, figure.note));
                let row_height =
                    ((height - 100.0) / figure.groups.len().max(1) as f32).clamp(34.0, 78.0);
                chart_view::comparison_chart_spaced(right, &figure, &maps, row_height);
                right.horizontal_wrapped(|ui| {
                    for (label, color) in figure.legend {
                        ui.label(RichText::new("■").color(color));
                        ui.label(tr(ui, label));
                    }
                });
            } else if self.comparison.loading() {
                right.spinner();
            } else {
                right.label(tr(right, "Affecte au moins deux cartes dans Session."));
            }
        });
    }

    fn report<T>(&mut self, result: std::io::Result<T>) {
        self.notice = result
            .err()
            .map(|error| error.to_string())
            .or_else(|| self.store.status.clone());
    }
}

fn ui_background(ui: &egui::Ui) -> egui::Color32 {
    ui.visuals().extreme_bg_color
}
fn volume(bytes: u64) -> String {
    if bytes >= GIB {
        format!("{:.2} Gio", bytes as f64 / GIB as f64).replace('.', ",")
    } else {
        format!("{:.1} Mio", bytes as f64 / MIB as f64).replace('.', ",")
    }
}
fn age(ui: &egui::Ui, unix_seconds: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let elapsed = now.saturating_sub(unix_seconds);
    match elapsed {
        0..=59 => tr(ui, "À l’instant").into(),
        60..=3599 => format!("{} min", elapsed / 60),
        3600..=86399 => format!("{} h", elapsed / 3600),
        _ => format!("{} {}", elapsed / 86400, tr(ui, "j")),
    }
}
