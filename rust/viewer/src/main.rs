#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod analysis_view;
mod appearance;
mod aux_window;
mod batch;
mod camera;
mod chart_data;
mod chart_view;
mod configurations;
mod custom;
mod departure_view;
mod export_center;
mod export_report;
mod file_dialog;
mod generation;
mod heatmap;
mod island_view;
mod map_preview;
mod mining_view;
mod relief_view;
mod session;

use std::{
    cell::OnceCell,
    fs,
    path::Path,
    sync::{mpsc, Arc},
};

use eframe::egui::{
    self, epaint::Vertex, pos2, vec2, Color32, Context, Mesh, Pos2, Rect, Sense, Stroke,
    TextureHandle, TextureOptions,
};
use mapgen_edm::Map;

use analysis_view::{Layer, Panel};
use appearance::{icon, tr, Appearance, Language, Sprites};
use camera::{Camera, Projection};
use custom::Custom;
use departure_view::{DepartureView, Filter};
use generation::Generation;
use heatmap::HeatmapView;
use island_view::IslandView;
use mapgen_edm::{
    analysis::MapStats,
    export::{ExportFormat, ExportGoods, ExportSlot},
    relief::{placed_start_checks, PlacedStartCheck, PlayableMap},
};
use mining_view::{ChartView, HighlightCache, MapHighlight, MapScope};
use relief_view::ReliefView;

const REFERENCE: &[u8] =
    include_bytes!("../../../tests/fixtures/imported_goods_r49/1-768-Echappee.edm");
const REFERENCE_NAME: &str = "1-768-Echappee.edm";
const PLAYER_COLORS: [(u8, u8, u8); 20] = [
    (205, 30, 16),
    (30, 110, 205),
    (215, 210, 32),
    (44, 160, 72),
    (210, 118, 24),
    (25, 190, 190),
    (200, 40, 190),
    (72, 68, 76),
    (238, 238, 228),
    (45, 55, 205),
    (168, 85, 30),
    (92, 98, 104),
    (150, 60, 185),
    (35, 120, 45),
    (215, 165, 170),
    (115, 195, 135),
    (165, 35, 65),
    (180, 125, 195),
    (205, 180, 135),
    (125, 160, 205),
];

#[derive(Clone)]
struct GeneratedData {
    goods: ExportGoods,
    slots: Vec<ExportSlot>,
    checks: Vec<GenerationCheck>,
}

#[derive(Clone)]
struct GenerationCheck {
    label: String,
    passed: bool,
}

enum Analysis {
    Idle,
    Pending(mpsc::Receiver<Arc<MapStats>>),
    Ready(Arc<MapStats>),
    Failed,
}

type StartReport = Result<Vec<PlacedStartCheck>, String>;

#[derive(Default)]
enum StartChecks {
    #[default]
    Idle,
    Pending(mpsc::Receiver<StartReport>),
    Ready(StartReport),
}

struct MapImage {
    name: String,
    map: Arc<Map>,
    texture: TextureHandle,
    generated: Option<GeneratedData>,
    imported: Option<(ExportFormat, Arc<[u8]>)>,
    stats: Analysis,
    preview: Vec<u8>,
    height: OnceCell<TextureHandle>,
    resources: OnceCell<TextureHandle>,
    paths: OnceCell<TextureHandle>,
    crops: OnceCell<TextureHandle>,
    territories: OnceCell<TextureHandle>,
    heatmap: HeatmapView,
    departures: DepartureView,
    starts: StartChecks,
    highlight: HighlightCache,
}

impl MapImage {
    fn load(
        ctx: &Context,
        bytes: Arc<[u8]>,
        name: String,
        format: ExportFormat,
    ) -> Result<Self, String> {
        let map = Map::from_bytes(&bytes).map_err(|error| error.to_string())?;
        let mut image = Self::new(ctx, map, name, None)?;
        image.imported = Some((format, bytes));
        Ok(image)
    }

    fn generated(ctx: &Context, name: String, result: PlayableMap) -> Result<Self, String> {
        Self::new(
            ctx,
            result.map,
            name,
            Some(GeneratedData {
                goods: result.goods,
                slots: result.slots,
                checks: result
                    .checks
                    .into_iter()
                    .map(|check| GenerationCheck {
                        label: check.label.into(),
                        passed: check.passed,
                    })
                    .collect(),
            }),
        )
    }

    fn new(
        ctx: &Context,
        map: Map,
        name: String,
        generated: Option<GeneratedData>,
    ) -> Result<Self, String> {
        Self::new_shared(ctx, Arc::new(map), name, generated)
    }

    fn new_shared(
        ctx: &Context,
        map: Arc<Map>,
        name: String,
        generated: Option<GeneratedData>,
    ) -> Result<Self, String> {
        let side = map.side();
        if side == 0 || side > ctx.input(|input| input.max_texture_side) {
            return Err(format!("Dimension non affichable ({side} × {side})"));
        }
        let rgb = map.global_rgb();
        let preview = session::thumbnail(&rgb, side);
        let image = egui::ColorImage::from_rgb([side, side], &rgb);
        let texture = ctx.load_texture(&name, image, TextureOptions::NEAREST);
        Ok(Self {
            name,
            map,
            texture,
            generated,
            imported: None,
            stats: Analysis::Idle,
            preview,
            height: OnceCell::new(),
            resources: OnceCell::new(),
            paths: OnceCell::new(),
            crops: OnceCell::new(),
            territories: OnceCell::new(),
            heatmap: HeatmapView::default(),
            departures: DepartureView::default(),
            starts: StartChecks::default(),
            highlight: HighlightCache::default(),
        })
    }

