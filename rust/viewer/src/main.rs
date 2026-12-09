#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod analysis_view;
mod camera;
mod custom;
mod departure_view;
mod generation;
mod island_view;
mod relief_view;

use std::{
    cell::OnceCell,
    fs,
    sync::{mpsc, Arc},
};

use eframe::egui::{
    self, epaint::Vertex, pos2, vec2, Color32, Context, Mesh, Pos2, Rect, RichText, Sense, Stroke,
    TextureHandle, TextureOptions,
};
use mapgen_edm::Map;

use analysis_view::{Layer, Panel};
use camera::{Camera, Projection};
use custom::Custom;
use departure_view::{DepartureView, Filter};
use generation::Generation;
use island_view::IslandView;
use mapgen_edm::{
    analysis::MapStats,
    export::{ExportGoods, ExportSlot},
    relief::{IslandCheck, PlayableMap},
};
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

struct GeneratedData {
    goods: ExportGoods,
    slots: Vec<ExportSlot>,
    checks: Vec<IslandCheck>,
}

enum Analysis {
    Idle,
    Pending(mpsc::Receiver<Box<MapStats>>),
    Ready(Box<MapStats>),
    Failed,
}

struct MapImage {
    name: String,
    map: Arc<Map>,
    texture: TextureHandle,
    generated: Option<GeneratedData>,
    stats: Analysis,
    height: OnceCell<TextureHandle>,
    resources: OnceCell<TextureHandle>,
    departures: DepartureView,
}

impl MapImage {
    fn load(ctx: &Context, bytes: &[u8], name: String) -> Result<Self, String> {
        let map = Map::from_bytes(bytes).map_err(|error| error.to_string())?;
        Self::new(ctx, map, name, None)
    }

    fn generated(ctx: &Context, name: String, result: PlayableMap) -> Result<Self, String> {
        Self::new(
            ctx,
            result.map,
            name,
            Some(GeneratedData {
                goods: result.goods,
                slots: result.slots,
                checks: result.checks,
            }),
        )
    }

    fn new(
        ctx: &Context,
        map: Map,
        name: String,
        generated: Option<GeneratedData>,
    ) -> Result<Self, String> {
        let side = map.side();
        if side == 0 || side > ctx.input(|input| input.max_texture_side) {
            return Err(format!("Dimension non affichable ({side} × {side})"));
        }
        let image = egui::ColorImage::from_rgb([side, side], &map.global_rgb());
        let texture = ctx.load_texture(&name, image, TextureOptions::NEAREST);
        Ok(Self {
            name,
            map: Arc::new(map),
            texture,
            generated,
            stats: Analysis::Idle,
            height: OnceCell::new(),
            resources: OnceCell::new(),
            departures: DepartureView::default(),
        })
    }

    fn texture(&self, layer: Layer, filter: Filter, ctx: &Context) -> &TextureHandle {
        match layer {
            Layer::Global => &self.texture,
            Layer::Departures => self.departures.texture(filter).unwrap_or(&self.texture),
            Layer::Height => self.height.get_or_init(|| layer.texture(&self.map, ctx)),
            Layer::Resources => self.resources.get_or_init(|| layer.texture(&self.map, ctx)),
        }
    }

