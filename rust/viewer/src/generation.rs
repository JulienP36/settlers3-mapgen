use std::{
    hash::BuildHasher,
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use eframe::egui::{self, Context};
use mapgen_edm::relief::{
    CustomResources, DecorationFamily, DecorationProfile, DepartureMode, EngineMode, Geography,
    IslandKind, MapRequest, MineralZoneShape, MirrorMode, PlayableMap, PlayerOptions,
    RiverAlgorithm, RiverProfile, StartSwampProfile, StoneProfile, SwampShape, TerrainFamily,
    TerrainProfile, TreeProfile, SIZES_AND_PLAYERS,
};

use crate::{
    appearance::{icon, tr, Language, Sprites},
    custom::{decoration_label, sapling_placement_label, terrain_label, Custom, CustomPanel},
    relief_view::NATIONS,
    MapImage,
};

pub(crate) const GEOGRAPHIES: [(Geography, &str); 5] = [
    (Geography::Classic, "Classique"),
    (Geography::Continental, "Continental"),
    (
        Geography::Islands(IslandKind::IndividualSimplex),
        "Îles individuelles",
    ),
    (Geography::Islands(IslandKind::Teams), "Îles par équipe"),
    (
        Geography::Islands(IslandKind::Individual),
        "Îles individuelles — relief ondulé",
    ),
];
const DEPARTURES: [(DepartureMode, &str); 6] = [
    (DepartureMode::Automatic, "Automatique"),
    (DepartureMode::Classic, "Classique"),
    (DepartureMode::Spacing, "Éloignement"),
    (DepartureMode::Fair, "Équilibré"),
    (DepartureMode::Teams, "Par équipes"),
    (DepartureMode::Islands, "Îles"),
];

pub struct Generation {
    engine: EngineMode,
    custom_enabled: bool,
    custom_initialized: bool,
    custom: Custom,
    custom_panel: CustomPanel,
    side: usize,
    seed: u32,
    geography: Geography,
    departure: DepartureMode,
    mirror: MirrorMode,
    count: usize,
    players: [PlayerOptions; 20],
    random_team_count: u8,
    players_open: bool,
    pending: Option<Receiver<Result<(String, String, PlayableMap), String>>>,
    generation_error: Option<String>,
}

impl Default for Generation {
    fn default() -> Self {
        Self {
            engine: EngineMode::Classic,
            custom_enabled: false,
            custom_initialized: false,
            custom: Custom::default(),
            custom_panel: CustomPanel::load(),
            side: 512,
            seed: 2026100817,
            geography: Geography::Classic,
            departure: DepartureMode::Automatic,
            mirror: MirrorMode::None,
            count: 4,
            players: [PlayerOptions::default(); 20],
            random_team_count: 2,
            players_open: false,
            pending: None,
            generation_error: None,
        }
    }
}

impl Generation {
    pub(crate) fn configuration(&self, include_seed: bool) -> crate::configurations::Settings {
        crate::configurations::Settings {
            engine: if self.custom_enabled {
                self.custom.base
            } else {
                self.engine
            },
            custom_resources: self
                .custom_enabled
                .then(|| self.custom.profile.normalized(self.custom.base)),
            geography: self.geography,
            side: self.side,
            count: self.count,
            seed: include_seed.then_some(self.seed),
            departure: self.departure,
            mirror: self.mirror,
            nations: self.players.map(|player| player.nation),
            teams: self.players.map(|player| player.team),
            random_team_count: self.random_team_count,
        }
    }

    pub(crate) fn busy(&self) -> bool {
        self.pending.is_some()
    }

    pub(crate) fn apply_configuration(&mut self, settings: &crate::configurations::Settings) {
        self.engine = settings.engine;
        self.custom_enabled = settings.custom_resources.is_some();
        if let Some(profile) = &settings.custom_resources {
            self.custom_initialized = true;
            self.custom = Custom {
                base: settings.engine,
                profile: profile.clone(),
            };
        }
        self.geography = settings.geography;
        self.side = settings.side;
        self.count = settings.count;
        if let Some(seed) = settings.seed {
            self.seed = seed;
        }
        self.departure = settings.departure;
        self.mirror = settings.mirror;
        self.players = std::array::from_fn(|i| PlayerOptions {
            nation: settings.nations[i],
            team: settings.teams[i],
        });
        self.random_team_count = settings.random_team_count;
        self.generation_error = None;
    }

    pub fn show_custom(&mut self, ui: &mut egui::Ui, sprites: &Sprites) {
        let mut edited = if self.custom_enabled {
            self.custom.clone()
        } else {
            Custom::from_base(self.engine)
        };
        let previous = edited.clone();
        self.custom_panel.show(
            ui,
            sprites,
            &mut edited,
            self.custom_enabled,
            self.geography,
        );
        if edited != previous {
            self.apply_generator_edit(edited);
            ui.ctx().request_repaint();
        }
    }

    fn apply_generator_edit(&mut self, mut edited: Custom) {
        let mut profile = edited.profile.normalized(edited.base);
        if profile.rivers == Some(RiverProfile::preset(self.geography)) {
            profile.rivers = None;
            edited.profile.rivers = None;
        }
        if profile.start_swamp == Some(StartSwampProfile::preset(self.geography)) {
            profile.start_swamp = None;
            edited.profile.start_swamp = None;
        }
        let matching_preset = [EngineMode::Classic, EngineMode::Upgraded]
            .into_iter()
            .find(|&engine| profile == CustomResources::preset(engine));
        self.custom_initialized = true;
        self.custom_enabled = matching_preset.is_none();
        if let Some(engine) = matching_preset {
            self.engine = engine;
            self.custom = Custom::from_base(engine);
        } else {
            self.custom = edited;
        }
    }

    pub fn controls(&mut self, ui: &mut egui::Ui, sprites: &Sprites) -> bool {
        let mut open_batch = false;
        let lang = Language::current(ui.ctx());
        ui.add_enabled_ui(self.pending.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                field(ui, lang.text("Mode"), |ui| {
                    let engines = [
                        (Some(EngineMode::Classic), "Classique"),
                        (Some(EngineMode::Upgraded), "Amélioré"),
                        (None, "Personnalisé"),
                    ];
                    let mut current = (!self.custom_enabled).then_some(self.engine);
                    if choice(ui, "engine", 112., &mut current, &engines, lang) {
                        self.custom_enabled = current.is_none();
                        if self.custom_enabled && !self.custom_initialized {
                            self.custom = Custom::from_base(self.engine);
                            self.custom_initialized = true;
                        }
                        if let Some(engine) = current {
                            self.engine = engine;
                        }
                    }
                });
                field(ui, lang.text("Archétype"), |ui| {
                    if choice(
                        ui,
                        "geography",
                        156.0,
                        &mut self.geography,
                        &GEOGRAPHIES,
                        lang,
                    ) {
                        if self.custom_enabled
                            && self.custom.profile.rivers
                                == Some(RiverProfile::preset(self.geography))
                        {
                            let edited = self.custom.clone();
                            self.apply_generator_edit(edited);
                        }
                        self.departure = DepartureMode::Automatic;
                        self.mirror = MirrorMode::None;
                    }
                });
                field(ui, lang.text("Départs"), |ui| {
                    let available = available_departures(self.geography);
                    choice(
                        ui,
                        "departure",
                        116.0,
                        &mut self.departure,
                        &available,
                        lang,
                    );
                });
                field(ui, lang.text("Miroir"), |ui| {
                    ui.add_enabled_ui(!matches!(self.geography, Geography::Islands(_)), |ui| {
                        let modes = [
                            (MirrorMode::None, "Aucun"),
                            (MirrorMode::Long, "Axe long"),
                            (MirrorMode::Short, "Axe court"),
                            (MirrorMode::Both, "Les deux"),
                        ];
                        choice(ui, "mirror", 101.0, &mut self.mirror, &modes, lang);
                    });
                });
                field(ui, "", |ui| {
                    if ui
                        .add_sized(
                            [100.0, 27.0],
                            egui::Button::new(lang.text("Générer"))
                                .fill(ui.visuals().selection.bg_fill),
                        )
                        .clicked()
                    {
                        self.start(ui.ctx());
                    }
                });
                field(ui, "", |ui| {
                    open_batch = ui.button(lang.text("Générer un lot…")).clicked();
                });
            });
            ui.horizontal_wrapped(|ui| {
                field(ui, lang.text("Taille"), |ui| {
                    egui::ComboBox::from_id_salt("size")
                        .width(66.0)
                        .selected_text(self.side.to_string())
                        .show_ui(ui, |ui| {
                            for (side, limit) in SIZES_AND_PLAYERS {
                                if ui
                                    .selectable_value(&mut self.side, side, side.to_string())
                                    .changed()
                                {
                                    self.count = self.count.min(limit);
                                }
                            }
                        });
                });
                field(ui, lang.text("Joueurs"), |ui| {
                    let limit = SIZES_AND_PLAYERS[(self.side - 256) / 64].1;
                    ui.add_sized(
                        [65.0, 27.0],
                        egui::DragValue::new(&mut self.count).range(2..=limit),
                    );
                });
                field(ui, lang.text("Seed"), |ui| {
                    ui.add_sized(
                        [121.0, 27.0],
                        egui::DragValue::new(&mut self.seed).range(0..=u32::MAX),
                    );
                });
                field(ui, "", |ui| {
                    if ui
                        .add_sized([36.0, 34.0], egui::Button::image(icon(&sprites.dice)))
                        .on_hover_text(lang.text("Nouveau seed"))
                        .clicked()
                    {
                        self.seed = std::collections::hash_map::RandomState::new()
                            .hash_one(self.seed) as u32;
                    }
                });
                field(ui, "", |ui| {
                    if ui
                        .button(lang.text("Copier"))
                        .on_hover_text(lang.text("Copier le seed"))
                        .clicked()
                    {
                        ui.ctx().copy_text(self.seed.to_string());
                    }
                });
                field(ui, "", |ui| {
                    if ui
                        .add(egui::Button::image_and_text(
                            icon(&sprites.starts),
                            lang.text("Civilisations et équipes…"),
                        ))
                        .clicked()
                    {
                        self.players_open = true;
                    }
                });
            });
        });
        open_batch
    }

    pub fn players_dialog(&mut self, ctx: &Context) {
        let lang = Language::current(ctx);
        let mut open = self.players_open;
        if open {
            egui::Window::new(lang.text("Civilisations et équipes"))
                .id(egui::Id::new("generation players"))
                .open(&mut open)
                .collapsible(false)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.add_enabled_ui(self.pending.is_none(), |ui| {
                        egui::Grid::new("generated players").show(ui, |ui| {
                            ui.label(lang.text("Joueur"));
                            ui.label(lang.text("Civilisation"));
                            ui.label(lang.text("Équipe"));
                            ui.end_row();
                            for (i, player) in self.players[..self.count].iter_mut().enumerate() {
                                ui.label(format!("J{}", i + 1));
                                let index = if player.nation == 255 {
                                    0
                                } else {
                                    usize::from(player.nation) + 1
                                };
                                egui::ComboBox::from_id_salt(("nation", i))
                                    .selected_text(lang.text(NATIONS[index].1))
                                    .show_ui(ui, |ui| {
                                        for (id, name) in NATIONS {
                                            ui.selectable_value(
                                                &mut player.nation,
                                                id,
                                                lang.text(name),
                                            );
                                        }
                                    });
                                let label = match player.team {
                                    -1 => "?".into(),
                                    0 => "—".into(),
                                    number => number.to_string(),
                                };
                                egui::ComboBox::from_id_salt(("team", i))
                                    .selected_text(label)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut player.team,
                                            -1,
                                            lang.text("? · Aléatoire"),
                                        );
                                        ui.selectable_value(
                                            &mut player.team,
                                            0,
                                            lang.text("— · Sans équipe"),
                                        );
                                        for team in 1..=20 {
                                            ui.selectable_value(
                                                &mut player.team,
                                                team,
                                                team.to_string(),
                                            );
                                        }
                                    });
                                ui.end_row();
                            }
                        });
                        if self.players[..self.count]
                            .iter()
                            .any(|player| player.team == -1)
                        {
                            ui.horizontal(|ui| {
                                ui.label(lang.text("Nombre d’équipes"));
                                ui.add(
                                    egui::DragValue::new(&mut self.random_team_count).range(2..=20),
                                );
                            });
                        }
                    });
                });
        }
        self.players_open = open;
    }

    pub fn result_summary(&self, ui: &mut egui::Ui, image: &MapImage) {
        ui.collapsing(tr(ui, "Carte affichée"), |ui| {
            if let Some(result) = &image.generated {
                let placed = result.slots.iter().filter(|s| s.position.is_some()).count();
                ui.label(format!("{placed}/{} départs", result.slots.len()));
                if placed < result.slots.len() {
                    let missing = result
                        .slots
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.position.is_none())
                        .map(|(i, _)| format!("J{}", i + 1))
                        .collect::<Vec<_>>()
                        .join(", ");
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        format!("Sans départ · {missing}"),
                    );
                }
                if result.slots.iter().any(|slot| slot.team > 0) {
                    ui.collapsing("Équipes de cette carte", |ui| {
                        for (i, slot) in result.slots.iter().enumerate() {
                            if slot.team == 0 {
                                ui.label(format!("J{} · Sans équipe", i + 1));
                            } else {
                                ui.label(format!("J{} · Équipe {}", i + 1, slot.team));
                            }
                        }
                    });
                }
                let passed = result.checks.iter().filter(|c| c.passed).count();
                ui.collapsing(
                    format!("{passed}/{} contrôles", result.checks.len()),
                    |ui| {
                        for check in &result.checks {
                            if check.passed {
                                ui.label(&check.label);
                            } else {
                                ui.colored_label(ui.visuals().warn_fg_color, &check.label);
                            }
                        }
                    },
                );
            }
        });
    }

    pub fn status(&mut self, ui: &mut egui::Ui) {
        if self.pending.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(tr(ui, "Génération en cours…"));
            });
        }
        if let Some(error) = &self.generation_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }

    fn start(&mut self, ctx: &Context) {
        let request = request_from_settings(&self.configuration(true));
        let (name, recipe) = describe(&request);
        let ctx = ctx.clone();
        let (sender, receiver) = mpsc::channel();
        self.generation_error = None;
        match thread::Builder::new()
            .name("generation".into())
            .spawn(move || {
                let _ = sender.send(request.generate().map(|map| (name, recipe, map)));
                ctx.request_repaint();
            }) {
            Ok(_) => self.pending = Some(receiver),
            Err(error) => self.generation_error = Some(error.to_string()),
        }
    }

    pub fn poll(&mut self) -> Option<Result<(String, String, PlayableMap), String>> {
        let result = match self.pending.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("La génération a été interrompue.".into()),
        };
        self.pending = None;
        Some(result)
    }
}