    fn texture(
        &self,
        layer: Layer,
        filter: Filter,
        heatmap_filter: usize,
        ctx: &Context,
    ) -> &TextureHandle {
        match layer {
            Layer::Global => &self.texture,
            Layer::Departures => self.departures.texture(filter).unwrap_or(&self.texture),
            Layer::Height => self.height.get_or_init(|| layer.texture(&self.map, ctx)),
            Layer::Resources => self.resources.get_or_init(|| layer.texture(&self.map, ctx)),
            Layer::Paths => self.paths.get_or_init(|| layer.texture(&self.map, ctx)),
            Layer::Crops => self.crops.get_or_init(|| layer.texture(&self.map, ctx)),
            Layer::Territories => self.territories.get_or_init(|| self.territory_texture(ctx)),
            Layer::Heatmap => self
                .heatmap
                .texture(heatmap_filter)
                .unwrap_or(&self.texture),
        }
    }

    fn territory_texture(&self, ctx: &Context) -> TextureHandle {
        let side = self.map.side();
        let pixels =
            Self::territory_pixels(&self.map, self.players().map(|(slot, pos, _)| (slot, pos)));
        ctx.load_texture(
            "Territoires",
            egui::ColorImage {
                size: [side, side],
                pixels,
            },
            TextureOptions::NEAREST,
        )
    }

    fn territory_pixels(
        map: &Map,
        starts: impl IntoIterator<Item = (usize, (u32, u32))>,
    ) -> Vec<Color32> {
        let side = map.side();
        let mut claims: Vec<_> = map
            .area()
            .chunks_exact(6)
            .map(|cell| cell[3] as usize)
            .collect();
        if !claims.iter().any(|&claim| claim < PLAYER_COLORS.len()) {
            for (slot, (x, y)) in starts {
                if x as usize >= side || y as usize >= side || slot >= PLAYER_COLORS.len() {
                    continue;
                }
                for &(dx, dy) in mapgen_edm::relief::initial_territory_offsets() {
                    let col = (x as i32 + dx).rem_euclid(side as i32) as usize;
                    let row = (y as i32 + dy).rem_euclid(side as i32) as usize;
                    claims[row * side + col] = slot;
                }
            }
        }
        claims
            .into_iter()
            .map(|claim| {
                PLAYER_COLORS
                    .get(claim)
                    .map_or(Color32::from_gray(65), |&(r, g, b)| {
                        Color32::from_rgb(r, g, b)
                    })
            })
            .collect()
    }

    fn players(&self) -> impl Iterator<Item = (usize, (u32, u32), Option<u8>)> + '_ {
        let generated = self.generated.iter().flat_map(|data| {
            data.slots.iter().enumerate().filter_map(|(slot, entry)| {
                entry
                    .position
                    .map(|point| (slot, point, Some(entry.nation)))
            })
        });
        let imported = self
            .generated
            .is_none()
            .then_some(&self.map)
            .into_iter()
            .flat_map(|map| {
                map.starts()
                    .iter()
                    .copied()
                    .zip(map.start_nations().iter().copied())
                    .enumerate()
                    .map(|(slot, (point, nation))| (slot, point, nation))
            });
        generated.chain(imported)
    }

    fn request_start_checks(&mut self, ctx: &Context) {
        match &self.starts {
            StartChecks::Idle => {
                let (send, receive) = mpsc::channel();
                let map = Arc::clone(&self.map);
                let starts: Vec<_> = self.players().collect();
                let ctx = ctx.clone();
                let worker = std::thread::Builder::new()
                    .name("placed starts".into())
                    .spawn(move || {
                        let result =
                            placed_start_checks(&map, &starts).map_err(|error| error.to_string());
                        let _ = send.send(result);
                        ctx.request_repaint();
                    });
                self.starts = match worker {
                    Ok(_) => StartChecks::Pending(receive),
                    Err(error) => StartChecks::Ready(Err(error.to_string())),
                };
            }
            StartChecks::Pending(receive) => match receive.try_recv() {
                Ok(result) => self.starts = StartChecks::Ready(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.starts =
                        StartChecks::Ready(Err("Le contrôle des départs a été interrompu.".into()));
                }
                Err(mpsc::TryRecvError::Empty) => (),
            },
            StartChecks::Ready(_) => (),
        }
    }

    fn start_report(&self) -> &[PlacedStartCheck] {
        match &self.starts {
            StartChecks::Ready(Ok(report)) => report,
            _ => &[],
        }
    }

    fn request_analysis(&mut self, ctx: &Context) {
        match &self.stats {
            Analysis::Idle => {
                let (send, receive) = mpsc::channel();
                let map = Arc::clone(&self.map);
                let starts: Vec<_> = self
                    .players()
                    .map(|(slot, position, _)| (slot, position))
                    .collect();
                let ctx = ctx.clone();
                let spawned = std::thread::Builder::new()
                    .name("map analysis".into())
                    .spawn(move || {
                        let stats = MapStats::from_map(&map, starts);
                        if send.send(Arc::new(stats)).is_ok() {
                            ctx.request_repaint();
                        }
                    });
                self.stats = if spawned.is_ok() {
                    Analysis::Pending(receive)
                } else {
                    Analysis::Failed
                };
            }
            Analysis::Pending(receive) => match receive.try_recv() {
                Ok(stats) => self.stats = Analysis::Ready(stats),
                Err(mpsc::TryRecvError::Disconnected) => self.stats = Analysis::Failed,
                Err(mpsc::TryRecvError::Empty) => (),
            },
            Analysis::Ready(_) | Analysis::Failed => (),
        }
    }
}

