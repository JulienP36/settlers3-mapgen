use crate::{
    appearance::{icon, read_ui_flag, tr, write_ui_flag, Language, Sprites},
    generation::choice,
};
use eframe::egui::{self, Align, Button, Frame, RichText, Ui};
use mapgen_edm::relief::{
    CustomResources, DecorationFamily, DecorationProfile, DepositVariation, EngineMode,
    FishProfile, Geography, MineralAlgorithm, MineralProfile, MineralZoneAllocation,
    MineralZoneShape, RiverAlgorithm, RiverProfile, SaplingPlacement, StartMineralsProfile,
    StartObjectsProfile, StartSwampProfile, StoneProfile, SwampShape, TerrainFamily,
    TerrainProfile, TreeProfile, MAX_CORE_CELLS,
};

const SECTIONS: [&str; 8] = [
    "Minerais",
    "Poissons",
    "Rivières",
    "Terrains",
    "Arbres",
    "Pierres de construction",
    "Décorations",
    "Bonus de départ",
];
const MINERALS: [&str; 5] = ["Charbon", "Fer", "Or", "Gemmes", "Soufre"];
const LAYOUT_KEY: &str = "generator-sidebar";
const MIN_TWO_COLUMNS: f32 = 600.0;
const MIN_SIDEBAR: f32 = 490.0;

#[derive(Clone, PartialEq)]
pub(crate) struct Custom {
    pub base: EngineMode,
    pub profile: CustomResources,
}

impl Default for Custom {
    fn default() -> Self {
        Self::from_base(EngineMode::Upgraded)
    }
}

impl Custom {
    pub fn from_base(base: EngineMode) -> Self {
        Self {
            base,
            profile: CustomResources::preset(base),
        }
    }

    fn show_base(&mut self, ui: &mut Ui, is_custom: bool) {
        let lang = Language::current(ui.ctx());
        ui.label(tr(ui, "Profil de base"));
        let engines = [
            (EngineMode::Classic, "Classique"),
            (EngineMode::Upgraded, "Amélioré"),
        ];
        if !is_custom {
            ui.label(
                lang.text(
                    engines
                        .iter()
                        .find(|(engine, _)| *engine == self.base)
                        .unwrap()
                        .1,
                ),
            );
            return;
        }
        let mut selected = self.base;
        if choice(ui, "custom_base", 104., &mut selected, &engines, lang) {
            let old = CustomResources::preset(self.base);
            let new = CustomResources::preset(selected);
            if self.profile.minerals == old.minerals {
                self.profile.minerals = new.minerals;
            }
            if self.profile.fish == old.fish {
                self.profile.fish = new.fish;
            }
            for family in TerrainFamily::ALL {
                let rate = self.profile.terrains.rate_mut(family);
                if *rate == old.terrains.rate(family) {
                    *rate = new.terrains.rate(family);
                }
            }
            let trees = &mut self.profile.trees;
            if trees.base_quota_percent == old.trees.base_quota_percent {
                trees.base_quota_percent = new.trees.base_quota_percent;
            }
            if trees.palm_quota_percent == old.trees.palm_quota_percent {
                trees.palm_quota_percent = new.trees.palm_quota_percent;
            }
            if trees.saplings == old.trees.saplings {
                trees.saplings = new.trees.saplings;
            }
            if trees.forests == old.trees.forests {
                trees.forests = new.trees.forests;
            }
            if self.profile.stones == old.stones {
                self.profile.stones = new.stones;
            }
            for family in DecorationFamily::ALL {
                let rate = self.profile.decorations.rate_mut(family);
                if *rate == old.decorations.rate(family) {
                    *rate = new.decorations.rate(family);
                }
            }
            for i in 0..5 {
                if self.profile.start_minerals.mean[i] == old.start_minerals.mean[i] {
                    self.profile.start_minerals.mean[i] = new.start_minerals.mean[i];
                }
            }
            self.base = selected;
        }
    }
}

pub(crate) struct CustomPanel {
    sidebar: bool,
    open: [bool; SECTIONS.len()],
    selected: usize,
    jump_to: Option<usize>,
}

impl CustomPanel {
    pub fn load() -> Self {
        Self {
            sidebar: read_ui_flag(LAYOUT_KEY, false),
            open: [true, true, false, false, false, false, false, false],
            selected: 0,
            jump_to: None,
        }
    }

