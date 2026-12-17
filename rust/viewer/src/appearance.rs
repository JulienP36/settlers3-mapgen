use std::{collections::HashMap, fs, path::PathBuf, sync::OnceLock};

use eframe::egui::{self, Context, Id, TextureHandle, TextureOptions, Ui};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    French,
    English,
    German,
    Spanish,
}

impl Language {
    pub const ALL: [Self; 4] = [Self::French, Self::English, Self::German, Self::Spanish];

    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|lang| lang.code() == code)
            .unwrap_or_default()
    }

    pub fn current(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(Id::new("mapgen.language")))
            .unwrap_or_default()
    }

    fn code(self) -> &'static str {
        ["fr", "en", "de", "es"][self as usize]
    }

    fn name(self) -> &'static str {
        ["Français", "English", "Deutsch", "Español"][self as usize]
    }

    pub fn text<'a>(self, key: &'a str) -> &'a str {
        if self == Self::French {
            return key;
        }
        static CATALOG: OnceLock<HashMap<&'static str, [&'static str; 3]>> = OnceLock::new();
        let entries = CATALOG.get_or_init(|| {
            include_str!("../locales/interface.tsv")
                .lines()
                .filter_map(|line| {
                    let mut fields = line.split('\t');
                    Some((
                        fields.next()?,
                        [fields.next()?, fields.next()?, fields.next()?],
                    ))
                })
                .collect()
        });
        entries
            .get(key)
            .map(|values| values[self as usize - 1])
            .unwrap_or(key)
    }
}

pub fn tr<'a>(ui: &Ui, key: &'a str) -> &'a str {
    Language::current(ui.ctx()).text(key)
}

pub fn read_ui_text(name: &str) -> Option<String> {
    let path = Appearance::path()?.with_file_name(format!("rust-viewer-{name}"));
    fs::read_to_string(path).ok()
}

pub fn write_ui_text(name: &str, value: &str) {
    if let Some(path) = Appearance::path().map(|p| p.with_file_name(format!("rust-viewer-{name}")))
    {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
            let _ = fs::write(path, value);
        }
    }
}

pub fn read_ui_flag(name: &str, default: bool) -> bool {
    read_ui_text(name).map_or(default, |s| s.trim() == "true")
}

pub fn write_ui_flag(name: &str, value: bool) {
    write_ui_text(name, if value { "true" } else { "false" });
}

#[derive(Default)]
pub struct Appearance {
    language: Language,
    light: bool,
    system_scale: bool,
}