fn draw_starts(
    painter: &egui::Painter,
    rect: Rect,
    camera: &Camera,
    projection: Projection,
    side: usize,
    starts: impl Iterator<Item = (usize, (u32, u32))>,
    badges: &[PlacedStartCheck],
) {
    for (index, (x, y)) in starts {
        if x as usize >= side || y as usize >= side {
            continue;
        }
        let point = camera.screen(pos2(x as f32 + 0.5, y as f32 + 0.5), rect, projection);
        if !rect.expand(12.0).contains(point) {
            continue;
        }
        let (r, g, b) = PLAYER_COLORS[index % PLAYER_COLORS.len()];
        let color = Color32::from_rgb(r, g, b);
        painter.circle(point, 9.0, Color32::from_gray(20), Stroke::new(1.7, color));
        if let Some(check) = badges.iter().find(|check| check.slot == index) {
            let badge = match (check.editor(), check.game_exact) {
                (Some(true), Some(_)) => Color32::from_rgb(50, 255, 100),
                (Some(false), Some(true)) => Color32::from_rgb(255, 210, 45),
                (Some(false), Some(false)) => Color32::from_rgb(235, 75, 65),
                _ => Color32::GRAY,
            };
            painter.circle(
                point + vec2(8.0, -8.0),
                3.5,
                badge,
                Stroke::new(1.0, Color32::BLACK),
            );
        }
        painter.text(
            point,
            egui::Align2::CENTER_CENTER,
            (index + 1).to_string(),
            egui::FontId::proportional(10.0),
            Color32::WHITE,
        );
    }
}