    fn go_to(&mut self, index: usize) {
        self.open[index] = true;
        self.selected = index;
        self.jump_to = Some(index);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        sprites: &Sprites,
        custom: &mut Custom,
        is_custom: bool,
        geography: Geography,
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.add(icon(&sprites.generator));
            ui.heading(tr(
                ui,
                if is_custom {
                    "Profil personnalisé"
                } else {
                    "Générateur"
                },
            ));
            let old = self.sidebar;
            ui.selectable_value(&mut self.sidebar, false, tr(ui, "Grille"));
            ui.selectable_value(&mut self.sidebar, true, tr(ui, "Liste latérale"));
            if old != self.sidebar {
                self.jump_to = Some(self.selected);
                write_ui_flag(LAYOUT_KEY, self.sidebar);
            }
        });
        let default_rivers = RiverProfile::preset(geography);
        custom.profile.rivers.get_or_insert(default_rivers);
        let default_swamp = matches!(geography, Geography::Islands(_))
            .then(|| StartSwampProfile::preset(geography));
        if let Some(swamp) = default_swamp {
            custom.profile.start_swamp.get_or_insert(swamp);
        }
        let mut preset = CustomResources::preset(custom.base);
        ui.horizontal_wrapped(|ui| {
            custom.show_base(ui, is_custom);
            preset = CustomResources::preset(custom.base);
            preset.rivers = Some(default_rivers);
            preset.start_swamp = default_swamp;
            if custom.profile != preset
                && ui
                    .add(Button::image_and_text(
                        icon(&sprites.reset),
                        tr(ui, "Tout réinitialiser"),
                    ))
                    .clicked()
            {
                custom.profile = preset.clone();
            }
        });
        ui.weak(tr(
            ui,
            "Les réglages s’appliquent à la prochaine génération.",
        ));
        let modified = [
            custom.profile.minerals != preset.minerals,
            custom.profile.fish != preset.fish,
            custom.profile.rivers != preset.rivers,
            custom.profile.terrains != preset.terrains,
            custom.profile.trees != preset.trees,
            custom.profile.stones != preset.stones,
            custom.profile.decorations != preset.decorations,
            default_swamp.is_some()
                && (custom.profile.start_swamp != default_swamp
                    || custom.profile.start_objects != preset.start_objects
                    || custom.profile.start_minerals != preset.start_minerals),
        ];
        ui.separator();
        let sidebar_visible =
            self.sidebar && ui.available_width() >= MIN_SIDEBAR && ui.available_height() >= 350.0;
        if sidebar_visible {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(178.0);
                    self.sidebar(ui, sprites, &modified);
                });
                ui.separator();
                ui.vertical(|ui| self.sections(ui, sprites, custom, &preset, &modified));
            });
        } else {
            if self.sidebar || ui.available_height() < 280.0 || ui.available_width() < 325.0 {
                self.compact_nav(ui, sprites, &modified);
            } else {
                self.tiles(ui, sprites, &custom.profile, &modified);
            }
            ui.add_space(5.0);
            self.sections(ui, sprites, custom, &preset, &modified);
        }
        if custom.profile.rivers == Some(default_rivers) {
            custom.profile.rivers = None;
        }
        if custom.profile.start_swamp == default_swamp {
            custom.profile.start_swamp = None;
        }
    }

    fn sidebar(&mut self, ui: &mut Ui, sprites: &Sprites, modified: &[bool; 8]) {
        for (index, label) in SECTIONS.iter().enumerate() {
            if let Some(group) = match index {
                0 => Some("Ressources"),
                2 => Some("Milieux"),
                4 => Some("Contenu"),
                7 => Some("Départs"),
                _ => None,
            } {
                ui.add_space(4.0);
                ui.weak(tr(ui, group));
            }
            let name = nav_name(ui, label, modified[index]);
            let button = Button::image_and_text(icon(&sprites.generator_sections[index]), name)
                .selected(index == self.selected)
                .wrap();
            if ui.add_sized([ui.available_width(), 26.0], button).clicked() {
                self.go_to(index);
            }
        }
    }

    fn compact_nav(&mut self, ui: &mut Ui, sprites: &Sprites, modified: &[bool; 8]) {
        ui.horizontal_wrapped(|ui| {
            ui.add(icon(&sprites.generator_sections[self.selected]));
            ui.menu_button(tr(ui, SECTIONS[self.selected]), |ui| {
                for (index, label) in SECTIONS.iter().enumerate() {
                    let name = nav_name(ui, label, modified[index]);
                    if ui
                        .add(Button::image_and_text(
                            icon(&sprites.generator_sections[index]),
                            name,
                        ))
                        .clicked()
                    {
                        self.go_to(index);
                        ui.close_menu();
                    }
                }
            });
        });
    }

    fn tiles(
        &mut self,
        ui: &mut Ui,
        sprites: &Sprites,
        profile: &CustomResources,
        modified: &[bool; 8],
    ) {
        let count = if ui.available_width() >= 670.0 { 4 } else { 2 };
        let width = (ui.available_width() - ui.spacing().item_spacing.x * (count - 1) as f32)
            / count as f32;
        for start in (0..SECTIONS.len()).step_by(count) {
            ui.horizontal(|ui| {
                for index in start..start + count {
                    let name = nav_name(ui, SECTIONS[index], modified[index]);
                    let summary = match index {
                        0 => format!("{:.1} %", profile.minerals.occupancy_percent),
                        1 => format!("{:.1} %", profile.fish.fill_percent),
                        2 => format!("{:.1} %", profile.rivers.unwrap().rate_percent),
                        _ => String::new(),
                    };
                    let title = if summary.is_empty() {
                        name
                    } else {
                        format!("{name}\n{summary}")
                    };
                    let button =
                        Button::image_and_text(icon(&sprites.generator_sections[index]), title)
                            .selected(self.open[index])
                            .wrap();
                    if ui.add_sized([width, 42.0], button).clicked() {
                        self.go_to(index);
                    }
                }
            });
        }
    }

    fn sections(
        &mut self,
        ui: &mut Ui,
        sprites: &Sprites,
        custom: &mut Custom,
        preset: &CustomResources,
        modified: &[bool; 8],
    ) {
        egui::ScrollArea::vertical()
            .id_salt("generator settings")
            .animated(false)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let two_columns = !self.sidebar && ui.available_width() >= MIN_TWO_COLUMNS;
                let mut index = 0;
                while index < SECTIONS.len() {
                    let pair =
                        two_columns && self.open[index] && self.open.get(index + 1) == Some(&true);
                    if pair {
                        ui.columns(2, |cols| {
                            for (column, subsection) in cols.iter_mut().zip(index..index + 2) {
                                self.section(
                                    column,
                                    sprites,
                                    custom,
                                    preset,
                                    modified[subsection],
                                    subsection,
                                );
                            }
                        });
                        index += 2;
                    } else {
                        self.section(ui, sprites, custom, preset, modified[index], index);
                        index += 1;
                    }
                }
            });
        self.jump_to = None;
    }

    fn section(
        &mut self,
        ui: &mut Ui,
        sprites: &Sprites,
        custom: &mut Custom,
        preset: &CustomResources,
        modified: bool,
        index: usize,
    ) {
        ui.push_id(index, |ui| {
            Frame::group(ui.style()).show(ui, |ui| {
                // Stretch the card to its column without hard-coding theme dimensions.
                ui.set_min_width(ui.available_width());
                let header = ui.horizontal_wrapped(|ui| {
                    let name = format!(
                        "{} {}",
                        if self.open[index] { "▾" } else { "▸" },
                        tr(ui, SECTIONS[index])
                    );
                    if ui
                        .add(
                            Button::image_and_text(
                                icon(&sprites.generator_sections[index]),
                                RichText::new(name).strong(),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        self.open[index] = !self.open[index];
                        self.selected = index;
                    }
                    if modified {
                        ui.weak(tr(ui, "Modifié"));
                        if ui
                            .add(Button::image_and_text(
                                icon(&sprites.reset),
                                tr(ui, "Réinitialiser"),
                            ))
                            .clicked()
                        {
                            match index {
                                0 => custom.profile.minerals.clone_from(&preset.minerals),
                                1 => custom.profile.fish.clone_from(&preset.fish),
                                2 => custom.profile.rivers = preset.rivers,
                                3 => custom.profile.terrains = preset.terrains,
                                4 => custom.profile.trees = preset.trees,
                                5 => custom.profile.stones = preset.stones,
                                6 => custom.profile.decorations = preset.decorations,
                                7 => {
                                    custom.profile.start_swamp = preset.start_swamp;
                                    custom.profile.start_objects = preset.start_objects;
                                    custom.profile.start_minerals = preset.start_minerals;
                                }
                                _ => {}
                            }
                        }
                    }
                });
                if self.jump_to == Some(index) {
                    ui.scroll_to_rect(header.response.rect, Some(Align::Min));
                }
                if self.open[index] {
                    ui.separator();
                    match index {
                        0 => minerals(ui, sprites, &mut custom.profile.minerals),
                        1 => fish(ui, &mut custom.profile.fish),
                        2 => rivers(ui, custom.profile.rivers.as_mut().unwrap()),
                        3 => terrains(ui, &mut custom.profile.terrains),
                        4 => trees(ui, &mut custom.profile.trees),
                        5 => stones(ui, &mut custom.profile.stones),
                        6 => decorations(
                            ui,
                            &mut custom.profile.decorations,
                            custom.profile.terrains,
                        ),
                        7 => {
                            if let Some(swamp) = custom
                                .profile
                                .start_swamp
                                .as_mut()
                                .filter(|_| preset.start_swamp.is_some())
                            {
                                start_bonuses(ui, swamp, &mut custom.profile.start_objects);
                                ui.separator();
                                start_minerals(
                                    ui,
                                    &mut custom.profile.start_minerals,
                                    custom.profile.minerals.shares,
                                );
                            } else {
                                ui.weak(tr(
                                    ui,
                                    "Les bonus de départ se règlent sur les archétypes d’îles.",
                                ));
                            }
                        }
                        _ => {
                            ui.weak(tr(
                                ui,
                                "Réglages du profil standard. Section personnalisable à venir.",
                            ));
                            return;
                        }
                    };
                }
            });
        });
    }
}