pub(crate) fn available_departures(geography: Geography) -> Vec<(DepartureMode, &'static str)> {
    DEPARTURES
        .iter()
        .copied()
        .filter(|(id, _)| {
            if !matches!(geography, Geography::Islands(_)) {
                *id != DepartureMode::Islands
            } else {
                matches!(
                    id,
                    DepartureMode::Automatic | DepartureMode::Islands | DepartureMode::Spacing
                ) || (geography == Geography::Islands(IslandKind::Teams)
                    && *id == DepartureMode::Teams)
            }
        })
        .collect()
}

pub(crate) fn request_from_settings(settings: &crate::configurations::Settings) -> MapRequest {
    MapRequest {
        engine: settings.engine,
        custom_resources: settings.custom_resources.clone(),
        side: settings.side,
        seed: settings.seed.expect("generation requires a seed"),
        geography: settings.geography,
        departure: settings.departure,
        mirror: settings.mirror,
        players: (0..settings.count)
            .map(|i| PlayerOptions {
                nation: settings.nations[i],
                team: settings.teams[i],
            })
            .collect(),
        random_team_count: settings.random_team_count,
    }
}

pub(crate) fn describe(request: &MapRequest) -> (String, String) {
    let geography = match request.geography {
        Geography::Classic => "Classique",
        Geography::Continental => "Continental",
        Geography::Islands(IslandKind::IndividualSimplex) => "Iles-individuelles",
        Geography::Islands(IslandKind::Teams) => "Iles-par-equipe",
        Geography::Islands(IslandKind::Individual) => "Iles-ondulées",
    };
    let prefix = if request.custom_resources.is_some() {
        "Custom-"
    } else if request.engine == EngineMode::Upgraded {
        "Amélioré-"
    } else {
        ""
    };
    let name = format!(
        "{prefix}{geography}-{}-{}-{}J",
        request.side,
        request.seed,
        request.players.len()
    );
    let engine = if request.engine == EngineMode::Classic {
        "Classique"
    } else {
        "Amélioré"
    };
    let departure = DEPARTURES
        .iter()
        .find(|(mode, _)| *mode == request.departure)
        .map(|(_, label)| *label)
        .unwrap_or("");
    let mirror = match request.mirror {
        MirrorMode::None => "Aucun",
        MirrorMode::Long => "Axe long",
        MirrorMode::Short => "Axe court",
        MirrorMode::Both => "Les deux",
    };
    let players = request
        .players
        .iter()
        .map(|p| format!("{}/{}", p.nation, p.team))
        .collect::<Vec<_>>()
        .join(", ");
    let mut recipe = format!("{engine} · {geography} · Seed {} · {} joueurs · {departure} · {mirror} · {} équipes aléatoires\nCivilisations/équipes demandées · {players}",
            request.seed, request.players.len(), request.random_team_count);
    if let Some(p) = &request.custom_resources {
        use mapgen_edm::relief::{DepositVariation, MineralAlgorithm};
        let method = match p.minerals.algorithm {
            MineralAlgorithm::Classic => "Classique",
            MineralAlgorithm::Upgraded => "Amélioré",
            MineralAlgorithm::Random => "Pixels aléatoires",
        };
        let size = match p.minerals.variation {
            DepositVariation::Low => "Faible",
            DepositVariation::Normal => "Normale",
            DepositVariation::High => "Forte",
        };
        let shares = p.minerals.shares.map(|v| v.to_string()).join("/");
        let means = p.minerals.mean.map(|v| v.to_string()).join("/");
        use std::fmt::Write;
        let _=write!(recipe,"\nPersonnalisé · Minerais : {method}, {} %, {size}, parts {shares}, quantités {means}\nPoissons : {} %, quantité {}, bande {} ({} HEX)",
            p.minerals.occupancy_percent,p.fish.fill_percent,p.fish.mean,if p.fish.near_shore{"oui"}else{"non"},p.fish.band);
        if let Some(rivers) = p.rivers {
            let algorithm = match rivers.algorithm {
                RiverAlgorithm::Classic => "Classique",
                RiverAlgorithm::Improved => "Amélioré",
            };
            let _ = write!(
                recipe,
                "\nRivières : {algorithm}, {} %",
                rivers.rate_percent
            );
        }
        if p.terrains != TerrainProfile::preset(request.engine) {
            let rates = TerrainFamily::ALL.map(|family| {
                format!(
                    "{} {} %",
                    terrain_label(family),
                    p.terrains.rate(family).effective()
                )
            });
            let _ = write!(recipe, "\nTerrains : {}", rates.join(" · "));
        }
        if p.trees != TreeProfile::preset(request.engine) {
            let trees = p.trees;
            let forest = trees.forests;
            let saplings = trees.saplings;
            let _ = write!(
                recipe,
                "\nArbres : quota {} % · palmiers {} %",
                trees.base_quota_percent, trees.palm_quota_percent
            );
            if saplings.enabled {
                let quota = if saplings.in_global_pool {
                    format!("{} % du quota global", saplings.global_share_percent)
                } else {
                    format!("{} % en quota séparé", saplings.quota_percent)
                };
                let _ = write!(
                    recipe,
                    " · pousses {quota} ({})",
                    sapling_placement_label(saplings.placement)
                );
            } else {
                recipe.push_str(" · pousses désactivées");
            }
            if forest.enabled {
                let _ = write!(
                    recipe,
                    " · forêts {} %, moyenne {}, variation {} %",
                    forest.share_percent, forest.trees_per_forest, forest.variation_percent
                );
            } else {
                recipe.push_str(" · forêts désactivées");
            }
        }
        if p.stones != StoneProfile::preset(request.engine) {
            let stones = p.stones;
            let _ = write!(
                recipe,
                "\nPierres de construction : quota {} % · stock moyen {}",
                stones.anchor_density_percent, stones.average_quantity
            );
            if stones.groups_enabled {
                let _ = write!(
                    recipe,
                    " · groupes {} %, moyenne {}, variation {} %",
                    stones.group_share_percent, stones.stones_per_group, stones.variation_percent
                );
            } else {
                recipe.push_str(" · groupes désactivés");
            }
        }
        let standard_decorations = DecorationProfile::preset(request.engine);
        if p.decorations != standard_decorations {
            let mut parts = Vec::new();
            if p.decorations.grass_variants {
                parts.push("placement sur variantes d’herbe".to_owned());
            }
            for family in DecorationFamily::ALL {
                let rate = p.decorations.rate(family);
                if rate != standard_decorations.rate(family) {
                    parts.push(format!("{} {} %", decoration_label(family), rate));
                }
            }
            let _ = write!(recipe, "\nDécorations : {}", parts.join(" · "));
        }
        if matches!(request.geography, Geography::Islands(_)) {
            let objects = p.start_objects;
            if objects.forest_enabled {
                let _ = write!(
                    recipe,
                    "\nForêt de départ · {} adultes et {} pousses par joueur",
                    objects.adults, objects.saplings
                );
            }
            if objects.stones_enabled {
                let _ = write!(
                    recipe,
                    "\nPierres de départ · {} par joueur, stock moyen {}",
                    objects.anchors, objects.average_quantity
                );
            }
            if p.start_minerals.enabled {
                let minerals = p.start_minerals;
                let shape = match minerals.shape {
                    MineralZoneShape::Hexagon => "Hexagone",
                    MineralZoneShape::Organic => "Organique",
                };
                let counts = minerals.targets(p.minerals.shares);
                let _ = write!(recipe, "\nZones minérales de départ · {shape}");
                for (i, label) in ["Charbon", "Fer", "Or", "Gemmes", "Soufre"]
                    .into_iter()
                    .enumerate()
                {
                    if counts[i] != 0 {
                        let _ = write!(
                            recipe,
                            " · {label} {} cases, moyenne {}",
                            counts[i], minerals.mean[i]
                        );
                    }
                }
            }
            if let Some(swamp) = p.start_swamp {
                if swamp.enabled {
                    let shape = match swamp.shape {
                        SwampShape::Native => "Native",
                        SwampShape::Hexagon => "Hexagone",
                    };
                    let _ = write!(
                        recipe,
                        "\nMini-marais de départ · {shape}, rayon {} HEX",
                        swamp.radius
                    );
                } else {
                    recipe.push_str("\nMini-marais de départ désactivé");
                }
                let _ = write!(
                    recipe,
                    "\nPlacement des bonus · distance {} HEX",
                    swamp.distance_from_border
                );
                if swamp.force_extended {
                    let _ = write!(
                        recipe,
                        " · recherche étendue de {} HEX",
                        swamp.center_extension_limit
                    );
                }
            }
        }
    }
    (name, recipe)
}