fn draw_raster(
    painter: &egui::Painter,
    rect: Rect,
    camera: &Camera,
    projection: Projection,
    side: usize,
    texture: &TextureHandle,
) {
    let side = side as f32;
    let mut mesh = Mesh::with_texture(texture.id());
    let corners = [
        (Pos2::ZERO, pos2(0., 0.)),
        (pos2(side, 0.), pos2(1., 0.)),
        (pos2(side, side), pos2(1., 1.)),
        (pos2(0., side), pos2(0., 1.)),
    ];
    mesh.vertices.extend(corners.map(|(point, uv)| Vertex {
        pos: camera.screen(point, rect, projection),
        uv,
        color: Color32::WHITE,
    }));
    mesh.indices.extend([0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Map,
    Relief,
    Islands,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Workspace {
    Generation,
    Analysis,
    Archetype,
    Configurations,
}

struct Viewer {
    image: MapImage,
    custom: Custom,
    generation: Generation,
    batch: Option<batch::Batch>,
    configurations: configurations::Configurations,
    camera: Option<Camera>,
    relief_camera: Option<Camera>,
    relief: ReliefView,
    view: View,
    islands: IslandView,
    island_camera: Option<Camera>,
    projection: Projection,
    show_starts: bool,
    appearance: Appearance,
    sprites: Sprites,
    panel: Panel,
    workspace: Workspace,
    mining: ChartView,
    session: session::Session,
    session_open: bool,
    session_window: aux_window::AuxWindow,
    export_centers: [Option<std::sync::Arc<std::sync::Mutex<export_center::ExportCenter>>>; 3],
    mine_focus: Option<MapHighlight>,
    selected_start: Option<usize>,

    layer: Layer,
    departure_filter: Filter,
    heatmap_filter: usize,
    chart: usize,
    error: Option<String>,
    split_width: f32,
    window_geometry: Option<String>,
}

impl Viewer {
    fn reference(ctx: &Context) -> Result<Self, String> {
        Ok(Self {
            image: MapImage::load(
                ctx,
                Arc::from(REFERENCE),
                REFERENCE_NAME.to_owned(),
                ExportFormat::Edm,
            )?,
            custom: Custom::default(),
            generation: Generation::default(),
            batch: None,
            configurations: configurations::Configurations::load(),
            camera: None,
            relief_camera: None,
            relief: ReliefView::default(),
            view: View::Map,
            islands: IslandView::default(),
            island_camera: None,
            projection: Projection::Oblique,
            show_starts: true,
            appearance: Appearance::load(ctx),
            sprites: Sprites::load(ctx),
            panel: Panel::Charts,
            workspace: Workspace::Generation,
            mining: ChartView::default(),
            session: session::Session::new(),
            session_open: false,
            session_window: aux_window::AuxWindow::new(
                "geometry-session",
                [1200., 750.],
                [820., 560.],
            ),
            export_centers: std::array::from_fn(|_| None),
            mine_focus: None,
            selected_start: None,

            layer: Layer::Global,
            departure_filter: Filter::default(),
            heatmap_filter: 0,
            chart: 1,
            error: None,
            split_width: appearance::read_ui_text("splitter")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.0),
            window_geometry: None,
        })
    }

    fn replace(&mut self, result: Result<MapImage, String>) {
        match result {
            Ok(image) => {
                self.mining.cancel_export();
                if image.map.side() != self.image.map.side() {
                    if let Some(camera) = &mut self.camera {
                        camera.retarget(self.image.map.side(), image.map.side());
                    }
                }
                self.image = image;
                self.selected_start = None;
                self.mine_focus = None;
                self.view = View::Map;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn accept_new(&mut self, result: Result<MapImage, String>, recipe: String) {
        if let Ok(image) = &result {
            self.session.archive(image, recipe);
        }
        self.replace(result);
    }

    fn handle_drop(&mut self, ctx: &Context) {
        let path = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .last()
                .and_then(|file| file.path.clone())
        });
        if let Some(path) = path {
            self.open_file(ctx, &path);
        }
    }

    fn open_file(&mut self, ctx: &Context, path: &Path) {
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy();
        let format = path
            .extension()
            .and_then(|ext| ext.to_str())
            .and_then(ExportFormat::from_extension);
        let result = if let Some(format) = format {
            fs::read(path)
                .map_err(|error| error.to_string())
                .and_then(|bytes| MapImage::load(ctx, bytes.into(), name.to_string(), format))
        } else {
            Err("Le fichier doit être une carte .EDM ou .MAP".to_owned())
        };
        self.accept_new(
            result.map_err(|error| format!("{name} — {error}")),
            String::new(),
        );
    }

    fn toolbar(&mut self, ctx: &Context) {
        let lang = Language::current(ctx);
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(icon(&self.sprites.brand));
                ui.heading("Settlers III MapGen");
                ui.separator();
                ui.strong(&self.image.name);
                ui.weak(format!(
                    "{} × {}",
                    self.image.map.side(),
                    self.image.map.side()
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.appearance.controls(ui, &self.sprites);
                    if ui.button(lang.text("Session")).clicked() {
                        self.open_session(ctx);
                    }
                    let export = ui
                        .add(egui::Button::image_and_text(
                            icon(&self.sprites.export),
                            tr(ui, "Exporter…"),
                        ))
                        .on_hover_text("Ctrl + S");
                    if export.clicked() {
                        self.open_export(ctx, false, None);
                    }
                    export.context_menu(|ui| {
                        if ui.button(tr(ui, "Exporter les analyses…")).clicked() {
                            self.open_export(ctx, true, None);
                            ui.close_menu();
                        }
                    });
                    let open = ui
                        .add(egui::Button::image_and_text(
                            icon(&self.sprites.open),
                            lang.text("Ouvrir…"),
                        ))
                        .on_hover_text("Ctrl + O");
                    if open.clicked() {
                        self.choose_file(ctx);
                    }
                    open.context_menu(|ui| {
                        if ui.button(lang.text("Carte de référence")).clicked() {
                            self.accept_new(
                                MapImage::load(
                                    ctx,
                                    Arc::from(REFERENCE),
                                    REFERENCE_NAME.to_owned(),
                                    ExportFormat::Edm,
                                ),
                                String::new(),
                            );
                            ui.close_menu();
                        }
                    });
                });
            });
            ui.separator();
            if self.generation.controls(ui, &self.sprites) {
                if let Some(batch) = &self.batch {
                    batch.window.focus(ctx);
                } else {
                    self.batch = Some(batch::Batch::new(
                        self.generation.configuration(true),
                        self.projection,
                        self.show_starts,
                    ));
                }
                ctx.request_repaint();
            }
            self.generation.status(ui);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(4.0);
        });
    }

    fn export_view(&self) -> export_center::MapView {
        export_center::MapView {
            projection: self.projection,
            layer: self.layer,
            filter: self.departure_filter,
            heatmap: self.heatmap_filter,
            starts: self.show_starts,
        }
    }

    fn open_export(&mut self, ctx: &Context, analyses: bool, selected: Option<usize>) {
        let index = if analyses { 1 } else { 0 };
        if let Some(center) = &self.export_centers[index] {
            center.lock().unwrap().window.focus(ctx);
            return;
        }
        let view = self.export_view();
        let result = if analyses {
            self.session
                .export_comparison_sources()
                .and_then(|comparison| {
                    export_center::ExportCenter::analyses(
                        ctx,
                        &self.image,
                        view,
                        selected,
                        comparison,
                    )
                })
        } else {
            export_center::ExportCenter::maps(ctx, &self.image, view)
        };
        match result {
            Ok(center) => {
                self.export_centers[index] =
                    Some(std::sync::Arc::new(std::sync::Mutex::new(center)));
                ctx.request_repaint();
            }
            Err(e) => self.error = Some(e),
        }
    }

    fn open_session(&mut self, ctx: &Context) {
        if self.session_open {
            self.session_window.focus(ctx);
        } else {
            self.session_open = true;
            self.session_window =
                aux_window::AuxWindow::new("geometry-session", [1200., 750.], [820., 560.]);
        }
        ctx.request_repaint();
    }

    fn show_auxiliary_windows(&mut self, ctx: &Context) {
        if self.session_open {
            let title = format!(
                "Settlers III MapGen — {}",
                Language::current(ctx).text("Session")
            );
            let id = self.session_window.id();
            let builder = self.session_window.builder(&title);
            let action = ctx.show_viewport_immediate(id, builder, |child, _class| {
                self.session_window.record(child);
                if child.input(|i| i.viewport().close_requested()) {
                    return Some(session::Action::Close);
                }
                egui::CentralPanel::default()
                    .show(child, |ui| self.session.show(ui, &self.image))
                    .inner
            });
            match action {
                Some(session::Action::Close) => {
                    self.session_window.save();
                    self.session.close_preview();
                    self.session_open = false;
                    ctx.request_repaint();
                }
                Some(session::Action::ArchiveCurrent) => {
                    self.session.archive(&self.image, String::new())
                }
                Some(session::Action::Export(ids)) => {
                    if let Some(center) = &self.export_centers[2] {
                        center.lock().unwrap().window.focus(ctx);
                    } else {
                        match self.session.export_items(&ids, ctx) {
                            Ok(items) => {
                                self.export_centers[2] = Some(std::sync::Arc::new(
                                    std::sync::Mutex::new(export_center::ExportCenter::group(
                                        items,
                                        self.export_view(),
                                    )),
                                ));
                                ctx.request_repaint();
                            }
                            Err(e) => self.error = Some(e),
                        }
                    }
                }
                Some(session::Action::ExportComparison) => {
                    self.open_export(ctx, true, Some(chart_data::COMPARISON))
                }
                Some(session::Action::Show(id)) => {
                    let result = self.session.restore(id, ctx);
                    if result.is_ok() {
                        ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Focus,
                        );
                    }
                    self.replace(result);
                    ctx.request_repaint();
                }
                None => (),
            }
        }
        if let Some(batch) = &mut self.batch {
            let title = format!(
                "Settlers III MapGen — {}",
                Language::current(ctx).text("Génération par lots")
            );
            let action = ctx.show_viewport_immediate(
                batch.window.id(),
                batch.window.builder(&title),
                |child, _class| {
                    batch.window.record(child);
                    batch.show(child, &self.session, &self.sprites)
                },
            );
            match action {
                Some(batch::Action::Close) => {
                    batch.window.save();
                    self.batch = None;
                }
                Some(batch::Action::OpenSession) => self.open_session(ctx),
                Some(batch::Action::Show(row)) => {
                    let result = batch.display(row, &mut self.session, ctx);
                    if result.is_ok() {
                        ctx.send_viewport_cmd_to(
                            egui::ViewportId::ROOT,
                            egui::ViewportCommand::Focus,
                        );
                    }
                    self.replace(result);
                }
                Some(batch::Action::Assign(row, slot)) => {
                    batch.assign(row, slot, &mut self.session)
                }
                None => (),
            }
            if action.is_some() {
                ctx.request_repaint();
            }
        }
        if self.session_open {
            self.session.show_pinned_preview(ctx);
        }
        if let Some(batch) = &mut self.batch {
            batch.show_pinned_preview(ctx);
        }
        for slot in &mut self.export_centers {
            let Some(center) = slot.as_ref() else {
                continue;
            };
            let state = center.lock().unwrap();
            if state.closed {
                drop(state);
                *slot = None;
                continue;
            }
            let title = format!(
                "Settlers III MapGen — {}",
                Language::current(ctx).text(state.title())
            );
            let id = state.window.id();
            let builder = state.window.builder(&title);
            drop(state);
            let center = center.clone();
            ctx.show_viewport_deferred(id, builder, move |child, _class| {
                let mut state = center.lock().unwrap();
                if state.closed {
                    return;
                }
                state.window.record(child);
                if state.show(child) {
                    state.window.save();
                    state.closed = true;
                    child.request_repaint_of(egui::ViewportId::ROOT);
                }
            });
        }
    }

    fn choose_file(&mut self, ctx: &Context) {
        match file_dialog::open_map() {
            Ok(Some(path)) => self.open_file(ctx, &path),
            Ok(None) => (),
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn select_workspace(&mut self, workspace: Workspace) {
        if self.workspace != workspace {
            self.workspace = workspace;
            self.view = View::Map;
        }
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let lang = Language::current(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 25.0;
            for (panel, label) in [
                (Panel::Diagnostics, "Diagnostic"),
                (Panel::Statistics, "Statistiques"),
                (Panel::Charts, "Graphiques"),
            ] {
                let active = self.workspace == Workspace::Analysis && self.panel == panel;
                if ui.selectable_label(active, lang.text(label)).clicked() {
                    self.panel = panel;
                    self.select_workspace(Workspace::Analysis);
                }
            }
            let mut selected_workspace = self.workspace;
            for (workspace, label, sprite) in [
                (Workspace::Generation, "Générateur", &self.sprites.generator),
                (Workspace::Archetype, "Archétype", &self.sprites.archetype),
            ] {
                let button = egui::Button::image_and_text(icon(sprite), lang.text(label))
                    .selected(self.workspace == workspace);
                if ui.add(button).clicked() {
                    selected_workspace = workspace;
                }
            }
            self.select_workspace(selected_workspace);
            if ui
                .selectable_label(
                    self.workspace == Workspace::Configurations,
                    lang.text("Configurations"),
                )
                .clicked()
            {
                self.select_workspace(Workspace::Configurations);
            }
        });
        ui.separator();
        match self.workspace {
            Workspace::Configurations => self.configurations.show(ui, &mut self.generation),
            Workspace::Generation => {
                self.generation.result_summary(ui, &self.image);
                self.custom.show(ui);
            }
            Workspace::Analysis => {
                self.image.request_analysis(ui.ctx());
                if self.panel != Panel::Diagnostics
                    && ui.button(tr(ui, "Exporter les analyses…")).clicked()
                {
                    self.open_export(ui.ctx(), true, None);
                }
                if self.panel == Panel::Diagnostics {
                    self.placed_start_panel(ui);
                    ui.separator();
                }
                self.mine_focus = analysis_view::show(
                    ui,
                    &self.image,
                    self.panel,
                    &mut self.chart,
                    &mut self.mining,
                    &self.session.comparison,
                );
            }
            Workspace::Archetype => {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.view, View::Map, lang.text("Carte"));
                    ui.selectable_value(&mut self.view, View::Relief, lang.text("Relief"));
                    ui.selectable_value(&mut self.view, View::Islands, lang.text("Îles"));
                });
                match self.view {
                    View::Map => {
                        ui.weak(lang.text("Choisis un aperçu du relief ou des îles."));
                    }
                    View::Relief => self.relief.show(ui),
                    View::Islands => self.islands.show(ui),
                }
            }
        }
    }

    fn placed_start_panel(&mut self, ui: &mut egui::Ui) {
        let starts: Vec<_> = self.image.players().map(|(slot, _, _)| slot).collect();
        if starts.is_empty() {
            return;
        }
        ui.heading("Départs posés");
        ui.horizontal_wrapped(|ui| {
            for slot in starts {
                if ui
                    .selectable_label(self.selected_start == Some(slot), format!("J{}", slot + 1))
                    .clicked()
                {
                    self.selected_start = Some(slot);
                }
            }
        });
        let Some(slot) = self.selected_start else {
            ui.weak("Sélectionne un joueur ici ou sur la carte.");
            return;
        };
        self.image.request_start_checks(ui.ctx());
        match &self.image.starts {
            StartChecks::Ready(Err(error)) => {
                ui.colored_label(ui.visuals().warn_fg_color, error);
            }
            StartChecks::Ready(Ok(report)) => {
                if let Some(check) = report.iter().find(|row| row.slot == slot) {
                    let (x, y) = check.position;
                    let nation = match check.nation {
                        Some(0) => "Romains",
                        Some(1) => "Égyptiens",
                        Some(2) => "Chinois",
                        Some(3) => "Amazones",
                        Some(255) => "Civilisation au choix",
                        _ => "Civilisation inconnue",
                    };
                    ui.strong(format!("J{} · case {x}, {y} · {nation}", slot + 1));
                    let status = |ok| match ok {
                        Some(true) => "Admis",
                        Some(false) => "Refusé",
                        None => "Indisponible",
                    };
                    egui::Grid::new("placed start report").show(ui, |ui| {
                        for (label, value) in [
                            ("Éditeur · position locale", status(check.editor_local)),
                            ("Jeu · position exacte", status(check.game_exact)),
                            (
                                "Espacement éditeur",
                                if check.editor_spacing {
                                    "50 cases minimum respectées"
                                } else {
                                    "Un autre départ est à moins de 50 cases"
                                },
                            ),
                            ("Résultat éditeur", status(check.editor())),
                        ] {
                            ui.label(label);
                            ui.label(value);
                            ui.end_row();
                        }
                    });
                    if check.editor() == Some(true) && check.game_exact == Some(false) {
                        ui.weak("Le jeu peut chercher une position voisine.");
                    }
                }
            }
            _ => {
                ui.spinner();
            }
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let lang = Language::current(ui.ctx());
        let shown_camera = match self.view {
            View::Map => self.camera.as_ref(),
            View::Relief => self.relief_camera.as_ref(),
            View::Islands => self.island_camera.as_ref(),
        };
        let mut zoom = 1.0;
        let mut fit = false;
        ui.horizontal_wrapped(|ui| {
            if self.view == View::Map {
                ui.add(icon(&self.sprites.map));
                ui.label(lang.text("Vue"));
                egui::ComboBox::from_id_salt("map layer")
                    .selected_text(lang.text(self.layer.label()))
                    .show_ui(ui, |ui| {
                        for layer in [
                            Layer::Global,
                            Layer::Height,
                            Layer::Resources,
                            Layer::Departures,
                            Layer::Territories,
                            Layer::Paths,
                            Layer::Crops,
                            Layer::Heatmap,
                        ] {
                            ui.selectable_value(&mut self.layer, layer, lang.text(layer.label()));
                        }
                    });
            }
            ui.selectable_value(&mut self.projection, Projection::Square, lang.text("Carré"));
            ui.selectable_value(
                &mut self.projection,
                Projection::Oblique,
                lang.text("Oblique"),
            );
            let starts =
                egui::Button::image_and_text(icon(&self.sprites.starts), lang.text("Départs"))
                    .selected(self.show_starts);
            if ui.add(starts).clicked() {
                self.show_starts = !self.show_starts;
            }
            if ui
                .button("−")
                .on_hover_text(lang.text("Dézoomer"))
                .clicked()
            {
                zoom = 0.8;
            }
            if ui.button("+").on_hover_text(lang.text("Zoomer")).clicked() {
                zoom = 1.25;
            }
            fit = ui
                .add(egui::Button::image(icon(&self.sprites.recenter)))
                .on_hover_text(lang.text("Ajuster"))
                .clicked();
            if let Some(camera) = shown_camera {
                ui.monospace(format!("{:.0} %", 100.0 * camera.scale));
            }
        });
        if self.view == View::Map
            && matches!(
                self.layer,
                Layer::Departures | Layer::Heatmap | Layer::Territories
            )
        {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(rect));
                if self.layer == Layer::Departures {
                    ui.horizontal_wrapped(|ui| self.departure_filter.controls(ui));
                    self.image
                        .departures
                        .request(ui.ctx(), &self.image.map, self.departure_filter);
                    self.image.request_start_checks(ui.ctx());
                    ui.horizontal_wrapped(|ui| {
                        self.image.departures.legend(ui, self.departure_filter)
                    });
                } else if self.layer == Layer::Heatmap {
                    ui.horizontal_wrapped(|ui| {
                        HeatmapView::controls(ui, &mut self.heatmap_filter);
                        self.image
                            .heatmap
                            .request(ui.ctx(), &self.image.map, self.heatmap_filter);
                        self.image.heatmap.status(ui, self.heatmap_filter);
                    });
                } else if self.layer == Layer::Territories {
                    ui.weak(
                        "Empreintes initiales estimées si la carte ne fournit pas de territoires.",
                    );
                }
            });
        }
        let stats = match &self.image.stats {
            Analysis::Ready(stats) => Some(stats.as_ref()),
            _ => None,
        };
        let highlighted = self
            .mine_focus
            .as_ref()
            .filter(|focus| !matches!(focus.scope, MapScope::Starts(..)))
            .map(|focus| {
                self.image
                    .highlight
                    .texture(ui.ctx(), &self.image.map, stats, focus)
            });
        let (side, texture, camera) = if self.view == View::Islands {
            let Some(preview) = &self.islands.preview else {
                ui.centered_and_justified(|ui| {
                    ui.label("Calcule les îles pour afficher le relief.");
                });
                return;
            };
            (
                preview.geometry.side(),
                preview.texture(self.islands.stage),
                &mut self.island_camera,
            )
        } else if self.view == View::Relief {
            let Some(preview) = &self.relief.preview else {
                ui.centered_and_justified(|ui| {
                    ui.label("Calcule un relief pour afficher les hauteurs.");
                });
                return;
            };
            (
                preview.grid().initial.side(),
                preview.texture(self.relief.stage),
                &mut self.relief_camera,
            )
        } else {
            (
                self.image.map.side(),
                highlighted.as_ref().unwrap_or_else(|| {
                    self.image.texture(
                        self.layer,
                        self.departure_filter,
                        self.heatmap_filter,
                        ui.ctx(),
                    )
                }),
                &mut self.camera,
            )
        };
        let canvas_size = vec2(
            ui.available_width(),
            (ui.available_height() - 34.0).max(1.0),
        );
        let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
        let rect = response.rect;
        let projection = self.projection;
        let camera = camera.get_or_insert_with(|| Camera::fit(rect, side, projection));
        if fit {
            *camera = Camera::fit(rect, side, projection);
        } else if zoom != 1.0 {
            camera.zoom(zoom, rect.center(), rect, projection);
        }

        camera.pan(response.drag_delta(), projection);
        let cursor = response.hover_pos();
        if let Some(anchor) = cursor {
            let (wheel, pinch) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            let factor = if pinch != 1.0 {
                pinch
            } else {
                (wheel * 0.004).exp()
            };
            if factor != 1.0 {
                camera.zoom(factor, anchor, rect, projection);
            }
        }

        painter.rect_filled(rect, 5.0, Color32::from_rgb(12, 14, 16));
        draw_raster(&painter, rect, camera, projection, side, texture);
        if let Some(scope) = &self.mine_focus {
            let text = painter.layout_no_wrap(
                scope.label.clone(),
                egui::FontId::proportional(13.0),
                Color32::WHITE,
            );
            let at = rect.left_top() + vec2(12.0, 10.0);
            painter.rect_filled(
                Rect::from_min_size(at - vec2(5.0, 3.0), text.size() + vec2(10.0, 6.0)),
                4.0,
                Color32::from_black_alpha(200),
            );
            painter.galley(at, text, Color32::WHITE);
        }
        if let Some(MapHighlight {
            scope: MapScope::Starts(first, second),
            color,
            ..
        }) = &self.mine_focus
        {
            let at = |(x, y): (u32, u32)| {
                camera.screen(pos2(x as f32 + 0.5, y as f32 + 0.5), rect, projection)
            };
            let (a, b) = (at(*first), at(*second));
            let stroke = Stroke::new(2.0, *color);
            painter.line_segment([a, b], stroke);
            painter.circle_stroke(a, 13.0, stroke);
            painter.circle_stroke(b, 13.0, stroke);
        }
        if self.show_starts {
            if self.view == View::Map {
                let starts = self
                    .image
                    .players()
                    .map(|(slot, position, _)| (slot, position));
                let badges = if self.layer == Layer::Departures || self.selected_start.is_some() {
                    self.image.start_report()
                } else {
                    &[]
                };
                draw_starts(&painter, rect, camera, projection, side, starts, badges);
                if let Some((_, (x, y), _)) = self
                    .image
                    .players()
                    .find(|(slot, _, _)| Some(*slot) == self.selected_start)
                {
                    if (x as usize) < side && (y as usize) < side {
                        let point =
                            camera.screen(pos2(x as f32 + 0.5, y as f32 + 0.5), rect, projection);
                        painter.circle_stroke(point, 12.0, Stroke::new(1.5, Color32::WHITE));
                    }
                }
                if let Some(pointer) = response
                    .interact_pointer_pos()
                    .filter(|_| response.clicked())
                {
                    let hit = self
                        .image
                        .players()
                        .filter_map(|(slot, (x, y), _)| {
                            if x as usize >= side || y as usize >= side {
                                return None;
                            }
                            let point = camera.screen(
                                pos2(x as f32 + 0.5, y as f32 + 0.5),
                                rect,
                                projection,
                            );
                            let distance = pointer.distance_sq(point);
                            (distance <= 12.0 * 12.0).then_some((slot, distance))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((slot, _)) = hit {
                        self.workspace = Workspace::Analysis;
                        self.panel = Panel::Diagnostics;
                        self.selected_start = Some(slot);
                        self.mine_focus = None;
                        ui.ctx().request_repaint();
                    }
                }
            } else if self.view == View::Islands && self.islands.stage.shows_starts() {
                if let Some(preview) = &self.islands.preview {
                    draw_starts(
                        &painter,
                        rect,
                        camera,
                        projection,
                        side,
                        preview.starts(),
                        &[],
                    );
                }
            } else if self.view == View::Relief
                && self.relief.stage == relief_view::ReliefStage::Content
            {
                if let Some(preview) = &self.relief.preview {
                    draw_starts(
                        &painter,
                        rect,
                        camera,
                        projection,
                        side,
                        preview.starts(),
                        &[],
                    );
                }
            }
        }

        let cell = cursor.and_then(|point| camera.cell_at(point, rect, projection, side));
        ui.add_space(4.0);
        if let Some((x, y)) = cell {
            let x0 = x as f32;
            let y0 = y as f32;
            let corners = [
                pos2(x0, y0),
                pos2(x0 + 1., y0),
                pos2(x0 + 1., y0 + 1.),
                pos2(x0, y0 + 1.),
            ];
            if camera.scale >= 3.0 {
                painter.add(egui::Shape::closed_line(
                    corners
                        .map(|point| camera.screen(point, rect, projection))
                        .to_vec(),
                    Stroke::new(1.0, Color32::WHITE),
                ));
            }
            if self.view == View::Islands {
                if let Some(preview) = &self.islands.preview {
                    ui.horizontal(|ui| {
                        ui.strong(format!("Case {x}, {y}"));
                        ui.label(preview.describe_cell(y * side + x, self.islands.stage));
                    });
                }
            } else if self.view == View::Relief {
                if let Some(preview) = &self.relief.preview {
                    let index = y * side + x;
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(format!("Case {x}, {y}"));
                        ui.monospace(format!(
                            "Brut {}   Normalisé {}   Sculpté {}   Relaxé {}",
                            preview.grid().initial.raw()[index],
                            preview.grid().initial.normalized()[index],
                            preview.grid().sculpted()[index],
                            preview.grid().relaxed()[index]
                        ));
                        ui.monospace(format!(
                            "Terrain 0x{:02X}",
                            preview.terrain_at(self.relief.stage, index)
                        ));
                        if self.relief.stage == relief_view::ReliefStage::Content {
                            let content = preview.content();
                            let object = content.objects()[index];
                            let resource = content.resources()[index];
                            ui.monospace(format!(
                                "Objet 0x{object:02X}   Ressource 0x{resource:02X}"
                            ));
                        }
                    });
                }
            } else if let Some(cell) = self.image.map.cell(x, y) {
                if self.layer == Layer::Departures {
                    self.image
                        .departures
                        .inspect(ui, self.departure_filter, side, x, y);
                } else {
                    analysis_view::inspect(ui, x, y, &self.image.map, *cell);
                }
            }
        } else {
            ui.weak(tr(ui, "Survoler la carte pour lire une case."));
        }
    }
}