fn nav_name(ui: &Ui, key: &str, modified: bool) -> String {
    if modified {
        format!("{}  •", tr(ui, key))
    } else {
        tr(ui, key).to_owned()
    }
}

fn minerals(ui: &mut Ui, sprites: &Sprites, minerals: &mut MineralProfile) {
    let lang = Language::current(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Algorithme"));
        choice(
            ui,
            "mineral_algorithm",
            132.,
            &mut minerals.algorithm,
            &[
                (MineralAlgorithm::Classic, "Classique"),
                (MineralAlgorithm::Upgraded, "Amélioré"),
                (MineralAlgorithm::Random, "Pixels aléatoires"),
            ],
            lang,
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Occupation"));
        ui.add(percent(&mut minerals.occupancy_percent).fixed_decimals(1))
            .on_hover_text(tr(
                ui,
                "Part des cases de montagne compatibles, hors réservations.",
            ));
    });
    if minerals.algorithm != MineralAlgorithm::Random {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Variation des tailles"));
            choice(
                ui,
                "deposit_variation",
                106.,
                &mut minerals.variation,
                &[
                    (DepositVariation::Low, "Faible"),
                    (DepositVariation::Normal, "Normale"),
                    (DepositVariation::High, "Forte"),
                ],
                lang,
            );
        });
    }
    let classic_shares = CustomResources::preset(EngineMode::Classic).minerals.shares;
    egui::Grid::new("five mineral families")
        .striped(true)
        .show(ui, |ui| {
            ui.strong(tr(ui, "Minerai"));
            ui.strong(tr(ui, "Répartition"));
            ui.strong(tr(ui, "Quantité moy."));
            ui.end_row();
            for (i, (label, classic_share)) in MINERALS.iter().zip(classic_shares).enumerate() {
                ui.horizontal(|ui| {
                    ui.add(icon(&sprites.generator_minerals[i]));
                    ui.label(tr(ui, label));
                });
                let share = &mut minerals.shares[i];
                let edited = ui.add(percent(share).fixed_decimals(3)).changed();
                // The exact Classic proportions have more digits than the editor shows.
                if edited && *share == egui::emath::round_to_decimals(classic_share, 3) {
                    *share = classic_share;
                }
                qty(ui, &mut minerals.mean[i]);
                ui.end_row();
            }
        });
    let sum = minerals.shares.iter().sum::<f64>();
    ui.weak(format!("{} : {sum:.1} %", tr(ui, "Total")));
    if sum == 0. && minerals.occupancy_percent > 0. {
        ui.colored_label(
            ui.visuals().error_fg_color,
            tr(
                ui,
                "Indiquez au moins une part de minerai ou mettez l’occupation à zéro.",
            ),
        );
    }
}