impl Appearance {
    pub(crate) fn path() -> Option<PathBuf> {
        let root = if cfg!(windows) {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config"))
                })
        }?;
        Some(root.join("Settlers3MapGen").join("rust-viewer-appearance"))
    }

    pub fn load(ctx: &Context) -> Self {
        let contents = Self::path()
            .and_then(|path| fs::read_to_string(path).ok())
            .unwrap_or_default();
        let appearance = Self {
            language: Language::from_code(contents.lines().next().unwrap_or_default()),
            light: contents.lines().nth(1) == Some("light"),
            system_scale: contents.lines().nth(2) == Some("system"),
        };
        appearance.apply(ctx);
        appearance
    }

    fn apply(&self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(Id::new("mapgen.language"), self.language));
        let mut visuals = if self.light {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        let rgb = egui::Color32::from_rgb;
        if !self.light {
            visuals.panel_fill = rgb(28, 30, 32);
            visuals.window_fill = rgb(32, 36, 40);
            visuals.extreme_bg_color = rgb(15, 18, 20);
            visuals.faint_bg_color = rgb(34, 38, 42);
            visuals.widgets.noninteractive.fg_stroke.color = rgb(235, 239, 242);
            visuals.widgets.inactive.bg_fill = rgb(43, 47, 51);
            visuals.widgets.inactive.weak_bg_fill = rgb(43, 47, 51);
            visuals.widgets.inactive.bg_stroke.color = rgb(72, 81, 89);
            visuals.widgets.inactive.fg_stroke.color = rgb(235, 239, 242);
            visuals.widgets.hovered.bg_fill = rgb(52, 61, 68);
            visuals.widgets.hovered.weak_bg_fill = rgb(52, 61, 68);
            visuals.widgets.hovered.fg_stroke.color = rgb(246, 248, 250);
            visuals.selection.bg_fill = rgb(22, 60, 81);
            visuals.selection.stroke.color = rgb(142, 216, 252);
        }
        ctx.set_visuals(visuals);
    }

    fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Ok(());
        };
        let Some(parent) = path.parent() else {
            return Ok(());
        };
        fs::create_dir_all(parent)?;
        let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
        let theme = if self.light { "light" } else { "dark" };
        fs::write(
            &temporary,
            format!(
                "{}\n{theme}\n{}\n",
                self.language.code(),
                if self.system_scale {
                    "system"
                } else {
                    "native"
                }
            ),
        )?;
        fs::rename(temporary, path)
    }

    pub fn sync_scale(&self, ctx: &Context) {
        let native = ctx.native_pixels_per_point().unwrap_or(1.0);
        let scale = if self.system_scale { 1.0 } else { 1.0 / native };
        if (ctx.zoom_factor() - scale).abs() > 0.001 {
            ctx.set_zoom_factor(scale);
        }
    }

    pub fn controls(&mut self, ui: &mut Ui, sprites: &Sprites) {
        let before = self.system_scale;
        ui.menu_button("⚙", |ui| {
            ui.strong(tr(ui, "Affichage"));
            ui.radio_value(
                &mut self.system_scale,
                false,
                tr(ui, "Native (100 % · pixels 1:1)"),
            );
            ui.radio_value(
                &mut self.system_scale,
                true,
                tr(ui, "Suivre la mise à l’échelle Windows"),
            );
            ui.separator();
            ui.label("Ctrl + O · Ctrl + S");
        });
        if before != self.system_scale {
            self.sync_scale(ui.ctx());
            let _ = self.save();
        }
        let current = self.language;
        let theme = if self.light {
            &sprites.sun
        } else {
            &sprites.moon
        };
        let tooltip = if self.light {
            "Thème clair · passer au thème sombre"
        } else {
            "Thème sombre · passer au thème clair"
        };
        let change_theme = ui
            .add_sized([36.0, 34.0], egui::Button::image(icon(theme)))
            .on_hover_text(current.text(tooltip))
            .clicked();
        let flag = &sprites.flags[current as usize];
        egui::menu::menu_custom_button(
            ui,
            egui::Button::image_and_text(icon(flag), current.name()),
            |ui| {
                for language in Language::ALL {
                    let button = egui::Button::image_and_text(
                        icon(&sprites.flags[language as usize]),
                        language.name(),
                    )
                    .selected(language == current);
                    if ui.add(button).clicked() {
                        self.language = language;
                        ui.close_menu();
                    }
                }
            },
        )
        .response
        .on_hover_text(current.text("Langue"));
        if change_theme {
            self.light = !self.light;
        }
        if change_theme || self.language != current {
            self.apply(ui.ctx());
            if let Err(error) = self.save() {
                eprintln!("MapGen appearance: {error}");
            }
        }
    }
}

pub fn icon(texture: &TextureHandle) -> egui::Image<'_> {
    egui::Image::new(texture).fit_to_exact_size(texture.size_vec2())
}

pub struct Sprites {
    flags: [TextureHandle; 4],
    sun: TextureHandle,
    moon: TextureHandle,
    pub open: TextureHandle,
    pub export: TextureHandle,
    pub dice: TextureHandle,
    pub projection_square: TextureHandle,
    pub projection_oblique: TextureHandle,
    pub recenter: TextureHandle,
    pub map: TextureHandle,
    pub starts: TextureHandle,
    pub generator: TextureHandle,
    pub generator_sections: [TextureHandle; 8],
    pub generator_minerals: [TextureHandle; 5],
    pub reset: TextureHandle,
    pub archetype: TextureHandle,
    pub brand: TextureHandle,
}