    fn request_analysis(&mut self, ctx: &Context) {
        match &self.stats {
            Analysis::Idle => {
                let (send, receive) = mpsc::channel();
                let map = Arc::clone(&self.map);
                let starts: Vec<_> = match &self.generated {
                    Some(data) => data
                        .slots
                        .iter()
                        .enumerate()
                        .filter_map(|(i, slot)| slot.position.map(|pos| (i, pos)))
                        .collect(),
                    None => map.starts().iter().copied().enumerate().collect(),
                };
                let ctx = ctx.clone();
                let spawned = std::thread::Builder::new()
                    .name("map analysis".into())
                    .spawn(move || {
                        let stats = MapStats::from_map(&map, starts);
                        if send.send(Box::new(stats)).is_ok() {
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

struct Viewer {
    image: MapImage,
    custom: Custom,
    generation: Generation,
    camera: Option<Camera>,
    relief_camera: Option<Camera>,
    relief: ReliefView,
    view: View,
    islands: IslandView,
    island_camera: Option<Camera>,
    projection: Projection,
    show_starts: bool,
    show_custom: bool,
    panel: Panel,
    layer: Layer,
    departure_filter: Filter,
    chart: usize,
    error: Option<String>,
}

impl Viewer {
    fn reference(ctx: &Context) -> Result<Self, String> {
        Ok(Self {
            image: MapImage::load(ctx, REFERENCE, REFERENCE_NAME.to_owned())?,
            custom: Custom::default(),
            generation: Generation::default(),
            camera: None,
            relief_camera: None,
            relief: ReliefView::default(),
            view: View::Map,
            islands: IslandView::default(),
            island_camera: None,
            projection: Projection::Oblique,
            show_starts: true,
            show_custom: false,
            panel: Panel::Generation,
            layer: Layer::Global,
            departure_filter: Filter::default(),
            chart: 0,
            error: None,
        })
    }

    fn replace(&mut self, result: Result<MapImage, String>) {
        match result {
            Ok(image) => {
                self.generation.close_export();
                self.image = image;
                self.view = View::Map;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn handle_drop(&mut self, ctx: &Context) {
        let path = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .last()
                .and_then(|file| file.path.clone())
        });
        let Some(path) = path else { return };
        let name = path
            .file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy();
        let supported = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("edm") || ext.eq_ignore_ascii_case("map"));
        let result = if supported {
            fs::read(&path)
                .map_err(|error| error.to_string())
                .and_then(|bytes| MapImage::load(ctx, &bytes, name.to_string()))
        } else {
            Err("Le fichier doit être une carte .EDM ou .MAP".to_owned())
        };
        self.replace(result.map_err(|error| format!("{name} — {error}")));
    }

    fn toolbar(&mut self, ctx: &Context) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                ui.heading("Settlers III MapGen");
                ui.separator();
                if self.view == View::Relief {
                    ui.label(RichText::new("Aperçu du relief").strong());
                } else if self.view == View::Islands {
                    ui.label(RichText::new("Aperçu des îles").strong());
                } else {
                    ui.label(RichText::new(&self.image.name).strong());
                    ui.weak(format!(
                        "{} × {}  ·  {} départs",
                        self.image.map.side(),
                        self.image.map.side(),
                        self.image.map.starts().len()
                    ));
                    if self.image.name != REFERENCE_NAME
                        && ui.button("Carte de référence").clicked()
                    {
                        self.replace(MapImage::load(ctx, REFERENCE, REFERENCE_NAME.to_owned()));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.projection, Projection::Square, "Carré");
                ui.selectable_value(&mut self.projection, Projection::Oblique, "Oblique");
                ui.separator();
                ui.selectable_value(&mut self.view, View::Map, "Carte");
                ui.selectable_value(&mut self.view, View::Relief, "Relief");
                if self.view != View::Islands || self.islands.stage.shows_starts() {
                    ui.separator();
                    ui.checkbox(&mut self.show_starts, "Départs");
                }
                ui.selectable_value(&mut self.view, View::Islands, "Îles");
                if self.view == View::Map {
                    egui::ComboBox::from_id_salt("map layer")
                        .selected_text(self.layer.label())
                        .show_ui(ui, |ui| {
                            for layer in [
                                Layer::Global,
                                Layer::Height,
                                Layer::Resources,
                                Layer::Departures,
                            ] {
                                ui.selectable_value(&mut self.layer, layer, layer.label());
                            }
                        });
                    ui.toggle_value(&mut self.show_custom, "Custom");
                    ui.separator();
                    for (panel, label) in [
                        (Panel::Generation, "Génération"),
                        (Panel::Diagnostics, "Diagnostics"),
                        (Panel::Statistics, "Statistiques"),
                        (Panel::Charts, "Graphiques"),
                    ] {
                        if ui
                            .selectable_label(!self.show_custom && self.panel == panel, label)
                            .clicked()
                        {
                            self.show_custom = false;
                            self.panel = panel;
                        }
                    }
                    ui.weak("Déposer un fichier .EDM ou .MAP");
                }
            });
            if self.view == View::Map && self.layer == Layer::Departures {
                ui.horizontal_wrapped(|ui| self.departure_filter.controls(ui));
                self.image
                    .departures
                    .request(ctx, &self.image.map, self.departure_filter);
                ui.horizontal_wrapped(|ui| self.image.departures.legend(ui, self.departure_filter));
            }
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.add_space(5.0);
        });
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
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
                self.image
                    .texture(self.layer, self.departure_filter, ui.ctx()),
                &mut self.camera,
            )
        };
        let mut zoom = 1.0;
        let mut fit = false;
        ui.horizontal(|ui| {
            if ui.button("−").on_hover_text("Dézoomer").clicked() {
                zoom = 0.8;
            }
            if ui.button("+").on_hover_text("Zoomer").clicked() {
                zoom = 1.25;
            }
            fit = ui.button("Ajuster").clicked();
            if let Some(camera) = camera.as_ref() {
                ui.monospace(format!("{:.0} %", 100.0 * camera.scale));
            }
            ui.separator();
            ui.weak("Molette pour zoomer · glisser pour déplacer");
        });

        let canvas_size = vec2(
            ui.available_width(),
            (ui.available_height() - 34.0).max(1.0),
        );
        let (response, painter) = ui.allocate_painter(canvas_size, Sense::drag());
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

        painter.rect_filled(rect, 5.0, ui.visuals().extreme_bg_color);
        draw_raster(&painter, rect, camera, projection, side, texture);
        if self.show_starts {
            if self.view == View::Map {
                if let Some(data) = &self.image.generated {
                    let starts = data
                        .slots
                        .iter()
                        .enumerate()
                        .filter_map(|(i, slot)| slot.position.map(|point| (i, point)));
                    draw_starts(&painter, rect, camera, projection, side, starts);
                } else {
                    let starts = self.image.map.starts().iter().copied().enumerate();
                    draw_starts(&painter, rect, camera, projection, side, starts);
                }
            } else if self.view == View::Islands && self.islands.stage.shows_starts() {
                if let Some(preview) = &self.islands.preview {
                    draw_starts(&painter, rect, camera, projection, side, preview.starts());
                }
            } else if self.view == View::Relief
                && self.relief.stage == relief_view::ReliefStage::Content
            {
                if let Some(preview) = &self.relief.preview {
                    draw_starts(&painter, rect, camera, projection, side, preview.starts());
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
            ui.weak("Survoler la carte pour lire une case.");
        }
    }
}

impl eframe::App for Viewer {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.handle_drop(ctx);
        if let Some(result) = self.generation.poll() {
            self.replace(result.and_then(|(name, result)| MapImage::generated(ctx, name, result)));
            self.show_custom = false;
        }
        if self.relief.poll(ctx) {
            self.relief_camera = None;
        }
        if self.islands.poll(ctx) {
            self.island_camera = None;
        }
        self.toolbar(ctx);
        if self.view == View::Islands {
            egui::SidePanel::right("island panel")
                .resizable(true)
                .default_width(345.0)
                .width_range(302.0..=470.0)
                .show(ctx, |ui| self.islands.show(ui));
        } else if self.view == View::Relief {
            egui::SidePanel::right("relief panel")
                .resizable(true)
                .default_width(345.0)
                .width_range(302.0..=470.0)
                .show(ctx, |ui| self.relief.show(ui));
        } else if self.show_custom {
            egui::SidePanel::right("custom panel")
                .resizable(true)
                .default_width(345.0)
                .width_range(302.0..=470.0)
                .show(ctx, |ui| self.custom.show(ui));
        } else if self.panel != Panel::Generation {
            self.image.request_analysis(ctx);
            egui::SidePanel::right("analysis panel")
                .resizable(true)
                .default_width(430.0)
                .width_range(302.0..=620.0)
                .show(ctx, |ui| {
                    analysis_view::show(ui, &self.image, self.panel, &mut self.chart)
                });
        } else {
            egui::SidePanel::right("generation panel")
                .resizable(true)
                .default_width(345.0)
                .width_range(302.0..=500.0)
                .show(ctx, |ui| self.generation.panel(ui, &self.image));
        }
        self.generation.export_dialog(ctx, &self.image);
        egui::CentralPanel::default().show(ctx, |ui| self.canvas(ui));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1250.0, 820.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Settlers III MapGen — Prototype Rust",
        options,
        Box::new(|cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = vec2(8.0, 6.0);
            cc.egui_ctx.set_style(style);
            Ok(Box::new(Viewer::reference(&cc.egui_ctx)?))
        }),
    )
}