fn fish(ui: &mut Ui, fish: &mut FishProfile) {
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Remplissage"));
        ui.add(percent(&mut fish.fill_percent).fixed_decimals(1));
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Quantité moy."));
        qty(ui, &mut fish.mean);
    });
    ui.checkbox(&mut fish.near_shore, tr(ui, "Bande côtière"));
    if fish.near_shore {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Épaisseur"));
            ui.add(
                egui::DragValue::new(&mut fish.band)
                    .range(1..=4096)
                    .suffix(" HEX"),
            )
            .on_hover_text(tr(
                ui,
                "Si la bande ne tient pas, le remplissage redevient global.",
            ));
        });
    }
}

fn rivers(ui: &mut Ui, profile: &mut RiverProfile) {
    let lang = Language::current(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Algorithme"));
        choice(
            ui,
            "river_algorithm",
            132.0,
            &mut profile.algorithm,
            &[
                (RiverAlgorithm::Classic, "Classique"),
                (RiverAlgorithm::Improved, "Amélioré"),
            ],
            lang,
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Taux global de rivières"));
        ui.add(
            egui::DragValue::new(&mut profile.rate_percent)
                .range(0.0..=500.0)
                .fixed_decimals(1)
                .speed(1.0)
                .suffix(" %"),
        )
        .on_hover_text(tr(
            ui,
            "0 % désactive les rivières. 100 % applique le taux standard.",
        ));
    });
}

