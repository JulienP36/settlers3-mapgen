mod comparison;
mod snapshot;
mod store;

use std::collections::HashMap;

use eframe::egui::{self, vec2, Context, RichText, Sense, TextureHandle};

use crate::{
    appearance::tr,
    camera::{Camera, Projection},
    chart_data, chart_view, draw_raster, MapImage,
};
use comparison::letter;
pub use comparison::ComparisonSlots;
pub use snapshot::thumbnail;
use snapshot::{Snapshot, THUMB_SIDE};
use store::{Entry, Id, Limits, Store, Trim, GIB, MIB};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    History,
    Comparison,
    Storage,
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
    extended: bool,
    draft: Draft,
    trim: Option<(Limits, Trim)>,
    remove: Option<Id>,
    notice: Option<String>,
    previews: HashMap<Id, TextureHandle>,
    comparison_slot: usize,
    shared_camera: bool,
    cameras: [Option<(usize, Camera)>; 4],
    common: Option<(usize, Camera)>,
    // Reset a private camera when the slot itself changes.
    camera_ids: [Option<Id>; 4],
}

impl Session {
    pub fn new() -> Self {
        let store = Store::open();
        let notice = store.status.clone();
        let extended = store.slots()[2..].iter().any(Option::is_some);
        let draft = Draft::from(store.limits());
        Self {
            store,
            comparison: ComparisonSlots::default(),
            active: None,
            page: Page::History,
            selected: None,
            query: String::new(),
            origin: Filter::All,
            pinned: false,
            newest: true,
            extended,
            draft,
            trim: None,
            remove: None,
            notice,
            previews: HashMap::new(),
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
                    self.notice = self.store.status.clone();
                }
                Err(error) => {
                    self.notice = Some(format!("Carte affichée hors historique · {error}"))
                }
            }
        }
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
        let slots = self.store.slots();
        for (i, slot) in slots.into_iter().enumerate() {
            if self.camera_ids[i] != slot {
                self.cameras[i] = None;
                self.camera_ids[i] = slot;
            }
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, current: &MapImage) -> Option<Action> {
        let mut action = None;
        let fg = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(222, 230, 235)
        } else {
            egui::Color32::from_rgb(36, 44, 49)
        };
        ui.visuals_mut().override_text_color = Some(fg);
        ui.horizontal(|ui| {
            ui.heading("Settlers III MapGen");
            ui.separator();
            ui.strong(tr(ui, "Session"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(tr(ui, "Retour à la carte")).clicked() {
                    action = Some(Action::Close);
                }
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            for (page, name) in [
                (Page::History, "Historique"),
                (Page::Comparison, "Comparaison"),
                (Page::Storage, "Stockage"),
            ] {
                if ui
                    .selectable_label(self.page == page, tr(ui, name))
                    .clicked()
                {
                    self.page = page;
                    ui.ctx().request_repaint();
                }
            }
        });
        if let Some(notice) = &self.notice {
            ui.colored_label(ui.visuals().warn_fg_color, notice);
        }
        match self.page {
            Page::History => {
                if let Some(next) = self.history(ui, current) {
                    action = Some(next);
                }
            }
            Page::Comparison => {
                self.slots(ui);
                self.compare(ui);
            }
            Page::Storage => self.storage(ui),
        }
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

    fn slots(&mut self, ui: &mut egui::Ui) {
        let slots = self.store.slots();
        let count = if self.extended { 4 } else { 2 };
        ui.horizontal_wrapped(|ui| {
            for (i, id) in slots.into_iter().take(count).enumerate() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(letter(i).to_string());
                        if let Some(id) = id {
                            let name = self
                                .store
                                .find(id)
                                .map_or("", |entry| &entry.name)
                                .to_owned();
                            self.preview(ui, id, 34.0);
                            let name_label =
                                ui.add_sized([128.0, 23.0], egui::Label::new(&name).truncate());
                            name_label.on_hover_text(name);
                            if ui
                                .small_button("×")
                                .on_hover_text(tr(ui, "Vider"))
                                .clicked()
                            {
                                let result = self.store.assign(i, None);
                                self.report(result);
                            }
                        } else {
                            ui.weak(tr(ui, "Vide"));
                        }
                    });
                });
            }
            if !self.extended && ui.button(tr(ui, "+ Ajouter C et D")).clicked() {
                self.extended = true;
            }
        });
    }

    fn history(&mut self, ui: &mut egui::Ui, current: &MapImage) -> Option<Action> {
        ui.heading(tr(ui, "Historique des cartes"));
        self.slots(ui);
        let count = self.store.slots().into_iter().flatten().count();
        if ui
            .add_enabled(count >= 2, egui::Button::new(tr(ui, "Comparer les cartes")))
            .clicked()
        {
            self.page = Page::Comparison;
            ui.ctx().request_repaint();
        }
        ui.separator();
        let mut available = None;
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(tr(ui, "Rechercher un nom, une graine…"))
                    .desired_width(246.0),
            );
            egui::ComboBox::from_id_salt("session origin")
                .selected_text(tr(ui, self.origin.label()))
                .show_ui(ui, |ui| {
                    for filter in [Filter::All, Filter::Generated, Filter::Imported] {
                        ui.selectable_value(&mut self.origin, filter, tr(ui, filter.label()));
                    }
                });
            ui.checkbox(&mut self.pinned, tr(ui, "Épinglées uniquement"));
            egui::ComboBox::from_id_salt("session sort")
                .selected_text(tr(
                    ui,
                    if self.newest {
                        "Les plus récentes"
                    } else {
                        "Les plus anciennes"
                    },
                ))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.newest, true, tr(ui, "Les plus récentes"));
                    ui.selectable_value(&mut self.newest, false, tr(ui, "Les plus anciennes"));
                });
            if self.active.is_none() && ui.button(tr(ui, "Ajouter la carte affichée")).clicked() {
                available = Some(Action::ArchiveCurrent);
            }
        });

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
            .map(|e| (e.id, e.touched))
            .collect();
        rows.sort_by_key(|&(id, touched)| (touched, id));
        if self.newest {
            rows.reverse();
        }
        if !rows.iter().any(|row| Some(row.0) == self.selected) {
            self.selected = rows.first().map(|row| row.0);
        }
        let sidebar = 252.0;
        let width = (ui.available_width() - sidebar - 20.0).max(340.0);
        let height = (ui.available_height() - 48.0).max(220.0);
        let slots = self.store.slots();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.add_space(51.0);
                    ui.strong(tr(ui, "Carte"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.weak(tr(ui, "Comparaison"));
                        ui.add_space(40.0);
                        ui.weak(tr(ui, "Taille"));
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("session history rows")
                    .max_height(height)
                    .auto_shrink([false, false])
                    .show_rows(ui, 48.0, rows.len(), |ui, range| {
                        for i in range {
                            let id = rows[i].0;
                            let Some(e) = self.store.find(id) else {
                                continue;
                            };
                            let (name, side, generated, size, pinned, touched) = (
                                e.name.clone(),
                                e.side,
                                e.generated,
                                e.bytes,
                                e.pinned,
                                e.touched,
                            );
                            ui.push_id(id, |ui| {
                                let selected = self.selected == Some(id);
                                let fill = if selected {
                                    ui.visuals().selection.bg_fill
                                } else if i % 2 == 0 {
                                    ui.visuals().faint_bg_color
                                } else {
                                    egui::Color32::TRANSPARENT
                                };
                                let row =
                                    egui::Frame::new()
                                        .fill(fill)
                                        .corner_radius(3)
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                self.preview(ui, id, 42.0);
                                                ui.vertical(|ui| {
                                                    ui.set_width((width - 205.0).max(140.0));
                                                    ui.add(
                                                        egui::Label::new(
                                                            RichText::new(&name).strong(),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(&name);
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{side} × {side} · {} · {}",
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
                                                    [56.0, 22.0],
                                                    egui::Label::new(volume(size)),
                                                );
                                                let slot =
                                                    slots.iter().position(|&s| s == Some(id));
                                                ui.add_sized(
                                                    [24.0, 22.0],
                                                    egui::Label::new(
                                                        slot.map_or(String::new(), |i| {
                                                            letter(i).to_string()
                                                        }),
                                                    ),
                                                );
                                                if pinned {
                                                    ui.label("▣").on_hover_text(tr(ui, "Épinglée"));
                                                }
                                            });
                                        });
                                let click = ui.interact(
                                    row.response.rect,
                                    ui.id().with("choose history row"),
                                    Sense::click(),
                                );
                                if click.clicked() {
                                    self.selected = Some(id);
                                }
                                if click.double_clicked() {
                                    available = Some(Action::Show(id));
                                }
                            });
                        }
                        if rows.is_empty() {
                            ui.weak(tr(ui, "Aucune carte dans cette liste."));
                        }
                    });
                ui.weak(format!("{} / {}", rows.len(), self.store.entries().len()));
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(sidebar);
                self.usage(ui);
                if ui.button(tr(ui, "Réglages de stockage")).clicked() {
                    self.page = Page::Storage;
                }
                ui.separator();
                if let Some(id) = self.selected {
                    if let Some(action) = self.entry_details(ui, id, current) {
                        available = Some(action);
                    }
                }
            });
        });
        available
    }

    fn entry_details(&mut self, ui: &mut egui::Ui, id: Id, current: &MapImage) -> Option<Action> {
        let e = self.store.find(id)?.clone();
        ui.heading(&e.name);
        if self.active == Some(id) {
            ui.weak(tr(ui, "Carte affichée"));
        } else {
            ui.weak(format!("{} × {}", e.side, e.side));
        }
        self.preview(ui, id, 100.0);
        if !e.recipe.is_empty() {
            ui.collapsing(tr(ui, "Réglages de cette carte"), |ui| {
                ui.label(&e.recipe);
            });
        } else if e.name == current.name {
            ui.label(format!("{} × {}", current.map.side(), current.map.side()));
        }
        if ui.button(tr(ui, "Afficher sur la carte")).clicked() {
            return Some(Action::Show(id));
        }
        egui::ComboBox::from_id_salt("session assignment")
            .selected_text(tr(ui, "Affecter à…"))
            .show_ui(ui, |ui| {
                for i in 0..if self.extended { 4 } else { 2 } {
                    let current_name = self.store.slots()[i]
                        .and_then(|id| self.store.find(id))
                        .map_or_else(|| tr(ui, "Vide"), |entry| &entry.name);
                    if ui
                        .button(format!("{} · {current_name}", letter(i)))
                        .clicked()
                    {
                        let result = self.store.assign(i, Some(id));
                        self.report(result);
                        ui.close_menu();
                    }
                }
            });
        if ui
            .button(tr(
                ui,
                if e.pinned {
                    "Désépingler"
                } else {
                    "Épingler"
                },
            ))
            .clicked()
        {
            let result = self.store.pin(id);
            self.report(result);
        }
        let removable = !e.pinned && !self.store.slots().contains(&Some(id));
        if ui
            .add_enabled(
                removable,
                egui::Button::new(tr(ui, "Retirer de l’historique")),
            )
            .clicked()
        {
            self.remove = Some(id);
        }
        if self.remove == Some(id) {
            ui.label(tr(ui, "Retirer cette carte de l’historique ?"));
            ui.horizontal(|ui| {
                if ui.button(tr(ui, "Annuler")).clicked() {
                    self.remove = None;
                }
                if ui.button(tr(ui, "Retirer")).clicked() {
                    let result = self.store.remove(id);
                    if result.is_ok() && self.active == Some(id) {
                        self.active = None;
                    }
                    self.report(result);
                    self.remove = None;
                }
            });
        }
        None
    }

    fn usage(&self, ui: &mut egui::Ui) {
        let used = self.store.used();
        let limits = self.store.limits();
        ui.strong(tr(ui, "Stockage local"));
        ui.label(format!("{} / {}", volume(used), volume(limits.budget)));
        ui.add(
            egui::ProgressBar::new((used as f64 / limits.budget.max(1) as f64).min(1.0) as f32)
                .desired_width(200.0),
        );
        let pinned = self
            .store
            .entries()
            .iter()
            .filter(|entry| entry.pinned)
            .count();
        ui.weak(format!(
            "{} {} · {pinned} {}",
            self.store.entries().len(),
            tr(ui, "cartes"),
            tr(ui, "épinglées")
        ));
    }

    fn storage(&mut self, ui: &mut egui::Ui) {
        ui.heading(tr(ui, "Stockage de l’historique"));
        ui.separator();
        ui.columns(2, |cols| {
            let [left, right] = cols else { return };
            left.strong(tr(left, "Conservation"));
            left.checkbox(
                &mut self.draft.persistent,
                tr(left, "Conserver les nouvelles cartes après fermeture"),
            );
            left.weak(tr(left, "Les cartes déjà archivées restent disponibles."));
            left.add_space(12.0);
            left.label(tr(left, "Budget disque"));
            left.horizontal(|ui| {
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
            });
            left.checkbox(
                &mut self.draft.by_count,
                tr(left, "Limiter aussi le nombre de cartes"),
            );
            if self.draft.by_count {
                left.add(egui::DragValue::new(&mut self.draft.count).range(1..=usize::MAX));
            }
            left.add_space(12.0);
            left.label(tr(
                left,
                "Les cartes épinglées ou affectées à la comparaison sont protégées.",
            ));
            left.weak(tr(
                left,
                "Les cartes libres les moins récemment consultées sont retirées en premier.",
            ));
            if left.button(tr(left, "Appliquer")).clicked() {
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
            self.usage(right);
            right.add_space(16.0);
            right.strong(tr(right, "Au prochain démarrage"));
            right.label(tr(
                right,
                "Une carte archivée retrouve exactement son contenu.",
            ));
            right.label(tr(
                right,
                "Une nouvelle génération utilise le moteur installé.",
            ));
            right.weak(tr(
                right,
                "Un format d’archive incompatible est conservé sur le disque.",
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
            ui.separator();
            ui.strong(tr(ui, "Confirmer la réduction"));
            ui.label(format!(
                "{} {} · {} {}",
                plan.ids.len(),
                tr(ui, "cartes à retirer"),
                volume(plan.bytes),
                tr(ui, "à libérer")
            ));
            let mut apply = false;
            let mut cancel = false;
            ui.horizontal(|ui| {
                cancel = ui.button(tr(ui, "Annuler")).clicked();
                apply = ui.button(tr(ui, "Appliquer la réduction")).clicked();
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
                chart_view::comparison_chart(right, &figure, &maps);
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
