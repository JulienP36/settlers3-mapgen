use std::ops::RangeInclusive;

use eframe::egui::{self, Ui};

const MINERALS: [&str; 5] = ["Charbon", "Fer", "Or", "Gemmes", "Soufre"];

pub struct Custom {
    mineral_method: usize,
    occupancy: f32,
    variation: usize,
    shares: [f32; 5],
    quantities: [i32; 5],
    fish_fill: f32,
    fish_quantity: i32,
    near_shore: bool,
    band: i32,
    tree_quota: f32,
    palm_quota: f32,
    saplings: bool,
    global_pool: bool,
    sapling_share: f32,
    sapling_quota: f32,
    placement: usize,
    forests: bool,
    forest_share: f32,
    forest_size: f32,
    forest_variation: f32,
}

impl Default for Custom {
    fn default() -> Self {
        // Profil Amélioré, valeurs des sections Custom de la R4.
        Self {
            mineral_method: 1,
            occupancy: 90.0,
            variation: 1,
            shares: [52.5, 22.5, 15.0, 5.0, 5.0],
            quantities: [10; 5],
            fish_fill: 50.0,
            fish_quantity: 10,
            near_shore: true,
            band: 12,
            tree_quota: 100.0,
            palm_quota: 100.0,
            saplings: true,
            global_pool: false,
            sapling_share: 0.0,
            sapling_quota: 39.0,
            placement: 1,
            forests: true,
            forest_share: 30.0,
            forest_size: 21.6,
            forest_variation: 0.0,
        }
    }
}

impl Custom {
    pub fn show(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Custom");
            if ui.button("Réinitialiser").clicked() {
                *self = Self::default();
            }
        });
        ui.label("Réglages d’essai · sans effet sur la carte chargée");
        ui.separator();
        egui::ScrollArea::vertical()
            .id_salt("custom scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 7.0;
                section(ui, "Minerais", |ui| self.minerals(ui));
                section(ui, "Poissons", |ui| self.fish(ui));
                section(ui, "Arbres", |ui| self.trees(ui));
            });
    }

    fn minerals(&mut self, ui: &mut Ui) {
        grid(ui, "mineral setup", |ui| {
            choice(
                ui,
                "Placement des gisements",
                &mut self.mineral_method,
                &["Classique", "Amélioré", "Pixels aléatoires"],
            );
            percent(ui, "Occupation des montagnes", &mut self.occupancy, 100.0);
            choice(
                ui,
                "Taille des gisements",
                &mut self.variation,
                &["Peu variable", "Normale", "Très variable"],
            );
        });
        ui.add_space(4.0);
        egui::Grid::new("five minerals")
            .striped(true)
            .min_col_width(74.0)
            .show(ui, |ui| {
                ui.strong("Minerai");
                ui.strong("Part");
                ui.strong("Qté moyenne");
                ui.end_row();
                for ((name, share), quantity) in MINERALS
                    .into_iter()
                    .zip(&mut self.shares)
                    .zip(&mut self.quantities)
                {
                    ui.label(name);
                    number(ui, share, 0.0..=100.0, " %", 0.5, 1);
                    number(ui, quantity, 1..=15, "", 1.0, 0);
                    ui.end_row();
                }
            });
        ui.weak(format!(
            "Total des parts · {:.1} %",
            self.shares.iter().sum::<f32>()
        ));
    }

    fn fish(&mut self, ui: &mut Ui) {
        grid(ui, "fish setup", |ui| {
            percent(ui, "Remplissage global", &mut self.fish_fill, 100.0);
            ui.label("Quantité moyenne");
            number(ui, &mut self.fish_quantity, 1..=15, "", 1.0, 0);
            ui.end_row();
        });
        ui.checkbox(&mut self.near_shore, "Près des côtes");
        ui.add_enabled_ui(self.near_shore, |ui| {
            grid(ui, "coastal band", |ui| {
                ui.label("Largeur de la bande côtière");
                number(ui, &mut self.band, 1..=4096, " cases", 1.0, 0);
                ui.end_row();
            });
        });
    }

    fn trees(&mut self, ui: &mut Ui) {
        grid(ui, "tree quotas", |ui| {
            percent(ui, "Quota d’arbres adultes", &mut self.tree_quota, 500.0);
            percent(ui, "Quota de palmiers", &mut self.palm_quota, 500.0);
        });
        ui.checkbox(&mut self.saplings, "Activer les pousses");
        ui.add_enabled_ui(self.saplings, |ui| {
            ui.checkbox(&mut self.global_pool, "Inclure dans le quota global");
            grid(ui, "sapling quotas", |ui| {
                if self.global_pool {
                    percent(
                        ui,
                        "Part réservée dans le quota",
                        &mut self.sapling_share,
                        100.0,
                    );
                } else {
                    percent(
                        ui,
                        "Quota séparé de pousses",
                        &mut self.sapling_quota,
                        200.0,
                    );
                }
                choice(
                    ui,
                    "Placement des pousses",
                    &mut self.placement,
                    &["Partout", "En forêt", "Hors forêt"],
                );
            });
        });
        ui.checkbox(&mut self.forests, "Activer les forêts");
        ui.add_enabled_ui(self.forests, |ui| {
            grid(ui, "forests", |ui| {
                percent(
                    ui,
                    "Part des arbres en forêt",
                    &mut self.forest_share,
                    100.0,
                );
                ui.label("Arbres par forêt");
                number(ui, &mut self.forest_size, 1.0..=100.0, "", 0.5, 1);
                ui.end_row();
                percent(ui, "Variation de taille", &mut self.forest_variation, 100.0);
            });
        });
    }
}

fn section(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show(ui, |ui| {
            ui.add_space(3.0);
            content(ui);
            ui.add_space(5.0);
        });
    ui.separator();
}

fn grid(ui: &mut Ui, id: &str, content: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id)
        .num_columns(2)
        .min_col_width(80.0)
        .show(ui, content);
}

fn choice(ui: &mut Ui, label: &str, selected: &mut usize, names: &[&str]) {
    ui.label(label);
    egui::ComboBox::from_id_salt(label)
        .width(105.0)
        .selected_text(names[*selected])
        .show_ui(ui, |ui| {
            for (index, name) in names.iter().enumerate() {
                ui.selectable_value(selected, index, *name);
            }
        });
    ui.end_row();
}

fn percent(ui: &mut Ui, label: &str, value: &mut f32, max: f32) {
    ui.label(label);
    number(ui, value, 0.0..=max, " %", 0.5, 1);
    ui.end_row();
}

fn number<N: egui::emath::Numeric>(
    ui: &mut Ui,
    value: &mut N,
    range: RangeInclusive<N>,
    suffix: &str,
    speed: f64,
    decimals: usize,
) {
    ui.add_sized(
        [75.0, 22.0],
        egui::DragValue::new(value)
            .range(range)
            .suffix(suffix)
            .speed(speed)
            .max_decimals(decimals),
    );
}
