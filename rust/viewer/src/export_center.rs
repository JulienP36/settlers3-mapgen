//! Common export planning, destinations and execution for maps and analyses.
use crate::{
    analysis_view::Layer,
    appearance::{self, tr},
    aux_window::AuxWindow,
    camera::Projection,
    chart_data::{self, COMPARISON, TITLES},
    chart_view,
    departure_view::Filter,
    export_report::Report,
    session::{Snapshot, Source},
    Analysis, MapImage, PLAYER_COLORS,
};
use eframe::egui::{self, vec2, Color32, Context, Rect, TextureHandle, Ui};
use mapgen_edm::{
    analysis::MapStats,
    export::{self, ExportFormat, ExportPlayers},
    Map,
};
use std::{
    collections::{HashSet, VecDeque},
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};

const MAP_FORMATS: [&str; 4] = [
    "EDM · carte pour l’éditeur",
    "MAP · carte jouable",
    "PNG · carte globale",
    "PNG · vue actuelle",
];
const PLAYER_MODES: [(ExportPlayers, &str); 3] = [
    (ExportPlayers::All, "Tous les joueurs"),
    (ExportPlayers::Placed, "Départs disponibles"),
    (ExportPlayers::Empty, "Aucun joueur"),
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Edm,
    Map,
    Global,
    Current,
    Json,
    Csv,
    Chart(usize),
}
const MAP_KINDS: [Kind; 4] = [Kind::Edm, Kind::Map, Kind::Global, Kind::Current];
const SLUGS: [&str; 17] = [
    "familles-terrain",
    "stock-minier",
    "stock-pierres",
    "arbres-pousses",
    "familles-objets",
    "altitudes",
    "agriculture",
    "distance-joueurs",
    "arbres-proches",
    "pierres-proches",
    "poissons-proches",
    "minerais-proches",
    "iles",
    "massifs",
    "lacs",
    "rivieres",
    "comparaison",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Collision {
    Ask,
    Skip,
    Rename,
}
impl Collision {
    fn label(self) -> &'static str {
        match self {
            Self::Ask => "Demander confirmation",
            Self::Skip => "Ignorer les fichiers existants",
            Self::Rename => "Choisir un nom libre",
        }
    }
}
#[derive(Clone, Copy)]
pub(crate) struct MapView {
    pub projection: Projection,
    pub layer: Layer,
    pub filter: Filter,
    pub heatmap: usize,
    pub starts: bool,
}
impl MapView {
    fn global(self) -> Self {
        Self {
            layer: Layer::Global,
            ..self
        }
    }
}