pub(crate) fn terrain_label(family: TerrainFamily) -> &'static str {
    match family {
        TerrainFamily::Mud => "Boue",
        TerrainFamily::Desert => "Désert",
        TerrainFamily::DryGrass => "Herbe sèche",
        TerrainFamily::Details => "Détails décoratifs",
        TerrainFamily::Swamp => "Marais",
    }
}

fn terrains(ui: &mut Ui, profile: &mut TerrainProfile) {
    egui::Grid::new("secondary terrain families").show(ui, |ui| {
        for family in TerrainFamily::ALL {
            let rate = profile.rate_mut(family);
            ui.checkbox(&mut rate.enabled, tr(ui, terrain_label(family)));
            if rate.enabled {
                rate.rate_percent = rate.rate_percent.max(1.0);
                ui.add(
                    egui::DragValue::new(&mut rate.rate_percent)
                        .range(1.0..=500.0)
                        .fixed_decimals(1)
                        .speed(1.0)
                        .suffix(" %"),
                );
            } else {
                ui.add_enabled(false, egui::Button::new("0.0 %"));
            }
            ui.end_row();
        }
    });
}

const SAPLING_PLACEMENTS: [(SaplingPlacement, &str); 3] = [
    (SaplingPlacement::Everywhere, "Partout"),
    (SaplingPlacement::ForestsOnly, "Forêts seulement"),
    (SaplingPlacement::OutsideForests, "Hors des forêts"),
];

pub(crate) fn sapling_placement_label(placement: SaplingPlacement) -> &'static str {
    match placement {
        SaplingPlacement::Everywhere => SAPLING_PLACEMENTS[0].1,
        SaplingPlacement::ForestsOnly => SAPLING_PLACEMENTS[1].1,
        SaplingPlacement::OutsideForests => SAPLING_PLACEMENTS[2].1,
    }
}

fn trees(ui: &mut Ui, profile: &mut TreeProfile) {
    object_value(
        ui,
        "Quota global d’arbres de base",
        &mut profile.base_quota_percent,
        0.0..=500.0,
        " %",
    );
    object_value(
        ui,
        "Quota de palmiers",
        &mut profile.palm_quota_percent,
        0.0..=500.0,
        " %",
    );
    let saplings = &mut profile.saplings;
    ui.separator();
    ui.checkbox(&mut saplings.enabled, tr(ui, "Pousses acceptées"));
    ui.add_enabled_ui(saplings.enabled, |ui| {
        ui.checkbox(
            &mut saplings.in_global_pool,
            tr(ui, "Font partie du quota global"),
        );
        if saplings.in_global_pool {
            object_value(
                ui,
                "Part du quota global réservée aux pousses",
                &mut saplings.global_share_percent,
                0.0..=100.0,
                " %",
            );
        } else {
            object_value(
                ui,
                "Quota séparé des pousses",
                &mut saplings.quota_percent,
                0.0..=200.0,
                " %",
            );
        }
        ui.horizontal_wrapped(|ui| {
            let lang = Language::current(ui.ctx());
            ui.label(lang.text("Répartition des pousses"));
            choice(
                ui,
                "sapling_placement",
                145.0,
                &mut saplings.placement,
                &SAPLING_PLACEMENTS,
                lang,
            );
        });
    });
    let forests = &mut profile.forests;
    ui.separator();
    ui.checkbox(&mut forests.enabled, tr(ui, "Forêts activées"));
    ui.add_enabled_ui(forests.enabled, |ui| {
        object_value(
            ui,
            "Part en forêts",
            &mut forests.share_percent,
            0.0..=100.0,
            " %",
        );
        object_value(
            ui,
            "Nombre moyen d’arbres par forêt",
            &mut forests.trees_per_forest,
            1.0..=100.0,
            "",
        );
        object_value(
            ui,
            "Variation du nombre d’arbres",
            &mut forests.variation_percent,
            0.0..=100.0,
            " %",
        );
    });
}

fn stones(ui: &mut Ui, profile: &mut StoneProfile) {
    object_value(
        ui,
        "Quota global de pierres",
        &mut profile.anchor_density_percent,
        0.0..=200.0,
        " %",
    );
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Stock moyen par pierre"));
        let response = ui.add(
            egui::DragValue::new(&mut profile.average_quantity)
                .range(1.0..=12.0)
                .fixed_decimals(1)
                .speed(0.5),
        );
        if response.changed() {
            profile.average_quantity = (profile.average_quantity * 2.0).round() / 2.0;
        }
    });
    ui.separator();
    ui.checkbox(&mut profile.groups_enabled, tr(ui, "Groupes activés"));
    ui.add_enabled_ui(profile.groups_enabled, |ui| {
        object_value(
            ui,
            "Part du quota en groupes",
            &mut profile.group_share_percent,
            0.0..=100.0,
            " %",
        );
        object_value(
            ui,
            "Nombre moyen de pierres par groupe",
            &mut profile.stones_per_group,
            1.0..=1000.0,
            "",
        );
        object_value(
            ui,
            "Variation du nombre de pierres",
            &mut profile.variation_percent,
            0.0..=100.0,
            " %",
        );
    });
}