impl eframe::App for Viewer {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.appearance.sync_scale(ctx);
        let window_scale = ctx.zoom_factor();
        self.window_geometry = ctx
            .input(|i| {
                let viewport = i.viewport();
                if viewport.maximized.unwrap_or(false) || viewport.minimized.unwrap_or(false) {
                    return None;
                }
                let inner = viewport.inner_rect?;
                let outer = viewport.outer_rect?;
                Some(format!(
                    "{} {} {} {}",
                    inner.width() * window_scale,
                    inner.height() * window_scale,
                    outer.min.x * window_scale,
                    outer.min.y * window_scale
                ))
            })
            .or_else(|| self.window_geometry.take());
        self.handle_drop(ctx);
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.choose_file(ctx);
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.open_export(ctx, false, None);
        }
        if let Some(result) = self.generation.poll() {
            match result {
                Ok((name, recipe, result)) => {
                    self.accept_new(MapImage::generated(ctx, name, result), recipe)
                }
                Err(error) => self.replace(Err(error)),
            }
        }
        if self.relief.poll(ctx) {
            self.relief_camera = None;
        }
        if self.islands.poll(ctx) {
            self.island_camera = None;
        }

        if let Some(batch) = &mut self.batch {
            batch.poll(ctx, &mut self.session);
        }
        let chart_comparison = self.workspace == Workspace::Analysis && self.panel == Panel::Charts;
        self.session.poll(ctx, self.session_open, chart_comparison);
        self.toolbar(ctx);
        self.mine_focus = None;
        let screen = ctx.screen_rect().width();
        let width = if self.split_width > 0.0 {
            self.split_width
        } else {
            screen * 0.47
        };
        let panel = egui::SidePanel::right("workspace panel")
            .width_range(260.0..=(screen - 240.0).max(260.0))
            .resizable(true)
            .default_width(width)
            .show(ctx, |ui| self.side_panel(ui));
        self.split_width = panel.response.rect.width();
        if let Some(index) = self.mining.export_pending.take() {
            self.open_export(ctx, true, Some(index));
        }
        self.generation.players_dialog(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            self.canvas(ui);
            if ctx.input(|input| !input.raw.hovered_files.is_empty()) {
                let rect = ui.max_rect();
                ui.painter().rect_stroke(
                    rect,
                    4,
                    Stroke::new(2.0, ui.visuals().selection.stroke.color),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    tr(ui, "Déposer pour ouvrir la carte (EDM / MAP)"),
                    egui::FontId::proportional(20.0),
                    ui.visuals().text_color(),
                );
            }
        });
        self.show_auxiliary_windows(ctx);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.session_window.save();
        if let Some(batch) = &self.batch {
            batch.window.save();
        }
        for center in self.export_centers.iter().flatten() {
            center.lock().unwrap().window.save();
        }
        appearance::write_ui_text("splitter", &self.split_width.to_string());
        appearance::write_ui_text("chart-scroll", &self.mining.scroll_offset.to_string());
        if let Some(geometry) = &self.window_geometry {
            appearance::write_ui_text("geometry", geometry);
        }
    }
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1250.0, 820.0])
        .with_min_inner_size([820.0, 560.0]);
    if let Some(saved) = appearance::read_ui_text("geometry") {
        let values: Vec<f32> = saved
            .split_whitespace()
            .filter_map(|v| v.parse().ok())
            .collect();
        if let [w, h, x, y] = values.as_slice() {
            if w.is_finite() && h.is_finite() && x.is_finite() && y.is_finite() {
                viewport = viewport
                    .with_inner_size([w.max(820.0), h.max(560.0)])
                    .with_position([*x, *y]);
            }
        }
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Settlers III MapGen — Prototype Rust",
        options,
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = vec2(8.0, 6.0);
            style.spacing.interact_size.y = 29.0;
            style.spacing.button_padding = vec2(8.0, 4.0);
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
            style
                .text_styles
                .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
            style
                .text_styles
                .insert(egui::TextStyle::Heading, egui::FontId::proportional(19.0));
            cc.egui_ctx.set_style(style);
            Ok(Box::new(Viewer::reference(&cc.egui_ctx)?))
        }),
    )
}