pub(crate) struct MapItem {
    name: String,
    source: Source,
    side: usize,
    placed: usize,
    players: usize,
    generated: bool,
    thumb: TextureHandle,
    formats: [bool; 4],
}
impl MapItem {
    pub(crate) fn new(
        ctx: &Context,
        name: String,
        source: Source,
        preview: &[u8],
        thumb_side: usize,
    ) -> Result<Self, String> {
        let snapshot = source.clone().read().map_err(|e| e.to_string())?;
        let map = snapshot.map()?;
        let placed = snapshot.starts(&map).len();
        let (generated, players) = match snapshot.as_ref() {
            Snapshot::Generated(_, data) => (true, data.slots.len()),
            Snapshot::Imported(..) => (false, placed),
        };
        let thumb = ctx.load_texture(
            "export preview",
            egui::ColorImage::from_rgb([thumb_side, thumb_side], preview),
            egui::TextureOptions::LINEAR,
        );
        Ok(Self {
            name,
            source: Source::Memory(snapshot),
            side: map.side(),
            placed,
            players,
            generated,
            thumb,
            formats: [true, true, true, false],
        })
    }
    fn current(ctx: &Context, image: &MapImage, view: MapView) -> Result<Self, String> {
        let snapshot = Snapshot::from_image(image).ok_or("Carte sans données d’export.")?;
        let mut item = Self::new(
            ctx,
            image.name.clone(),
            Source::Memory(Arc::new(snapshot)),
            &image.preview,
            56,
        )?;
        let side = image.map.side();
        let colors = image
            .map
            .global_rgb()
            .chunks_exact(3)
            .map(|p| Color32::from_rgb(p[0], p[1], p[2]))
            .collect::<Vec<_>>();
        let starts = image.players().map(|(i, p, _)| (i, p)).collect::<Vec<_>>();
        let (width, rgba) = project_pixels(&colors, side, view.projection, &starts, view.starts);
        item.thumb = ctx.load_texture(
            "global export preview",
            egui::ColorImage::from_rgba_unmultiplied([width, side], &rgba),
            egui::TextureOptions::LINEAR,
        );
        Ok(item)
    }
    fn allows(&self, kind: Kind, players: ExportPlayers, view: MapView, group: bool) -> bool {
        match kind {
            Kind::Edm => {
                export::supports_size(self.side)
                    && (players != ExportPlayers::All || self.placed == self.players)
            }
            Kind::Map => {
                export::supports_size(self.side) && self.placed > 0 && self.placed == self.players
            }
            Kind::Global => true,
            Kind::Current => !group && view.layer != Layer::Global,
            _ => true,
        }
    }
}
#[derive(Clone)]
struct Output {
    row: usize,
    kind: Kind,
    path: PathBuf,
    replace: bool,
}
struct ResultRow {
    path: PathBuf,
    result: Result<(), String>,
}
struct Capture {
    rect: Rect,
    scale: f32,
    output: Output,
}
struct Running {
    worker: Option<mpsc::Receiver<ResultRow>>,
    charts: VecDeque<Output>,
    capture: Option<Capture>,
    results: Vec<ResultRow>,
    total: usize,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Maps,
    Group,
    Analyses,
}
type ComparisonData = Vec<(char, String, Arc<MapStats>)>;
type AnalysisData = (Arc<MapStats>, ComparisonData);
pub(crate) struct ExportCenter {
    pub window: AuxWindow,
    pub closed: bool,
    pending_analysis: Option<mpsc::Receiver<Result<AnalysisData, String>>>,
    analysis: Option<AnalysisData>,
    mode: Mode,
    items: Vec<MapItem>,
    view: MapView,
    folder: String,
    base: String,
    players: ExportPlayers,
    common: [bool; 4],
    reports: [bool; 2],
    charts: [bool; 17],
    preview: usize,
    collision: Collision,
    comparison_name: String,
    remember: bool,
    subfolders: bool,
    confirmation: Option<Vec<Output>>,
    running: Option<Running>,
    results: Option<Vec<ResultRow>>,
    error: Option<String>,
}
impl ExportCenter {
    pub(crate) fn maps(ctx: &Context, image: &MapImage, view: MapView) -> Result<Self, String> {
        Ok(Self::new(
            Mode::Maps,
            vec![MapItem::current(ctx, image, view)?],
            view,
            None,
        ))
    }
    pub(crate) fn group(items: Vec<MapItem>, view: MapView) -> Self {
        Self::new(Mode::Group, items, view, None)
    }
    pub(crate) fn analyses(
        ctx: &Context,
        image: &MapImage,
        view: MapView,
        selected: Option<usize>,
        comparison: Vec<(char, String, Arc<Snapshot>)>,
    ) -> Result<Self, String> {
        let mut center = Self::new(
            Mode::Analyses,
            vec![MapItem::current(ctx, image, view)?],
            view,
            selected,
        );
        let map = Arc::clone(&image.map);
        let starts = image
            .players()
            .map(|(slot, pos, _)| (slot, pos))
            .collect::<Vec<_>>();
        let ready = match &image.stats {
            Analysis::Ready(stats) => Some(Arc::clone(stats)),
            _ => None,
        };
        let (tx, rx) = mpsc::channel();
        let repaint = ctx.clone();
        let viewport = center.window.id();
        std::thread::Builder::new()
            .name("export analysis".into())
            .spawn(move || {
                let result = (|| {
                    let stats = ready.unwrap_or_else(|| Arc::new(MapStats::from_map(&map, starts)));
                    let maps = comparison
                        .into_iter()
                        .map(|(slot, name, snapshot)| {
                            let map = snapshot.map()?;
                            Ok((
                                slot,
                                name,
                                Arc::new(MapStats::from_map(&map, snapshot.starts(&map))),
                            ))
                        })
                        .collect::<Result<Vec<_>, String>>()?;
                    Ok((stats, maps))
                })();
                let _ = tx.send(result);
                repaint.request_repaint_of(viewport);
                repaint.request_repaint();
            })
            .map_err(|e| e.to_string())?;
        center.pending_analysis = Some(rx);
        Ok(center)
    }
    fn new(mode: Mode, mut items: Vec<MapItem>, view: MapView, selected: Option<usize>) -> Self {
        let folder = appearance::read_ui_text("export-folder").unwrap_or_else(|| {
            std::env::current_exe()
                .unwrap_or_else(|_| PathBuf::from("."))
                .with_file_name("output")
                .to_string_lossy()
                .into_owned()
        });
        let remember = appearance::read_ui_flag("export-remember", true);
        let mut common = [true, true, true, false];
        let mut reports = [true, true];
        let mut charts = [false; 17];
        charts[1] = true;
        let mut players = ExportPlayers::All;
        let mut subfolders = false;
        if remember {
            if let Some(saved) = appearance::read_ui_text("export-maps") {
                for (v, c) in common.iter_mut().zip(saved.chars()) {
                    *v = c == '1';
                }
            }
            if let Some(saved) = appearance::read_ui_text("export-analyses") {
                for (v, c) in reports
                    .iter_mut()
                    .chain(charts.iter_mut())
                    .zip(saved.chars())
                {
                    *v = c == '1';
                }
            }
            players = match appearance::read_ui_text("export-players").as_deref() {
                Some("placed") => ExportPlayers::Placed,
                Some("empty") => ExportPlayers::Empty,
                _ => ExportPlayers::All,
            };
            subfolders = appearance::read_ui_flag("export-subfolders", false);
        }
        if let Some(i) = selected.filter(|&i| i < TITLES.len()) {
            charts = [false; 17];
            charts[i] = true;
            reports = [false, false];
        }
        for item in &mut items {
            item.formats = common;
        }
        let base = items
            .first()
            .map(|i| safe_stem(&i.name))
            .unwrap_or_else(|| "Carte".into());
        if mode == Mode::Maps
            && items.first().is_some_and(|i| i.placed < i.players)
            && players == ExportPlayers::All
        {
            players = ExportPlayers::Placed;
        }
        let window = match mode {
            Mode::Maps => AuxWindow::new("geometry-export-map", [900., 600.], [760., 500.]),
            Mode::Analyses => {
                AuxWindow::new("geometry-export-analyses", [1100., 700.], [800., 560.])
            }
            Mode::Group => AuxWindow::new("geometry-export-group", [1100., 700.], [800., 500.]),
        };
        Self {
            window,
            closed: false,
            pending_analysis: None,
            analysis: None,
            mode,
            items,
            view,
            folder,
            base,
            players,
            common,
            reports,
            charts,
            preview: selected.unwrap_or(1).min(COMPARISON),
            collision: Collision::Ask,
            comparison_name: "Comparaison".into(),
            remember,
            subfolders,
            confirmation: None,
            running: None,
            results: None,
            error: None,
        }
    }
    pub(crate) fn title(&self) -> &'static str {
        match self.mode {
            Mode::Maps => "Exporter la carte",
            Mode::Group => "Exporter les cartes sélectionnées",
            Mode::Analyses => "Exporter les statistiques et graphiques",
        }
    }
    fn remember(&self) {
        appearance::write_ui_flag("export-remember", self.remember);
        if !self.remember {
            return;
        }
        appearance::write_ui_text("export-folder", &self.folder);
        if self.mode == Mode::Analyses {
            appearance::write_ui_text(
                "export-analyses",
                &self
                    .reports
                    .iter()
                    .chain(self.charts.iter())
                    .map(|&b| if b { '1' } else { '0' })
                    .collect::<String>(),
            );
        } else {
            let formats = if self.mode == Mode::Group {
                self.common
            } else {
                self.items[0].formats
            };
            appearance::write_ui_text(
                "export-maps",
                &formats
                    .iter()
                    .map(|&b| if b { '1' } else { '0' })
                    .collect::<String>(),
            );
            appearance::write_ui_text(
                "export-players",
                match self.players {
                    ExportPlayers::All => "all",
                    ExportPlayers::Placed => "placed",
                    ExportPlayers::Empty => "empty",
                },
            );
            appearance::write_ui_flag("export-subfolders", self.subfolders);
        }
    }
    fn plan(&self, comparison: bool) -> Vec<Output> {
        let directory = PathBuf::from(&self.folder);
        if self.folder.trim().is_empty()
            || (self.mode != Mode::Group && self.base.trim().is_empty())
        {
            return vec![];
        }
        let mut outputs = Vec::new();
        let mut reserved = HashSet::new();
        let mut bases = HashSet::new();
        for (row, item) in self.items.iter().enumerate() {
            let requested = if self.mode == Mode::Group {
                safe_stem(&item.name)
            } else {
                safe_name(&self.base)
            };
            let mut base = requested.clone();
            let mut n = 2;
            while !bases.insert(base.to_lowercase()) {
                base = format!("{requested}-{n}");
                n += 1;
            }
            let folder = if self.mode == Mode::Group && self.subfolders {
                directory.join(&base)
            } else {
                directory.clone()
            };
            let mut selected = Vec::new();
            if self.mode == Mode::Analyses {
                if self.reports[0] {
                    selected.push(Kind::Json)
                }
                if self.reports[1] {
                    selected.push(Kind::Csv)
                }
                for (i, &enabled) in self.charts.iter().enumerate() {
                    if enabled && (i != COMPARISON || comparison) {
                        selected.push(Kind::Chart(i));
                    }
                }
            } else {
                for (index, kind) in MAP_KINDS.into_iter().enumerate() {
                    if item.formats[index]
                        && item.allows(kind, self.players, self.view, self.mode == Mode::Group)
                    {
                        selected.push(kind)
                    }
                }
            }
            for kind in selected {
                let filename = match kind {
                    Kind::Edm => format!("{base}.edm"),
                    Kind::Map => format!("{base}.map"),
                    Kind::Global => format!("{base}_global.png"),
                    Kind::Current => format!("{base}_vue.png"),
                    Kind::Json => format!("{base}.json"),
                    Kind::Csv => format!("{base}.csv"),
                    Kind::Chart(COMPARISON) => format!("{}.png", self.comparison_name),
                    Kind::Chart(i) => format!("{base}_{}.png", SLUGS[i]),
                };
                let mut path = folder.join(filename);
                if self.collision == Collision::Rename || reserved.contains(&path_key(&path)) {
                    path = unused_path(&path, &reserved, self.collision == Collision::Rename);
                }
                reserved.insert(path_key(&path));
                outputs.push(Output {
                    row,
                    kind,
                    path,
                    replace: false,
                });
            }
        }
        outputs
    }
    pub(crate) fn show(&mut self, ctx: &Context) -> bool {
        if let Some(rx) = &self.pending_analysis {
            match rx.try_recv() {
                Ok(Ok(data)) => {
                    self.analysis = Some(data);
                    self.pending_analysis = None;
                }
                Ok(Err(e)) => {
                    self.error = Some(e);
                    self.pending_analysis = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.error = Some("Analyse interrompue.".into());
                    self.pending_analysis = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
        }
        let data = self.analysis.clone();
        let stats = data.as_ref().map(|(stats, _)| Arc::clone(stats));
        let maps = data
            .as_ref()
            .map(|(_, maps)| {
                maps.iter()
                    .map(|(slot, name, stats)| (*slot, name.as_str(), stats.as_ref()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let comparable = maps.len() >= 2;
        if comparable {
            self.comparison_name = format!(
                "Comparaison-{}",
                maps.iter()
                    .map(|(slot, _, _)| slot.to_string())
                    .collect::<Vec<_>>()
                    .join("-")
            );
        }
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested && self.running.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        self.poll(ctx);
        let mut close = close_requested && self.running.is_none();
        if self.running.is_some() {
            egui::CentralPanel::default()
                .show(ctx, |ui| self.render_running(ui, stats.as_deref(), &maps));
            return false;
        }
        egui::TopBottomPanel::top("export title").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(tr(ui, self.title()));
                ui.separator();
                if self.mode == Mode::Group {
                    ui.weak(format!(
                        "{} {}",
                        self.items.len(),
                        tr(ui, "cartes sélectionnées")
                    ));
                } else {
                    ui.weak(&self.items[0].name);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    close |= ui.button(tr(ui, "Fermer")).clicked();
                });
            });
        });
        if self.results.is_some() {
            egui::CentralPanel::default().show(ctx, |ui| {
                let results = self.results.as_ref().unwrap();
                let good = results.iter().filter(|r| r.result.is_ok()).count();
                ui.heading(format!(
                    "{good} / {} {}",
                    results.len(),
                    tr(ui, "fichiers exportés")
                ));
                if ui.button(tr(ui, "Ouvrir le dossier")).clicked() {
                    self.error = crate::generation::open(Path::new(&self.folder))
                        .err()
                        .map(|e| e.to_string());
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for r in results {
                        ui.horizontal_wrapped(|ui| {
                            if r.result.is_ok() {
                                ui.colored_label(ui.visuals().selection.stroke.color, "✓");
                            } else {
                                ui.colored_label(ui.visuals().warn_fg_color, "!");
                            }
                            ui.label(r.path.display().to_string());
                            if let Err(e) = &r.result {
                                ui.colored_label(ui.visuals().warn_fg_color, e);
                            } else if ui.button(tr(ui, "Ouvrir le fichier")).clicked() {
                                self.error = crate::generation::open(&r.path)
                                    .err()
                                    .map(|e| e.to_string());
                            }
                        });
                    }
                });
                if let Some(e) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, e);
                }
            });
            return close;
        }
        let mut start = None;
        let pending_confirmation = self.confirmation.is_some();
        let report_ready = self.mode != Mode::Analyses || stats.is_some();
        egui::TopBottomPanel::bottom("export footer").show(ctx, |ui| {
            let mut plan = self.plan(comparable);
            let conflicts = plan.iter().filter(|o| o.path.exists()).count();
            ui.horizontal(|ui| {
                ui.label(format!(
                    "{} {} · {} {}",
                    plan.len(),
                    tr(ui, "fichiers prévus"),
                    conflicts,
                    tr(ui, "conflits de nom")
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !plan.is_empty() && report_ready && !pending_confirmation,
                            egui::Button::new(tr(ui, "Exporter")).selected(true),
                        )
                        .clicked()
                    {
                        if conflicts > 0 && self.collision == Collision::Ask {
                            for o in &mut plan {
                                o.replace = o.path.exists();
                            }
                            self.confirmation = Some(plan);
                        } else {
                            start = Some(plan);
                        }
                    }
                    if ui.button(tr(ui, "Annuler")).clicked() {
                        close = true;
                    }
                });
            });
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_enabled_ui(!pending_confirmation, |ui| {
                let width = ui.available_width();
                let left = (width * if self.mode == Mode::Group { 0.62 } else { 0.51 }).max(240.0);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(left - 12.0);
                        ui.set_max_width(left - 12.0);
                        egui::ScrollArea::vertical()
                            .id_salt("export options")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                match self.mode {
                                    Mode::Maps => self.map_options(ui),
                                    Mode::Group => self.group_options(ui),
                                    Mode::Analyses => self.analysis_options(ui, comparable),
                                }
                                if self.mode != Mode::Group {
                                    self.destination(ui, true);
                                    self.remember_control(ui);
                                }
                            });
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_width((width - left - 16.0).max(200.0));
                        egui::ScrollArea::vertical()
                            .id_salt("export preview")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                match self.mode {
                                    Mode::Maps => self.map_preview(ui),
                                    Mode::Group => {
                                        self.destination(ui, false);
                                    }
                                    Mode::Analyses => self.analysis_preview(
                                        ui,
                                        stats.as_deref(),
                                        &maps,
                                        comparable,
                                    ),
                                }
                                self.files(ui, comparable);
                                self.conflicts(ui);
                                if self.mode == Mode::Group {
                                    self.remember_control(ui);
                                }
                            });
                    });
                });
            });
        });
        if let Some(plan) = self.confirmation.as_ref() {
            let mut confirm = false;
            let mut cancel = false;
            egui::Window::new(crate::appearance::Language::current(ctx).text("Fichiers existants"))
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, vec2(0., 0.))
                .show(ctx, |ui| {
                    ui.label(tr(ui, "Remplacer les fichiers suivants ?"));
                    egui::ScrollArea::vertical()
                        .max_height(280.0)
                        .show(ui, |ui| {
                            for o in plan.iter().filter(|o| o.replace) {
                                ui.label(o.path.display().to_string());
                            }
                        });
                    ui.horizontal(|ui| {
                        cancel = ui.button(tr(ui, "Annuler")).clicked();
                        confirm = ui.button(tr(ui, "Remplacer")).clicked();
                    });
                });
            if confirm {
                start = self.confirmation.take();
            } else if cancel {
                self.confirmation = None;
            }
        }
        if let Some(mut plan) = start {
            self.remember();
            let mut skipped = Vec::new();
            if self.collision == Collision::Skip {
                plan.retain(|o| {
                    if o.path.exists() {
                        skipped.push(ResultRow {
                            path: o.path.clone(),
                            result: Err("Fichier existant ignoré.".into()),
                        });
                        false
                    } else {
                        true
                    }
                });
            }
            self.start(ctx, plan, stats.clone());
            if let Some(r) = &mut self.running {
                r.total += skipped.len();
                r.results.extend(skipped);
            }
        }
        close
    }
    fn map_options(&mut self, ui: &mut Ui) {
        block(ui, |ui| {
            let item = &self.items[0];
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::new((item.thumb.id(), item.thumb.size_vec2()))
                        .fit_to_exact_size(vec2(72., 72.)),
                );
                ui.vertical(|ui| {
                    ui.strong(&item.name);
                    ui.label(format!(
                        "{} × {} · {}/{} {}",
                        item.side,
                        item.side,
                        item.placed,
                        item.players,
                        tr(ui, "joueurs")
                    ));
                    ui.weak(tr(
                        ui,
                        if item.generated {
                            "Générée"
                        } else {
                            "Importée"
                        },
                    ));
                });
            });
        });
        block(ui, |ui| {
            ui.heading(tr(ui, "Formats"));
            let item = &mut self.items[0];
            for (index, kind) in MAP_KINDS.into_iter().enumerate() {
                let allowed = item.allows(kind, self.players, self.view, false);
                ui.add_enabled(
                    allowed,
                    egui::Checkbox::new(&mut item.formats[index], tr(ui, MAP_FORMATS[index])),
                );
            }
            if self.view.layer == Layer::Global {
                ui.weak(tr(ui, "La vue globale est actuellement affichée."));
            }
            if item.placed < item.players || item.placed == 0 {
                ui.weak(tr(
                    ui,
                    "Le MAP nécessite des départs pour tous les joueurs.",
                ));
            }
            ui.separator();
            ui.label(tr(ui, "Départs dans l’EDM"));
            ui.horizontal_wrapped(|ui| {
                for (mode, label) in PLAYER_MODES {
                    ui.add_enabled_ui(
                        mode != ExportPlayers::All || item.placed == item.players,
                        |ui| {
                            ui.radio_value(&mut self.players, mode, tr(ui, label));
                        },
                    );
                }
            });
        });
    }
    fn group_options(&mut self, ui: &mut Ui) {
        block(ui, |ui| {
            ui.heading(tr(ui, "Formats communs"));
            ui.horizontal_wrapped(|ui| {
                for (i, label) in ["EDM", "MAP", "PNG global"].into_iter().enumerate() {
                    if ui.checkbox(&mut self.common[i], tr(ui, label)).changed() {
                        for item in &mut self.items {
                            item.formats[i] = self.common[i];
                        }
                    }
                }
                ui.label(tr(ui, "Départs dans l’EDM"));
                player_combo(ui, &mut self.players);
            });
        });
        block(ui, |ui| {
            ui.heading(tr(ui, "Cartes et fichiers"));
            let col_width = 58.0;
            let name_width =
                (ui.available_width() - 3.0 * (col_width + ui.spacing().item_spacing.x) - 66.0)
                    .max(65.0);
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(name_width + 58., 25.),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(name_width + 58.);
                        ui.strong(tr(ui, "Carte"));
                    },
                );
                for label in ["EDM", "MAP", "PNG"] {
                    ui.add_sized([col_width, 25.], egui::Label::new(label));
                }
            });
            ui.separator();
            for (row, item) in self.items.iter_mut().enumerate() {
                ui.push_id(row, |ui| {
                    ui.horizontal(|ui| {
                        ui.image((item.thumb.id(), vec2(50., 50.)));
                        ui.allocate_ui_with_layout(
                            vec2(name_width, 50.),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_min_width(name_width);
                                ui.add(egui::Label::new(&item.name).truncate())
                                    .on_hover_text(&item.name);
                                ui.small(format!(
                                    "{} × {} · {}/{} {}",
                                    item.side,
                                    item.side,
                                    item.placed,
                                    item.players,
                                    tr(ui, "joueurs")
                                ));
                                ui.weak(tr(
                                    ui,
                                    if item.generated {
                                        "Générée"
                                    } else {
                                        "Importée"
                                    },
                                ));
                            },
                        );
                        for i in 0..3 {
                            let allow = item.allows(MAP_KINDS[i], self.players, self.view, true);
                            ui.add_enabled_ui(allow, |ui| {
                                ui.add_sized(
                                    [col_width, 28.],
                                    egui::Checkbox::new(&mut item.formats[i], ""),
                                )
                                .on_disabled_hover_text(tr(ui, "Format indisponible"));
                            });
                        }
                    });
                    ui.separator();
                });
            }
        });
        block(ui, |ui| {
            ui.heading(tr(ui, "Nommage"));
            ui.label(tr(ui, "Utiliser les noms des cartes"));
            ui.checkbox(&mut self.subfolders, tr(ui, "Sous-dossier par carte"));
        });
    }
    fn analysis_options(&mut self, ui: &mut Ui, comparable: bool) {
        block(ui, |ui| {
            ui.heading(tr(ui, "Statistiques"));
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.reports[0], tr(ui, "JSON · données complètes"));
                ui.checkbox(&mut self.reports[1], tr(ui, "CSV · tableaux complets"));
            });
        });
        block(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading(tr(ui, "Graphiques PNG"));
                if ui.button(tr(ui, "Tout sélectionner")).clicked() {
                    self.charts = [true; 17];
                    self.charts[COMPARISON] = comparable;
                }
                if ui.button(tr(ui, "Tout désélectionner")).clicked() {
                    self.charts = [false; 17];
                }
            });
            ui.spacing_mut().interact_size.y = 22.;
            ui.columns(2, |cols| {
                cols[0].strong(tr(&cols[0], "Terrain et ressources"));
                for i in 0..7 {
                    cols[0].checkbox(&mut self.charts[i], tr(&cols[0], TITLES[i]));
                }
                cols[1].strong(tr(&cols[1], "Voisinage des joueurs"));
                for i in 7..12 {
                    cols[1].checkbox(&mut self.charts[i], tr(&cols[1], TITLES[i]));
                }
                cols[1].strong(tr(&cols[1], "Composantes spatiales"));
                for i in 12..16 {
                    cols[1].checkbox(&mut self.charts[i], tr(&cols[1], TITLES[i]));
                }
            });
            ui.separator();
            ui.add_enabled(
                comparable,
                egui::Checkbox::new(
                    &mut self.charts[COMPARISON],
                    tr(ui, "Graphique de comparaison A–D"),
                ),
            );
        });
    }
    fn destination(&mut self, ui: &mut Ui, base: bool) {
        block(ui, |ui| {
            ui.heading(tr(ui, "Destination"));
            ui.label(tr(ui, "Dossier"));
            ui.horizontal(|ui| {
                let width = (ui.available_width() - 100.0).max(80.0);
                ui.add(egui::TextEdit::singleline(&mut self.folder).desired_width(width));
                if ui.button(tr(ui, "Parcourir…")).clicked() {
                    match crate::file_dialog::choose_directory(Path::new(&self.folder)) {
                        Ok(Some(p)) => self.folder = p.to_string_lossy().into_owned(),
                        Ok(None) => (),
                        Err(e) => self.error = Some(e.to_string()),
                    }
                }
            });
            if base {
                ui.label(tr(ui, "Nom de base"));
                ui.add(egui::TextEdit::singleline(&mut self.base).desired_width(f32::INFINITY));
            }
        });
    }
    fn remember_control(&mut self, ui: &mut Ui) {
        ui.checkbox(
            &mut self.remember,
            tr(ui, "Mémoriser les formats et le dernier dossier"),
        );
    }
    fn map_preview(&self, ui: &mut Ui) {
        block(ui, |ui| {
            ui.heading(tr(ui, "Aperçu · carte globale"));
            let item = &self.items[0];
            let size = ui.available_width().min(225.0);
            ui.horizontal_wrapped(|ui| {
                let ratio = item.thumb.size_vec2();
                let scale = size / ratio.y.max(ratio.x);
                ui.image((item.thumb.id(), ratio * scale));
                ui.vertical(|ui| {
                    ui.label(format!(
                        "{} × {} · {}",
                        item.side,
                        item.side,
                        tr(
                            ui,
                            if self.view.projection == Projection::Square {
                                "Carré"
                            } else {
                                "Oblique"
                            }
                        )
                    ));
                    ui.label(format!(
                        "{}/{} {}",
                        item.placed,
                        item.players,
                        tr(ui, "Départs")
                    ));
                });
            });
        });
    }
    fn analysis_preview(
        &mut self,
        ui: &mut Ui,
        stats: Option<&MapStats>,
        maps: &[(char, &str, &MapStats)],
        comparable: bool,
    ) {
        block(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading(tr(ui, "Aperçu PNG"));
                egui::ComboBox::from_id_salt("export chart preview")
                    .selected_text(tr(ui, chart_title(self.preview)))
                    .show_ui(ui, |ui| {
                        for i in 0..TITLES.len() {
                            if i != COMPARISON || comparable {
                                ui.selectable_value(&mut self.preview, i, tr(ui, chart_title(i)));
                            }
                        }
                    });
            });
            if let Some(stats) = stats {
                if self.preview != COMPARISON || comparable {
                    render_chart(ui, self.preview, stats, maps, 175.0);
                }
            } else {
                ui.spinner();
                ui.label(tr(ui, "Analyse de la carte…"));
            }
        });
    }
    fn files(&self, ui: &mut Ui, comparable: bool) {
        block(ui, |ui| {
            let plan = self.plan(comparable);
            ui.heading(format!("{} · {}", tr(ui, "Fichiers prévus"), plan.len()));
            egui::ScrollArea::vertical()
                .id_salt("planned output rows")
                .max_height(240.0)
                .show(ui, |ui| {
                    for o in plan {
                        ui.horizontal(|ui| {
                            let path = o
                                .path
                                .strip_prefix(&self.folder)
                                .unwrap_or(&o.path)
                                .display()
                                .to_string();
                            let exists = o.path.exists();
                            let status = tr(ui, if exists { "Existe déjà" } else { "Prêt" });
                            let width = (ui.available_width() - 105.0).max(60.0);
                            ui.allocate_ui_with_layout(
                                vec2(width, 22.),
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.set_min_width(width);
                                    ui.add(egui::Label::new(&path).truncate())
                                        .on_hover_text(path);
                                },
                            );
                            if exists {
                                ui.colored_label(ui.visuals().warn_fg_color, status);
                            } else {
                                ui.weak(status);
                            }
                        });
                    }
                });
        });
    }
    fn conflicts(&mut self, ui: &mut Ui) {
        block(ui, |ui| {
            ui.label(tr(ui, "Si un fichier existe déjà"));
            egui::ComboBox::from_id_salt("export collision")
                .selected_text(tr(ui, self.collision.label()))
                .show_ui(ui, |ui| {
                    for policy in [Collision::Ask, Collision::Skip, Collision::Rename] {
                        ui.selectable_value(&mut self.collision, policy, tr(ui, policy.label()));
                    }
                });
        });
    }
    fn start(&mut self, ctx: &Context, plan: Vec<Output>, stats: Option<Arc<MapStats>>) {
        let total = plan.len();
        let (chart_jobs, files): (Vec<_>, Vec<_>) = plan
            .into_iter()
            .partition(|o| matches!(o.kind, Kind::Chart(_)));
        let sources = self
            .items
            .iter()
            .map(|i| (i.name.clone(), i.source.clone()))
            .collect::<Vec<_>>();
        let view = self.view;
        let players = self.players;
        let (tx, rx) = mpsc::channel();
        let repaint = ctx.clone();
        let viewport = self.window.id();
        std::thread::spawn(move || {
            let mut previous = None;
            let mut loaded: Option<Result<(Arc<Snapshot>, Arc<Map>), String>> = None;
            for o in files {
                if previous != Some(o.row) {
                    loaded = Some(
                        sources[o.row]
                            .1
                            .clone()
                            .read()
                            .map_err(|e| e.to_string())
                            .and_then(|s| s.map().map(|map| (s, map))),
                    );
                    previous = Some(o.row);
                }
                let result = match loaded.as_ref().unwrap() {
                    Ok((snapshot, map)) => encode_file(
                        &o,
                        &sources[o.row].0,
                        snapshot,
                        map,
                        view,
                        players,
                        stats.as_deref(),
                    ),
                    Err(e) => Err(e.clone()),
                };
                if tx
                    .send(ResultRow {
                        path: o.path,
                        result,
                    })
                    .is_err()
                {
                    return;
                }
                repaint.request_repaint_of(viewport);
            }
            drop(tx);
            repaint.request_repaint_of(viewport);
        });
        self.running = Some(Running {
            worker: Some(rx),
            charts: chart_jobs.into(),
            capture: None,
            results: vec![],
            total,
        });
        ctx.request_repaint();
    }
    fn poll(&mut self, ctx: &Context) {
        let Some(r) = self.running.as_mut() else {
            return;
        };
        if let Some(rx) = &r.worker {
            loop {
                match rx.try_recv() {
                    Ok(result) => r.results.push(result),
                    Err(mpsc::TryRecvError::Disconnected) => {
                        r.worker = None;
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }
        }
        if r.capture.is_some() {
            let image = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let egui::Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(image) = image {
                let capture = r.capture.take().unwrap();
                let result = crop(&image, capture.rect, capture.scale)
                    .and_then(|bytes| write_output(&capture.output, &bytes));
                r.results.push(ResultRow {
                    path: capture.output.path,
                    result,
                });
                ctx.request_repaint();
            }
        }
        if r.worker.is_none() && r.charts.is_empty() && r.capture.is_none() {
            self.results = Some(std::mem::take(&mut r.results));
            self.running = None;
        }
    }
    fn render_running(
        &mut self,
        ui: &mut Ui,
        stats: Option<&MapStats>,
        maps: &[(char, &str, &MapStats)],
    ) {
        let r = self.running.as_mut().unwrap();
        ui.heading(tr(ui, "Export en cours…"));
        ui.add(
            egui::ProgressBar::new(r.results.len() as f32 / r.total.max(1) as f32).text(format!(
                "{} / {}",
                r.results.len(),
                r.total
            )),
        );
        let current = r
            .capture
            .as_ref()
            .map(|capture| &capture.output)
            .or_else(|| r.charts.front());
        if let Some(o) = current {
            let Kind::Chart(index) = o.kind else {
                unreachable!()
            };
            let Some(stats) = stats else {
                ui.spinner();
                ui.ctx().request_repaint();
                return;
            };
            let width = ui.available_width().min(1080.);
            let h = (ui.available_height() - 225.).clamp(95., 390.);
            let frame = ui.allocate_ui_with_layout(
                vec2(width, 0.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::Frame::new()
                        .fill(chart_view::chart_surface(ui))
                        .inner_margin(12.)
                        .show(ui, |ui| {
                            ui.set_width(width - 26.);
                            render_chart(ui, index, stats, maps, h);
                        })
                        .response
                        .rect
                },
            );
            let rect = frame.inner;
            // The backend captures a subsequent frame. Keep the same chart
            // painted until the screenshot event has actually arrived.
            if r.capture.is_none() {
                let output = r.charts.pop_front().unwrap();
                if ui.ctx().screen_rect().contains_rect(rect) && ui.clip_rect().contains_rect(rect)
                {
                    r.capture = Some(Capture {
                        rect,
                        scale: ui.ctx().pixels_per_point(),
                        output,
                    });
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Screenshot(
                            egui::UserData::default(),
                        ));
                    ui.ctx().request_repaint();
                } else {
                    r.results.push(ResultRow {
                        path: output.path,
                        result: Err(
                            "Fenêtre trop petite pour exporter le graphique complet.".into()
                        ),
                    });
                    ui.ctx().request_repaint();
                }
            }
        } else {
            ui.spinner();
        }
    }
}