pub(crate) fn decoration_label(family: DecorationFamily) -> &'static str {
    match family {
        DecorationFamily::BigStones => "Gros rochers",
        DecorationFamily::DecorativeStones => "Pierres décoratives",
        DecorationFamily::BorderStones => "Pierres de bordure",
        DecorationFamily::SmallStones => "Petites pierres",
        DecorationFamily::Bushes => "Buissons",
        DecorationFamily::Cacti => "Cactus",
        DecorationFamily::DeadTrees => "Arbres morts",
        DecorationFamily::Graves => "Tombes",
        DecorationFamily::Skeletons => "Squelettes",
        DecorationFamily::SmallBushes => "Petits buissons",
        DecorationFamily::SmallFlowers => "Petites fleurs",
        DecorationFamily::SmallPlants => "Petites plantes",
        DecorationFamily::Stumps => "Souches",
        DecorationFamily::Toadstools => "Champignons",
        DecorationFamily::Wrecks => "Épaves",
        DecorationFamily::Reeds => "Roseaux",
        DecorationFamily::Reefs => "Récifs",
    }
}

fn decorations(ui: &mut Ui, profile: &mut DecorationProfile, terrains: TerrainProfile) {
    ui.checkbox(&mut profile.grass_variants, tr(ui, "Placement sur variantes d’herbe"))
        .on_hover_text(tr(ui, "Étend le placement des arbres, pierres et décorations aux herbes sèches et aux détails d’herbe."));
    ui.weak(tr(
        ui,
        "Les taux vont de 0 à 500 %. À 0 %, la famille est absente.",
    ));
    egui::Grid::new("decoration rates").show(ui, |ui| {
        for family in DecorationFamily::ALL {
            ui.label(tr(ui, decoration_label(family)));
            if family
                .required_terrain()
                .is_some_and(|required| terrains.rate(required).effective() == 0.0)
            {
                ui.add_enabled(false, egui::Button::new("0.0 %"))
                    .on_disabled_hover_text(tr(ui, "Le terrain requis est désactivé."));
            } else {
                ui.add(
                    egui::DragValue::new(profile.rate_mut(family))
                        .range(0.0..=500.0)
                        .fixed_decimals(1)
                        .speed(1.0)
                        .suffix(" %"),
                );
            }
            ui.end_row();
        }
    });
}

fn start_bonuses(ui: &mut Ui, swamp: &mut StartSwampProfile, objects: &mut StartObjectsProfile) {
    // These controls configure the centre search for all currently supported bonuses.
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, "Distance depuis la bordure du territoire"));
        ui.add(
            egui::DragValue::new(&mut swamp.distance_from_border)
                .range(0..=512)
                .suffix(" HEX"),
        );
    });
    ui.checkbox(
        &mut swamp.force_extended,
        tr(ui, "Autoriser une recherche plus éloignée"),
    );
    if swamp.force_extended {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Extension maximale de la recherche"));
            ui.add(
                egui::DragValue::new(&mut swamp.center_extension_limit)
                    .range(2..=512)
                    .suffix(" HEX"),
            );
        });
    }

    ui.separator();
    ui.checkbox(&mut objects.forest_enabled, tr(ui, "Forêt de départ"));
    ui.add_enabled_ui(objects.forest_enabled, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Arbres adultes par joueur"));
            ui.add(egui::DragValue::new(&mut objects.adults).range(1..=100));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Pousses par joueur"));
            ui.add(egui::DragValue::new(&mut objects.saplings).range(1..=100));
        });
    });
    ui.separator();
    ui.checkbox(&mut objects.stones_enabled, tr(ui, "Pierres de départ"));
    ui.add_enabled_ui(objects.stones_enabled, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Pierres par joueur"));
            ui.add(egui::DragValue::new(&mut objects.anchors).range(1..=50));
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Stock moyen par pierre"));
            if ui
                .add(
                    egui::DragValue::new(&mut objects.average_quantity)
                        .range(1.0..=12.0)
                        .fixed_decimals(1)
                        .speed(0.5),
                )
                .changed()
            {
                objects.average_quantity = (objects.average_quantity * 2.0).round() / 2.0;
            }
        });
    });
    ui.separator();
    ui.checkbox(&mut swamp.enabled, tr(ui, "Mini-marais de départ"))
        .on_hover_text(tr(
            ui,
            "Le mini-marais est réservé aux départs Chinois ou Choisir.",
        ));
    ui.add_enabled_ui(swamp.enabled, |ui| {
        ui.horizontal_wrapped(|ui| {
            let lang = Language::current(ui.ctx());
            ui.label(lang.text("Forme du mini-marais"));
            choice(
                ui,
                "start_swamp_shape",
                110.0,
                &mut swamp.shape,
                &[
                    (SwampShape::Native, "Native"),
                    (SwampShape::Hexagon, "Hexagone"),
                ],
                lang,
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(tr(ui, "Rayon"));
            ui.add(
                egui::DragValue::new(&mut swamp.radius)
                    .range(1..=16)
                    .suffix(" HEX"),
            );
        });
    });
}