impl Sprites {
    pub fn load(ctx: &Context) -> Self {
        macro_rules! asset {
            ($name:literal,$path:literal) => {
                ctx.load_texture(
                    $name,
                    decode(include_bytes!($path)),
                    TextureOptions::NEAREST,
                )
            };
        }
        Self {
            flags: [
                asset!("flag-fr", "../assets/drapeau_fr.png"),
                asset!("flag-en", "../assets/drapeau_en.png"),
                asset!("flag-de", "../assets/drapeau_de.png"),
                asset!("flag-es", "../assets/drapeau_es.png"),
            ],
            sun: asset!("sun", "../assets/soleil.png"),
            moon: asset!("moon", "../assets/lune.png"),
            open: asset!("open", "../../../assets/sprites/mask_editor/import.png"),
            export: asset!("export", "../../../assets/sprites/mask_editor/export.png"),
            dice: asset!("dice", "../../../assets/sprites/ui/seed_dice.png"),
            projection_square: asset!("projection-square", "../assets/projection_carree.png"),
            projection_oblique: asset!("projection-oblique", "../assets/projection_penchee.png"),
            recenter: asset!("recenter", "../assets/recadrer.png"),
            map: asset!("map", "../../../assets/sprites/views/global.png"),
            starts: asset!("starts", "../assets/drapeau.png"),
            generator: asset!("generator", "../assets/marteau.png"),
            generator_sections: [
                asset!("custom-minerals", "../assets/generator/minerais.png"),
                asset!("custom-fish", "../assets/generator/poissons.png"),
                asset!("custom-river", "../assets/generator/riviere.png"),
                asset!("custom-terrain", "../assets/montagne.png"),
                asset!("custom-trees", "../assets/generator/arbre.png"),
                asset!("custom-stone", "../../../assets/sprites/heatmap/building_stones.png"),
                asset!("custom-decor", "../assets/generator/champignon.png"),
                asset!("custom-starts", "../assets/drapeau.png"),
            ],
            generator_minerals: [
                asset!("custom-coal", "../assets/generator/charbon.png"),
                asset!("custom-iron", "../assets/generator/minerai_fer.png"),
                asset!("custom-gold", "../assets/generator/minerai_or.png"),
                asset!("custom-gems", "../assets/generator/gemmes.png"),
                asset!("custom-sulfur", "../assets/generator/soufre.png"),
            ],
            reset: asset!("custom-reset", "../../../assets/sprites/mask_editor/refresh.png"),
            archetype: asset!("archetype", "../assets/montagne.png"),
            brand: asset!("brand", "../../../assets/Settlers3MapGen.png"),
        }
    }
}

fn decode(bytes: &[u8]) -> egui::ColorImage {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info().expect("bundled sprite PNG");
    let mut output = vec![0; reader.output_buffer_size().expect("bundled sprite size")];
    let frame = reader
        .next_frame(&mut output)
        .expect("bundled sprite pixels");
    let size = [frame.width as usize, frame.height as usize];
    let output = &output[..frame.buffer_size()];
    match frame.color_type {
        png::ColorType::Rgba => egui::ColorImage::from_rgba_unmultiplied(size, output),
        png::ColorType::Rgb => egui::ColorImage::from_rgb(size, output),
        png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha => {
            let rgba: Vec<_> = if frame.color_type == png::ColorType::Grayscale {
                output
                    .iter()
                    .flat_map(|&gray| [gray, gray, gray, 255])
                    .collect()
            } else {
                output
                    .chunks_exact(2)
                    .flat_map(|p| [p[0], p[0], p[0], p[1]])
                    .collect()
            };
            egui::ColorImage::from_rgba_unmultiplied(size, &rgba)
        }
        png::ColorType::Indexed => unreachable!("PNG decoder expands indexed sprites"),
    }
}