pub(crate) fn field(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.spacing_mut().interact_size.y = 27.0;
        ui.allocate_ui_with_layout(
            egui::vec2(0.0, 16.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.small(label);
            },
        );
        content(ui);
    });
}

pub(crate) fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: &str,
    width: f32,
    value: &mut T,
    options: &[(T, &str)],
    lang: Language,
) -> bool {
    let before = *value;
    let selected = options
        .iter()
        .find(|(option, _)| before == *option)
        .map_or("", |(_, label)| lang.text(label));
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(selected)
        .show_ui(ui, |ui| {
            for &(option, label) in options {
                ui.selectable_value(value, option, lang.text(label));
            }
        });
    before != *value
}

#[cfg(target_os = "windows")]
pub(crate) fn open(path: &Path) -> std::io::Result<()> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            window: *mut c_void,
            verb: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }

    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // The UTF-16 path stays alive for the call. A null verb selects the
    // registered default action, and no shell command line is assembled.
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            ptr::null(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            1,
        )
    };
    if result > 32 {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "Impossible d’ouvrir cette destination (Windows {result}). Ouvre l’éditeur ou le jeu séparément et sélectionne le fichier exporté."
        )))
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn open(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    let command = "open";
    #[cfg(not(target_os = "macos"))]
    let command = "xdg-open";
    let mut child = std::process::Command::new(command).arg(path).spawn()?;
    thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swamp_edits_restore_the_island_preset_when_reset() {
        let mut generation = Generation {
            geography: Geography::Islands(IslandKind::IndividualSimplex),
            ..Generation::default()
        };
        let mut edited = Custom::from_base(EngineMode::Classic);
        let preset = StartSwampProfile::preset(generation.geography);
        edited.profile.start_swamp = Some(StartSwampProfile {
            enabled: false,
            ..preset
        });
        generation.apply_generator_edit(edited.clone());
        assert!(
            !generation
                .configuration(false)
                .custom_resources
                .unwrap()
                .start_swamp
                .unwrap()
                .enabled
        );
        edited.profile.start_swamp = Some(preset);
        generation.apply_generator_edit(edited);
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn decoration_edits_switch_to_custom_and_reset_restores_the_standard_mode() {
        let mut generation = Generation::default();
        let mut edited = Custom::from_base(EngineMode::Classic);
        *edited.profile.decorations.rate_mut(DecorationFamily::Reefs) = 125.0;
        generation.apply_generator_edit(edited);
        assert_eq!(
            generation
                .configuration(false)
                .custom_resources
                .unwrap()
                .decorations
                .rate(DecorationFamily::Reefs),
            125.0
        );
        generation.apply_generator_edit(Custom::from_base(EngineMode::Classic));
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn stone_edits_switch_to_custom_and_reset_restores_the_standard_mode() {
        let mut generation = Generation::default();
        let mut edited = Custom::from_base(EngineMode::Classic);
        edited.profile.stones.average_quantity = 9.5;
        generation.apply_generator_edit(edited);
        assert_eq!(
            generation
                .configuration(false)
                .custom_resources
                .unwrap()
                .stones
                .average_quantity,
            9.5
        );
        generation.apply_generator_edit(Custom::from_base(EngineMode::Classic));
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn tree_edits_switch_to_custom_and_reset_restores_the_standard_mode() {
        let mut generation = Generation::default();
        let mut edited = Custom::from_base(EngineMode::Classic);
        edited.profile.trees.base_quota_percent = 50.0;
        generation.apply_generator_edit(edited);
        assert_eq!(
            generation
                .configuration(false)
                .custom_resources
                .unwrap()
                .trees
                .base_quota_percent,
            50.0,
        );
        generation.apply_generator_edit(Custom::from_base(EngineMode::Classic));
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn terrain_edits_switch_to_custom_and_reset_restores_the_standard_mode() {
        let mut generation = Generation {
            engine: EngineMode::Upgraded,
            ..Generation::default()
        };
        let mut edited = Custom::from_base(EngineMode::Upgraded);
        edited.profile.terrains.rate_mut(TerrainFamily::Mud).enabled = false;
        generation.apply_generator_edit(edited);

        let settings = generation.configuration(false);
        assert!(settings.engine == EngineMode::Upgraded);
        assert!(
            !settings
                .custom_resources
                .unwrap()
                .terrains
                .rate(TerrainFamily::Mud)
                .enabled
        );

        generation.apply_generator_edit(Custom::from_base(EngineMode::Upgraded));
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn editing_only_rivers_uses_custom_and_reset_restores_the_standard_mode() {
        let mut generation = Generation {
            geography: Geography::Continental,
            ..Generation::default()
        };
        let mut edited = Custom::from_base(EngineMode::Classic);
        let mut rivers = RiverProfile::preset(generation.geography);
        rivers.rate_percent = 0.0;
        edited.profile.rivers = Some(rivers);
        generation.apply_generator_edit(edited.clone());

        let settings = generation.configuration(false);
        assert!(settings.engine == EngineMode::Classic);
        assert_eq!(settings.custom_resources.unwrap().rivers, Some(rivers));

        edited.profile.rivers = Some(RiverProfile::preset(generation.geography));
        generation.apply_generator_edit(edited);
        assert!(generation.configuration(false).custom_resources.is_none());
    }

    #[test]
    fn generator_edits_select_custom_or_the_matching_standard_mode() {
        for (start, other) in [
            (EngineMode::Classic, EngineMode::Upgraded),
            (EngineMode::Upgraded, EngineMode::Classic),
        ] {
            let mut generation = Generation {
                engine: start,
                ..Generation::default()
            };
            let mut edited = Custom::from_base(start);
            edited.profile.fish.mean = 12;
            generation.apply_generator_edit(edited.clone());

            let settings = generation.configuration(false);
            assert!(settings.engine == start);
            assert_eq!(settings.custom_resources, Some(edited.profile.clone()));

            generation.apply_generator_edit(Custom::from_base(start));
            let settings = generation.configuration(false);
            assert!(settings.engine == start);
            assert!(settings.custom_resources.is_none());

            edited.profile = CustomResources::preset(other);
            generation.apply_generator_edit(edited);
            let settings = generation.configuration(false);
            assert!(settings.engine == other);
            assert!(settings.custom_resources.is_none());
        }
    }
}