const MINERAL_ZONE_SHAPES: [(MineralZoneShape, &str); 2] = [
    (MineralZoneShape::Hexagon, "Hexagone"),
    (MineralZoneShape::Organic, "Organique"),
];
const MINERAL_ZONE_ALLOCATIONS: [(MineralZoneAllocation, &str); 3] = [
    (MineralZoneAllocation::Equal, "Égale"),
    (MineralZoneAllocation::Proportional, "Prorata"),
    (MineralZoneAllocation::Custom, "Personnalisée"),
];

fn start_minerals(ui: &mut Ui, profile: &mut StartMineralsProfile, shares: [f64; 5]) {
    ui.checkbox(&mut profile.enabled, tr(ui, "Zones minérales de départ"));
    ui.add_enabled_ui(profile.enabled, |ui| {
        ui.horizontal_wrapped(|ui| {
            let lang = Language::current(ui.ctx());
            ui.label(lang.text("Forme"));
            choice(
                ui,
                "start_mineral_shape",
                110.0,
                &mut profile.shape,
                &MINERAL_ZONE_SHAPES,
                lang,
            );
        });
        ui.horizontal_wrapped(|ui| {
            let lang = Language::current(ui.ctx());
            ui.label(lang.text("Répartition"));
            choice(
                ui,
                "start_mineral_distribution",
                125.0,
                &mut profile.allocation,
                &MINERAL_ZONE_ALLOCATIONS,
                lang,
            );
        });
        match profile.allocation {
            MineralZoneAllocation::Equal => ui.horizontal_wrapped(|ui| {
                ui.label(tr(ui, "Rayon commun"));
                ui.add(
                    egui::DragValue::new(&mut profile.radius)
                        .range(1..=16)
                        .suffix(" HEX"),
                );
            }),
            MineralZoneAllocation::Proportional => ui.horizontal_wrapped(|ui| {
                let active = profile.active.iter().filter(|&&enabled| enabled).count() as u16;
                ui.label(tr(ui, "Surface totale des cœurs"));
                ui.add_enabled(
                    active > 0,
                    egui::DragValue::new(&mut profile.total_core_cells)
                        .range(active.max(1)..=active.max(1) * MAX_CORE_CELLS as u16)
                        .clamp_existing_to_range(false),
                );
            }),
            MineralZoneAllocation::Custom => ui.horizontal_wrapped(|_| {}),
        };
        let targets = profile.targets(shares);
        egui::Grid::new("start_mineral_families").show(ui, |ui| {
            ui.label(tr(ui, "Minerai"));
            ui.label(tr(ui, "Cases du cœur"));
            ui.label(tr(ui, "Quantité moy."));
            ui.end_row();
            for (i, label) in MINERALS.into_iter().enumerate() {
                ui.checkbox(&mut profile.active[i], tr(ui, label));
                if profile.allocation == MineralZoneAllocation::Custom {
                    ui.add_enabled(
                        profile.active[i],
                        egui::DragValue::new(&mut profile.core_cells[i])
                            .range(1..=MAX_CORE_CELLS as u16),
                    );
                } else {
                    ui.label(targets[i].to_string());
                }
                ui.add_enabled(
                    profile.active[i],
                    egui::DragValue::new(&mut profile.mean[i]).range(1..=15),
                );
                ui.end_row();
            }
        });
    });
}

fn object_value(
    ui: &mut Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    suffix: &str,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(tr(ui, label));
        ui.add(
            egui::DragValue::new(value)
                .range(range)
                .fixed_decimals(1)
                .speed(1.0)
                .suffix(suffix),
        );
    });
}

fn percent(value: &mut f64) -> egui::DragValue<'_> {
    egui::DragValue::new(value)
        .range(0.0..=100.0)
        .speed(0.1)
        .suffix(" %")
}

