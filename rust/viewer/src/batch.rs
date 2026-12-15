//! Independent, sequential generation of up to four map variants.
use std::{
    hash::BuildHasher,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui::{self, vec2, Context, TextureHandle, Ui, ViewportId};
use mapgen_edm::relief::{
    DepartureMode, EngineMode, Geography, MirrorMode, PlayableMap, SIZES_AND_PLAYERS,
};

use crate::{
    appearance::{icon, tr, Language, Sprites},
    aux_window::AuxWindow,
    camera::{Camera, Projection},
    configurations::Settings,
    draw_raster,
    generation::{
        available_departures, choice, describe, field, request_from_settings, GEOGRAPHIES,
    },
    relief_view::NATIONS,
    session::{Id, Session, Snapshot},
    MapImage,
};

const CAPACITY: usize = 4;

#[derive(Clone)]
struct ResultMap {
    id: Option<Id>,
    name: String,
    recipe: String,
    side: usize,
    snapshot: Snapshot,
    preview: Vec<u8>,
    texture: TextureHandle,
    starts: Vec<(usize, (u32, u32))>,
    cached: bool,
    notice: Option<String>,
}

impl ResultMap {
    fn new(image: MapImage, recipe: String, id: Option<Id>, cached: bool) -> Self {
        let snapshot = Snapshot::from_image(&image).expect("generated map has a snapshot");
        let starts = snapshot.starts(&image.map);
        Self {
            id,
            name: image.name,
            side: image.map.side(),
            snapshot,
            recipe,
            preview: image.preview,
            texture: image.texture,
            starts,
            cached,
            notice: None,
        }
    }

    fn archive(&mut self, session: &mut Session) -> Result<Id, String> {
        if let Some(id) = self.id.filter(|id| session.contains(*id)) {
            return Ok(id);
        }
        // An identical result may already have been re-archived by another row.
        if let Some(id) = session.batch_cached_id(self.side, &self.recipe) {
            self.id = Some(id);
            return Ok(id);
        }
        let id = session.archive_batch(
            self.name.clone(),
            self.recipe.clone(),
            self.side,
            self.snapshot.clone(),
            self.preview.clone(),
        )?;
        self.id = Some(id);
        Ok(id)
    }
}

enum Status {
    Ready,
    Queued,
    Running,
    Complete(ResultMap),
    Failed(String),
    Cancelled,
}

struct Row {
    settings: Settings,
    status: Status,
}

struct Pending {
    row: usize,
    name: String,
    recipe: String,
    receiver: Receiver<Result<PlayableMap, String>>,
}

#[derive(Clone, Copy)]
pub(crate) enum Action {
    Close,
    OpenSession,
    Show(usize),
    Assign(usize, usize),
}

pub(crate) struct Batch {
    pub window: AuxWindow,
    base: Settings,
    rows: [Row; CAPACITY],
    count: usize,
    common_seed: u32,
    projection: Projection,
    show_starts: bool,
    details: bool,
    pending: Option<Pending>,
}

impl Batch {
    pub fn new(base: Settings, projection: Projection, show_starts: bool) -> Self {
        Self {
            window: AuxWindow::new("geometry-batch", [1260., 760.], [820., 500.]),
            rows: std::array::from_fn(|_| Row {
                settings: base.clone(),
                status: Status::Ready,
            }),
            common_seed: base.seed.expect("batch requires a seed"),
            base,
            count: CAPACITY,
            projection,
            show_starts,
            details: false,
            pending: None,
        }
    }

    pub fn running(&self) -> bool {
        self.pending.is_some()
            || self.rows[..self.count]
                .iter()
                .any(|r| matches!(r.status, Status::Queued))
    }

    fn start(&mut self, ctx: &Context) {
        for row in &mut self.rows[..self.count] {
            row.status = Status::Queued;
        }
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    pub fn cancel(&mut self) {
        for row in &mut self.rows[..self.count] {
            if matches!(row.status, Status::Queued) {
                row.status = Status::Cancelled;
            }
        }
    }

    fn close(&mut self, ctx: &Context) -> Option<Action> {
        if self.running() {
            self.cancel();
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.request_repaint_of(ViewportId::ROOT);
            None
        } else {
            Some(Action::Close)
        }
    }

    pub fn poll(&mut self, ctx: &Context, session: &mut Session) {
        if let Some(pending) = &self.pending {
            let result = match pending.receiver.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("La génération a été interrompue.".into()),
            };
            let pending = self.pending.take().unwrap();
            self.rows[pending.row].status =
                match result.and_then(|map| MapImage::generated(ctx, pending.name, map)) {
                    Ok(image) => {
                        let mut result = ResultMap::new(image, pending.recipe, None, false);
                        match session.archive_batch(
                            result.name.clone(),
                            result.recipe.clone(),
                            result.side,
                            result.snapshot.clone(),
                            result.preview.clone(),
                        ) {
                            Ok(id) => result.id = Some(id),
                            Err(error) => result.notice = Some(error),
                        }
                        Status::Complete(result)
                    }
                    Err(error) => Status::Failed(error),
                };
            ctx.request_repaint_of(self.window.id());
        }
        let Some(index) = self.rows[..self.count]
            .iter()
            .position(|r| matches!(r.status, Status::Queued))
        else {
            return;
        };
        let request = request_from_settings(&self.rows[index].settings);
        let (name, recipe) = describe(&request);
        // Cache identity is the exact generation recipe, including all effective
        // choices and the map size. Names and display projection are independent.
        let local = self.rows.iter().find_map(|row| match &row.status {
            Status::Complete(result) if result.side == request.side && result.recipe == recipe => {
                Some(result.clone())
            }
            _ => None,
        });
        let cached = local.or_else(|| {
            let id = session.batch_cached_id(request.side, &recipe)?;
            session
                .batch_cached_image(id, ctx)
                .ok()
                .map(|image| ResultMap::new(image, recipe.clone(), Some(id), true))
        });
        if let Some(mut result) = cached {
            result.cached = true;
            self.rows[index].status = Status::Complete(result);
            ctx.request_repaint_of(ViewportId::ROOT);
            ctx.request_repaint_of(self.window.id());
            return;
        }

        let (sender, receiver) = mpsc::channel();
        let repaint = ctx.clone();
        match thread::Builder::new()
            .name("batch generation".into())
            .spawn(move || {
                let _ = sender.send(request.generate());
                repaint.request_repaint_of(ViewportId::ROOT);
            }) {
            Ok(_) => {
                self.rows[index].status = Status::Running;
                self.pending = Some(Pending {
                    row: index,
                    name,
                    recipe,
                    receiver,
                });
            }
            Err(error) => {
                self.rows[index].status = Status::Failed(error.to_string());
                ctx.request_repaint_of(ViewportId::ROOT);
            }
        }
        ctx.request_repaint_of(self.window.id());
    }

    fn result_mut(&mut self, row: usize) -> Result<&mut ResultMap, String> {
        match &mut self.rows[row].status {
            Status::Complete(result) => Ok(result),
            _ => Err("Carte indisponible.".into()),
        }
    }

    pub fn display(
        &mut self,
        row: usize,
        session: &mut Session,
        ctx: &Context,
    ) -> Result<MapImage, String> {
        let result = self.result_mut(row)?;
        if let Ok(id) = result.archive(session) {
            result.notice = None;
            if let Ok(image) = session.restore(id, ctx) {
                return Ok(image);
            }
        }
        // Even when history reaches its limit, the window owns its results.
        session.active = None;
        result.snapshot.restore(ctx, result.name.clone())
    }

    pub fn assign(&mut self, row: usize, slot: usize, session: &mut Session) {
        if let Ok(result) = self.result_mut(row) {
            result.notice = result
                .archive(session)
                .and_then(|id| session.batch_assign(slot, id))
                .err();
        }
    }

    pub fn show(&mut self, ctx: &Context, session: &Session, sprites: &Sprites) -> Option<Action> {
        if ctx.input(|i| i.viewport().close_requested()) {
            return self.close(ctx);
        }
        let running = self.running();
        let mut action = None;
        egui::TopBottomPanel::top("batch settings").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!running, |ui| {
                    field(ui, tr(ui, "Nombre de cartes"), |ui| {
                        ui.add(egui::DragValue::new(&mut self.count).range(1..=CAPACITY));
                    });
                    field(ui, "", |ui| {
                        if ui.button(tr(ui, "Nouveaux seeds")).clicked() {
                            for row in &mut self.rows[..self.count] {
                                row.settings.seed = Some(random_seed(row.settings.seed.unwrap()));
                            }
                        }
                    });
                    field(ui, tr(ui, "Seed commun"), |ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [115., 27.],
                                egui::DragValue::new(&mut self.common_seed).range(0..=u32::MAX),
                            );
                            if dice(ui, sprites) {
                                self.common_seed = random_seed(self.common_seed);
                            }
                            if ui.button(tr(ui, "Appliquer à tous")).clicked() {
                                for row in &mut self.rows {
                                    row.settings.seed = Some(self.common_seed);
                                }
                            }
                        });
                    });
                });
                ui.separator();
                field(ui, tr(ui, "Aperçus"), |ui| {
                    ui.horizontal(|ui| {
                        for (projection, texture, label) in [
                            (
                                Projection::Square,
                                &sprites.projection_square,
                                "Carte carrée",
                            ),
                            (
                                Projection::Oblique,
                                &sprites.projection_oblique,
                                "Carte en parallélogramme",
                            ),
                        ] {
                            if ui
                                .add(
                                    egui::Button::image(icon(texture))
                                        .selected(self.projection == projection),
                                )
                                .on_hover_text(tr(ui, label))
                                .clicked()
                            {
                                self.projection = projection;
                            }
                        }
                    });
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(tr(ui, "Base à l’ouverture"));
                let request = request_from_settings(&self.base);
                let (_, recipe) = describe(&request);
                ui.label(recipe.split(" · Seed").next().unwrap_or(&recipe));
                ui.weak(tr(ui, "Civilisations et équipes communes"));
                if ui.button(tr(ui, "Détails…")).clicked() {
                    self.details = !self.details;
                }
            });
            if self.details {
                ui.label(format!(
                    "{} : {}",
                    tr(ui, "Nombre d’équipes"),
                    self.base.random_team_count
                ));
                ui.horizontal_wrapped(|ui| {
                    for i in 0..20 {
                        let nation = NATIONS
                            .iter()
                            .find(|(n, _)| *n == self.base.nations[i])
                            .unwrap()
                            .1;
                        let team = match self.base.teams[i] {
                            -1 => "?".into(),
                            0 => "—".into(),
                            n => n.to_string(),
                        };
                        ui.small(format!("J{} · {} / {team}", i + 1, tr(ui, nation)));
                    }
                });
            }
        });
        egui::TopBottomPanel::bottom("batch actions").show(ctx, |ui| {
            let rows = &self.rows[..self.count];
            let completed = rows
                .iter()
                .filter(|r| matches!(r.status, Status::Complete(_)))
                .count();
            let cached = rows
                .iter()
                .filter(|r| matches!(&r.status, Status::Complete(m) if m.cached))
                .count();
            let failed = rows
                .iter()
                .filter(|r| matches!(r.status, Status::Failed(_)))
                .count();
            let cancelled = rows
                .iter()
                .filter(|r| matches!(r.status, Status::Cancelled))
                .count();
            ui.horizontal_wrapped(|ui| {
                ui.label(format!(
                    "{completed}/{} {} · {cached} {} · {failed} {} · {cancelled} {}",
                    self.count,
                    tr(ui, "terminées"),
                    tr(ui, "cache"),
                    tr(ui, "échecs"),
                    tr(ui, "annulées")
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !running,
                            egui::Button::new(tr(ui, "Générer le lot"))
                                .fill(ui.visuals().selection.bg_fill),
                        )
                        .clicked()
                    {
                        self.start(ctx);
                    }
                    let queued = self.rows[..self.count]
                        .iter()
                        .any(|r| matches!(r.status, Status::Queued));
                    if ui
                        .add_enabled(queued, egui::Button::new(tr(ui, "Annuler en attente")))
                        .clicked()
                    {
                        self.cancel();
                    }
                    if ui.button(tr(ui, "Fermer")).clicked() {
                        action = self.close(ctx);
                    }
                    if ui.button(tr(ui, "Ouvrir Session")).clicked() {
                        action = Some(Action::OpenSession);
                    }
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (index, row) in self.rows[..self.count].iter_mut().enumerate() {
                        ui.push_id(index, |ui| {
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.horizontal_top(|ui| {
                                    let width = (ui.available_width() - 146.).max(200.);
                                    ui.allocate_ui_with_layout(
                                        vec2(width, 0.),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            ui.set_width(width);
                                            ui.strong(format!("{} {}", tr(ui, "Carte"), index + 1));
                                            ui.add_enabled_ui(!running, |ui| {
                                                row_controls(ui, &mut row.settings, sprites)
                                            });
                                            ui.horizontal_wrapped(|ui| {
                                                let result = match &row.status {
                                                    Status::Complete(result) => Some(result),
                                                    _ => None,
                                                };
                                                let id = result.and_then(|r| {
                                                    r.id.filter(|id| session.contains(*id)).or_else(
                                                        || {
                                                            session
                                                                .batch_cached_id(r.side, &r.recipe)
                                                        },
                                                    )
                                                });
                                                if ui
                                                    .add_enabled(
                                                        result.is_some(),
                                                        egui::Button::new(tr(ui, "Afficher")),
                                                    )
                                                    .clicked()
                                                {
                                                    action = Some(Action::Show(index));
                                                }
                                                for (slot, assigned) in
                                                    session.batch_slots().iter().enumerate()
                                                {
                                                    let selected = id.is_some() && *assigned == id;
                                                    if ui
                                                        .add_enabled(
                                                            result.is_some(),
                                                            egui::Button::new(
                                                                ((b'A' + slot as u8) as char)
                                                                    .to_string(),
                                                            )
                                                            .selected(selected),
                                                        )
                                                        .on_hover_text(tr(
                                                            ui,
                                                            "Affecter à la comparaison",
                                                        ))
                                                        .clicked()
                                                    {
                                                        action = Some(Action::Assign(index, slot));
                                                    }
                                                }
                                                status_label(ui, row, (width - 220.).max(120.));
                                            });
                                        },
                                    );
                                    let (rect, response) = ui.allocate_exact_size(
                                        vec2(136., 106.),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().rect_filled(
                                        rect,
                                        2.,
                                        ui.visuals().extreme_bg_color,
                                    );
                                    if let Status::Complete(result) = &row.status {
                                        draw_preview(
                                            ui,
                                            rect,
                                            result,
                                            self.projection,
                                            self.show_starts,
                                            false,
                                        );
                                        response.on_hover_ui(|ui| {
                                            ui.strong(&result.name);
                                            let (large, _) = ui.allocate_exact_size(
                                                vec2(300., 220.),
                                                egui::Sense::hover(),
                                            );
                                            draw_preview(
                                                ui,
                                                large,
                                                result,
                                                self.projection,
                                                self.show_starts,
                                                true,
                                            );
                                        });
                                    } else {
                                        ui.painter().text(
                                            rect.center(),
                                            egui::Align2::CENTER_CENTER,
                                            tr(ui, "Aperçu"),
                                            egui::FontId::proportional(12.),
                                            ui.visuals().weak_text_color(),
                                        );
                                    }
                                });
                            });
                        });
                        ui.add_space(3.);
                    }
                });
        });
        action
    }
}