fn chart_title(i: usize) -> &'static str {
    if i == COMPARISON {
        "Comparaison A–D"
    } else {
        TITLES[i]
    }
}
fn render_chart(
    ui: &mut Ui,
    index: usize,
    stats: &MapStats,
    maps: &[(char, &str, &MapStats)],
    height: f32,
) {
    ui.heading(tr(ui, chart_title(index)));
    let figure = if index == COMPARISON {
        chart_data::comparison(maps.iter().map(|(_, _, s)| *s))
    } else {
        chart_data::figure(index, stats)
    };
    chart_view::render_body(ui, &figure, index, height, maps);
}
fn block(ui: &mut Ui, f: impl FnOnce(&mut Ui)) {
    egui::Frame::group(ui.style())
        .inner_margin(10.)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            f(ui);
        });
    ui.add_space(6.);
}
fn player_combo(ui: &mut Ui, players: &mut ExportPlayers) {
    let label = PLAYER_MODES.iter().find(|(m, _)| m == players).unwrap().1;
    egui::ComboBox::from_id_salt("export players")
        .selected_text(tr(ui, label))
        .show_ui(ui, |ui| {
            for (value, label) in PLAYER_MODES {
                ui.selectable_value(players, value, tr(ui, label));
            }
        });
}
fn path_key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}
fn safe_stem(name: &str) -> String {
    let path = Path::new(name);
    let stem = if path
        .extension()
        .and_then(|s| s.to_str())
        .and_then(ExportFormat::from_extension)
        .is_some()
    {
        path.file_stem().and_then(|s| s.to_str()).unwrap_or(name)
    } else {
        name
    };
    safe_name(stem)
}
fn safe_name(name: &str) -> String {
    let mut result: String = name
        .chars()
        .map(|ch| {
            if ch.is_control() || "<>:\"/\\|?*".contains(ch) {
                '_'
            } else {
                ch
            }
        })
        .collect();
    result = result.trim().trim_end_matches(['.', ' ']).into();
    if result.is_empty() {
        result = "Carte".into();
    }
    let device = result.split('.').next().unwrap_or("").to_ascii_uppercase();
    if [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ]
    .contains(&device.as_str())
    {
        result.insert(0, '_');
    }
    result
}
fn unused_path(path: &Path, reserved: &HashSet<String>, check_disk: bool) -> PathBuf {
    let mut candidate = path.to_owned();
    let mut i = 2;
    while reserved.contains(&path_key(&candidate)) || (check_disk && candidate.exists()) {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let ext = path.extension().unwrap_or_default().to_string_lossy();
        candidate = path.with_file_name(format!("{stem}-{i}.{ext}"));
        i += 1;
    }
    candidate
}
fn encode_file(
    o: &Output,
    name: &str,
    snapshot: &Snapshot,
    map: &Map,
    view: MapView,
    players: ExportPlayers,
    stats: Option<&MapStats>,
) -> Result<(), String> {
    let bytes = match o.kind {
        Kind::Edm | Kind::Map => {
            let format = if o.kind == Kind::Edm {
                ExportFormat::Edm
            } else {
                ExportFormat::Map
            };
            let players = if format == ExportFormat::Map {
                ExportPlayers::All
            } else {
                players
            };
            match snapshot {
                Snapshot::Generated(map, data) => {
                    export::encode(map, &data.slots, format, players, data.goods)
                }
                Snapshot::Imported(original, bytes) => {
                    export::reexport(bytes, *original, format, players)
                }
            }
            .map_err(|e| e.to_string())?
        }
        Kind::Global | Kind::Current => map_png(
            map,
            snapshot,
            if o.kind == Kind::Global {
                view.global()
            } else {
                view
            },
        )?,
        Kind::Json | Kind::Csv => {
            let calculated;
            let stats = match stats {
                Some(stats) => stats,
                None => {
                    calculated = MapStats::from_map(map, snapshot.starts(map));
                    &calculated
                }
            };
            let report = Report::new(name, map, stats, snapshot);
            if o.kind == Kind::Json {
                report.json()
            } else {
                report.csv()
            }
        }
        Kind::Chart(_) => return Err("Graphique non rendu.".into()),
    };
    write_output(o, &bytes)
}
fn write_output(o: &Output, data: &[u8]) -> Result<(), String> {
    let parent = o.path.parent().ok_or("Dossier invalide.")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    // The overwrite decision is attached only to files listed and confirmed.
    let path = if o.replace {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        parent.join(format!(".mapgen-export-{id}.tmp"))
    } else {
        o.path.clone()
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    let result = file.write_all(data).and_then(|_| file.sync_all());
    drop(file);
    if let Err(e) = result {
        let _ = fs::remove_file(&path);
        return Err(e.to_string());
    }
    if o.replace {
        if let Err(e) = fs::rename(&path, &o.path) {
            let _ = fs::remove_file(&path);
            return Err(e.to_string());
        }
    }
    Ok(())
}
fn png_bytes(width: usize, height: usize, pixels: &[u8]) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(pixels))
            .map_err(|e| e.to_string())?;
    }
    Ok(bytes)
}
fn crop(image: &egui::ColorImage, rect: Rect, scale: f32) -> Result<Vec<u8>, String> {
    let x = (rect.min.x * scale).floor().max(0.) as usize;
    let y = (rect.min.y * scale).floor().max(0.) as usize;
    let right = (rect.max.x * scale).ceil() as usize;
    let bottom = (rect.max.y * scale).ceil() as usize;
    if x >= right || y >= bottom || right > image.size[0] || bottom > image.size[1] {
        return Err("Capture de graphique incomplète.".into());
    }
    let pixels = (y..bottom)
        .flat_map(|row| {
            image.pixels[row * image.size[0] + x..row * image.size[0] + right]
                .iter()
                .flat_map(|c| c.to_array())
        })
        .collect::<Vec<_>>();
    png_bytes(right - x, bottom - y, &pixels)
}
fn map_png(map: &Map, snapshot: &Snapshot, view: MapView) -> Result<Vec<u8>, String> {
    let side = map.side();
    let starts = snapshot.starts(map);
    let colors = match view.layer {
        Layer::Global => map
            .global_rgb()
            .chunks_exact(3)
            .map(|p| Color32::from_rgb(p[0], p[1], p[2]))
            .collect(),
        Layer::Territories => MapImage::territory_pixels(map, starts.iter().copied()),
        Layer::Heatmap => crate::heatmap::render(map, view.heatmap),
        Layer::Departures => crate::departure_view::pixels(map, view.filter)?,
        layer => layer.pixels(map),
    };
    let raster = project_pixels(&colors, side, view.projection, &starts, view.starts);
    png_bytes(raster.0, side, &raster.1)
}
fn project_pixels(
    colors: &[Color32],
    side: usize,
    projection: Projection,
    starts: &[(usize, (u32, u32))],
    markers: bool,
) -> (usize, Vec<u8>) {
    let shear = if projection == Projection::Oblique {
        side.div_ceil(2)
    } else {
        0
    };
    let width = side + shear;
    let shift = |y: usize| {
        if shear > 0 {
            shear - (y.div_ceil(2)).min(shear)
        } else {
            0
        }
    };
    let mut out = vec![0; 4 * width * side];
    for y in 0..side {
        for x in 0..side {
            let i = 4 * (y * width + x + shift(y));
            out[i..i + 4].copy_from_slice(&colors[y * side + x].to_array());
        }
    }
    if markers {
        for &(slot, (x, y)) in starts {
            let (x, y) = (x as usize, y as usize);
            if x >= side || y >= side {
                continue;
            }
            let (cx, cy) = ((x + shift(y)) as i32, y as i32);
            let (r, g, b) = PLAYER_COLORS[slot % PLAYER_COLORS.len()];
            for dy in -6i32..=6 {
                for dx in -6i32..=6 {
                    let (px, py) = (cx + dx, cy + dy);
                    let d = dx * dx + dy * dy;
                    if d > 36 || px < 0 || py < 0 || px >= width as i32 || py >= side as i32 {
                        continue;
                    }
                    let color = if d >= 19 {
                        [r, g, b, 255]
                    } else {
                        [20, 20, 20, 255]
                    };
                    let index = 4 * (py as usize * width + px as usize);
                    out[index..index + 4].copy_from_slice(&color);
                }
            }
            let text = (slot + 1).to_string();
            let origin = cx - ((text.len() * 4 - 1) / 2) as i32;
            const DIGITS: [u16; 10] = [
                0b111101101101111,
                0b010110010010111,
                0b111001111100111,
                0b111001111001111,
                0b101101111001001,
                0b111100111001111,
                0b111100111101111,
                0b111001001001001,
                0b111101111101111,
                0b111101111001111,
            ];
            for (j, digit) in text.bytes().enumerate() {
                let bits = DIGITS[(digit - b'0') as usize];
                for k in 0..15 {
                    if bits & (1 << (14 - k)) == 0 {
                        continue;
                    }
                    let (px, py) = (origin + (j * 4 + k % 3) as i32, cy - 2 + (k / 3) as i32);
                    if px >= 0 && py >= 0 && px < width as i32 && py < side as i32 {
                        let i = 4 * (py as usize * width + px as usize);
                        out[i..i + 4].copy_from_slice(&[255; 4]);
                    }
                }
            }
        }
    }
    (width, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_projection() {
        assert_eq!(safe_stem("CON.map"), "_CON");
        assert_eq!(safe_name("../a:b"), ".._a_b");
        let c = vec![Color32::RED; 16];
        let (w, p) = project_pixels(&c, 4, Projection::Oblique, &[], false);
        assert_eq!(w, 6);
        assert_eq!(p.chunks_exact(4).filter(|p| p[3] == 255).count(), 16);
    }
    #[test]
    fn preserve_existing_files() {
        let dir = std::env::temp_dir().join(format!("mapgen-export-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.map");
        fs::write(&path, b"old").unwrap();
        let mut o = Output {
            row: 0,
            kind: Kind::Map,
            path: path.clone(),
            replace: false,
        };
        assert!(write_output(&o, b"new").is_err());
        assert_eq!(fs::read(&path).unwrap(), b"old");
        o.replace = true;
        write_output(&o, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        let _ = fs::remove_dir_all(dir);
    }
}