fn qty(ui: &mut Ui, value: &mut u8) {
    ui.add(egui::DragValue::new(value).range(1..=15));
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{epaint::Shape, pos2, vec2, Context, FullOutput, RawInput, Rect};

    fn labels(output: &FullOutput, label: &str) -> Vec<Rect> {
        fn find(shape: &Shape, clip: Rect, label: &str, result: &mut Vec<Rect>) {
            match shape {
                Shape::Text(text) if text.galley.job.text == label => {
                    let rect = text.visual_bounding_rect();
                    if clip.contains_rect(rect) {
                        result.push(rect);
                    }
                }
                Shape::Vec(shapes) => {
                    for shape in shapes {
                        find(shape, clip, label, result);
                    }
                }
                _ => {}
            }
        }
        let mut result = Vec::new();
        for shape in &output.shapes {
            find(&shape.shape, shape.clip_rect, label, &mut result);
        }
        result
    }

    #[test]
    fn generator_views_keep_navigation_fixed_and_reach_the_last_section() {
        for (sidebar, width) in [(false, 760.), (true, 620.), (true, 325.)] {
            let ctx = Context::default();
            let sprites = Sprites::load(&ctx);
            let mut custom = Custom::default();
            custom.profile.fish.fill_percent = 40.;
            let mut panel = CustomPanel {
                sidebar,
                open: [true, true, false, false, false, false, false, false],
                selected: 0,
                jump_to: None,
            };
            let mut draw = |panel: &mut CustomPanel, events| {
                ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(width, 535.))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            panel.show(ui, &sprites, &mut custom, true, Geography::Classic);
                        });
                    },
                )
            };
            draw(&mut panel, vec![]);
            let before = draw(&mut panel, vec![]);
            let mineral_header = labels(&before, "▾ Minerais")[0];
            let fish_header = labels(&before, "▾ Poissons")[0];
            if sidebar {
                assert!(fish_header.top() > mineral_header.bottom());
            } else {
                assert!(fish_header.left() > mineral_header.right());
                assert!((fish_header.top() - mineral_header.top()).abs() < 3.0);
            }
            let fixed_label = if sidebar && width >= MIN_SIDEBAR {
                "Milieux"
            } else {
                "Grille"
            };
            let fixed_before = labels(&before, fixed_label);
            assert!(!fixed_before.is_empty());
            panel.go_to(7);
            draw(&mut panel, vec![]);
            let bottom = draw(&mut panel, vec![]);
            assert!(
                !labels(&bottom, "▾ Bonus de départ").is_empty(),
                "last section clipped in sidebar={sidebar}, width={width}"
            );
            assert_eq!(fixed_before, labels(&bottom, fixed_label));
            panel.go_to(0);
            draw(&mut panel, vec![]);
            for _ in 0..5 {
                draw(
                    &mut panel,
                    vec![
                        egui::Event::PointerMoved(pos2(width - 45., 390.)),
                        egui::Event::MouseWheel {
                            unit: egui::MouseWheelUnit::Point,
                            delta: vec2(0., -600.),
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            let wheel_bottom = draw(&mut panel, vec![]);
            assert!(!labels(&wheel_bottom, "▾ Bonus de départ").is_empty());
            assert_eq!(fixed_before, labels(&wheel_bottom, fixed_label));
            assert!(panel.open[0] && panel.open[1] && panel.open[7]);
            panel.sidebar = !panel.sidebar;
            panel.jump_to = Some(panel.selected);
            draw(&mut panel, vec![]);
            assert!(panel.open[0] && panel.open[1] && panel.open[7]);
            assert_eq!(custom.profile.fish.fill_percent, 40.);
        }
    }

    #[test]
    fn both_layouts_allow_editing_a_standard_profile() {
        for sidebar in [false, true] {
            let ctx = Context::default();
            let sprites = Sprites::load(&ctx);
            let mut custom = Custom::from_base(EngineMode::Classic);
            let mut panel = CustomPanel {
                sidebar,
                open: [false, true, false, false, false, false, false, false],
                selected: 1,
                jump_to: None,
            };
            let mut draw = |events| {
                ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(760., 535.))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        egui::CentralPanel::default().show(ctx, |ui| {
                            panel.show(ui, &sprites, &mut custom, false, Geography::Classic);
                        });
                    },
                )
            };
            draw(vec![]);
            let before = draw(vec![]);
            let pos = labels(&before, "Bande côtière")[0].center();
            let pointer = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            draw(vec![egui::Event::PointerMoved(pos), pointer(true)]);
            draw(vec![pointer(false)]);
            assert!(custom.profile.fish.near_shore, "sidebar={sidebar}");
        }
    }
}