fn dice(ui: &mut Ui, sprites: &Sprites) -> bool {
    ui.add(egui::Button::image(icon(&sprites.dice)))
        .on_hover_text(tr(ui, "Nouveau seed"))
        .clicked()
}
fn random_seed(old: u32) -> u32 {
    std::collections::hash_map::RandomState::new().hash_one(old) as u32
}

fn row_controls(ui: &mut Ui, settings: &mut Settings, sprites: &Sprites) {
    let lang = Language::current(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        field(ui, tr(ui, "Mode"), |ui| {
            choice(
                ui,
                "engine",
                96.,
                &mut settings.engine,
                &[
                    (EngineMode::Classic, "Classique"),
                    (EngineMode::Upgraded, "Amélioré"),
                ],
                lang,
            );
        });
        field(ui, tr(ui, "Archétype"), |ui| {
            if choice(
                ui,
                "geography",
                150.,
                &mut settings.geography,
                &GEOGRAPHIES,
                lang,
            ) {
                settings.departure = DepartureMode::Automatic;
                settings.mirror = MirrorMode::None;
            }
        });
        field(ui, tr(ui, "Départs"), |ui| {
            choice(
                ui,
                "departure",
                108.,
                &mut settings.departure,
                &available_departures(settings.geography),
                lang,
            );
        });
        field(ui, tr(ui, "Miroir"), |ui| {
            ui.add_enabled_ui(!matches!(settings.geography, Geography::Islands(_)), |ui| {
                choice(
                    ui,
                    "mirror",
                    90.,
                    &mut settings.mirror,
                    &[
                        (MirrorMode::None, "Aucun"),
                        (MirrorMode::Long, "Axe long"),
                        (MirrorMode::Short, "Axe court"),
                        (MirrorMode::Both, "Les deux"),
                    ],
                    lang,
                );
            });
        });
        field(ui, tr(ui, "Taille"), |ui| {
            egui::ComboBox::from_id_salt("size")
                .width(64.)
                .selected_text(settings.side.to_string())
                .show_ui(ui, |ui| {
                    for (side, limit) in SIZES_AND_PLAYERS {
                        if ui
                            .selectable_value(&mut settings.side, side, side.to_string())
                            .changed()
                        {
                            settings.count = settings.count.min(limit);
                        }
                    }
                });
        });
        field(ui, tr(ui, "Joueurs"), |ui| {
            let limit = SIZES_AND_PLAYERS[(settings.side - 256) / 64].1;
            ui.add_sized(
                [48., 27.],
                egui::DragValue::new(&mut settings.count).range(2..=limit),
            );
        });
        field(ui, tr(ui, "Seed"), |ui| {
            ui.horizontal(|ui| {
                let seed = settings.seed.as_mut().unwrap();
                ui.add_sized([108., 27.], egui::DragValue::new(seed).range(0..=u32::MAX));
                if dice(ui, sprites) {
                    *seed = random_seed(*seed);
                }
            });
        });
    });
}

fn draw_preview(
    ui: &Ui,
    rect: egui::Rect,
    result: &ResultMap,
    projection: Projection,
    show_starts: bool,
    large: bool,
) {
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 2., ui.visuals().extreme_bg_color);
    // Fit with 4 points of margin, using the same affine projection as the main map.
    let camera = Camera::fit(rect.expand(12.), result.side, projection);
    draw_raster(
        &painter,
        rect,
        &camera,
        projection,
        result.side,
        &result.texture,
    );
    if show_starts {
        if large {
            crate::draw_starts(
                &painter,
                rect,
                &camera,
                projection,
                result.side,
                result.starts.iter().copied(),
                &[],
            );
        } else {
            for &(slot, (x, y)) in &result.starts {
                let (r, g, b) = crate::PLAYER_COLORS[slot % crate::PLAYER_COLORS.len()];
                let p = camera.screen(egui::pos2(x as f32 + 0.5, y as f32 + 0.5), rect, projection);
                painter.circle(
                    p,
                    2.8,
                    egui::Color32::from_rgb(r, g, b),
                    egui::Stroke::new(0.8, egui::Color32::BLACK),
                );
            }
        }
    }
}

fn status_label(ui: &mut Ui, row: &Row, width: f32) {
    let fill = match &row.status {
        Status::Complete(result) if result.cached => ui.visuals().selection.bg_fill,
        Status::Complete(_) => egui::Color32::from_rgba_unmultiplied(45, 150, 72, 80),
        Status::Failed(_) => egui::Color32::from_rgba_unmultiplied(180, 55, 55, 75),
        Status::Running => egui::Color32::from_rgba_unmultiplied(75, 130, 175, 65),
        _ => ui.visuals().faint_bg_color,
    };
    egui::Frame::new()
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.set_width((width - 12.).max(28.));
            ui.horizontal_wrapped(|ui| match &row.status {
                Status::Ready => {
                    ui.weak(tr(ui, "Prête"));
                }
                Status::Queued => {
                    ui.weak(tr(ui, "En attente"));
                }
                Status::Running => {
                    ui.spinner();
                    ui.label(tr(ui, "Génération en cours…"));
                }
                Status::Cancelled => {
                    ui.weak(tr(ui, "Annulée"));
                }
                Status::Failed(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, tr(ui, "Échec"))
                        .on_hover_text(error);
                }
                Status::Complete(result) => {
                    ui.label(tr(
                        ui,
                        if result.cached {
                            "Réutilisée depuis le cache"
                        } else {
                            "Terminée"
                        },
                    ));
                    let (_, recipe) = describe(&request_from_settings(&row.settings));
                    if result.recipe != recipe || result.side != row.settings.side {
                        ui.weak(tr(ui, "Résultat précédent"))
                            .on_hover_text(&result.recipe);
                    }
                    if let Some(error) = &result.notice {
                        ui.colored_label(ui.visuals().warn_fg_color, tr(ui, "Hors historique"))
                            .on_hover_text(error);
                    }
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> Batch {
        let mut settings = crate::generation::Generation::default().configuration(true);
        settings.side = 256;
        settings.count = 2;
        Batch::new(settings, Projection::Oblique, true)
    }

    fn finish(batch: &mut Batch, ctx: &Context, session: &mut Session) {
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while batch.running() {
            batch.poll(ctx, session);
            assert!(std::time::Instant::now() < limit, "batch failed to finish");
            thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn identical_requests_share_result_and_slot_identity() {
        let ctx = Context::default();
        let mut session = Session::memory_test();
        let mut batch = setup();
        batch.start(&ctx);
        finish(&mut batch, &ctx, &mut session);
        let ids: Vec<_> = batch
            .rows
            .iter()
            .map(|r| match &r.status {
                Status::Complete(m) => m.id.unwrap(),
                _ => panic!("expected generation success"),
            })
            .collect();
        assert!(ids.iter().all(|id| *id == ids[0]));
        assert!(matches!(&batch.rows[0].status, Status::Complete(m) if !m.cached));
        assert!(batch.rows[1..]
            .iter()
            .all(|r| matches!(&r.status, Status::Complete(m) if m.cached)));
        assert!(session.active.is_none());
        batch.assign(0, 1, &mut session);
        assert_eq!(session.batch_slots()[1], Some(ids[0]));
        batch.assign(1, 2, &mut session);
        assert_eq!(session.batch_slots()[1], None);
        assert_eq!(session.batch_slots()[2], Some(ids[0]));
        let image = batch.display(3, &mut session, &ctx).unwrap();
        assert_eq!(image.map.side(), 256);
        assert_eq!(session.active, Some(ids[0]));
        batch.projection = Projection::Square;
        assert_eq!(session.batch_slots()[2], Some(ids[0]));
        // A second batch can reuse the archived request, including the same seed.
        let mut second = setup();
        second.count = 1;
        second.start(&ctx);
        finish(&mut second, &ctx, &mut session);
        assert!(
            matches!(&second.rows[0].status, Status::Complete(m) if m.cached && m.id==Some(ids[0]))
        );
    }

    #[test]
    fn cancelling_pending_rows_does_not_discard_current_result() {
        let ctx = Context::default();
        let mut session = Session::memory_test();
        let mut batch = setup();
        batch.start(&ctx);
        batch.poll(&ctx, &mut session);
        assert!(matches!(batch.rows[0].status, Status::Running));
        batch.cancel();
        finish(&mut batch, &ctx, &mut session);
        assert!(matches!(batch.rows[0].status, Status::Complete(_)));
        assert!(batch.rows[1..]
            .iter()
            .all(|r| matches!(r.status, Status::Cancelled)));
        assert!(session.active.is_none());
    }

    #[test]
    fn request_identity_uses_effective_settings_and_size_is_separate() {
        let mut batch = setup();
        let base = batch.rows[0].settings.clone();
        let (_, recipe) = describe(&request_from_settings(&base));
        batch.rows[1].settings.nations[0] = 0;
        assert_ne!(
            recipe,
            describe(&request_from_settings(&batch.rows[1].settings)).1
        );
        batch.rows[2].settings.seed = Some(1);
        assert_ne!(
            recipe,
            describe(&request_from_settings(&batch.rows[2].settings)).1
        );
        assert!(batch.rows[0].settings == base);
        assert!(batch.base == base);
    }
}
