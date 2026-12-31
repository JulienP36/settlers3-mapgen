//! Collection persistence and the standard generation settings supported by Rust.
use mapgen_edm::relief::{
    CustomResources, DecorationFamily, DecorationProfile, DepartureMode, DepositVariation,
    EngineMode, FishProfile, ForestProfile, Geography, IslandKind, MineralAlgorithm,
    MineralProfile, MineralZoneAllocation, MineralZoneShape, MirrorMode, RiverAlgorithm,
    RiverProfile, SaplingPlacement, SaplingProfile, StartMineralsProfile, StartObjectsProfile,
    StartSwampProfile, StoneProfile, SwampShape, TerrainFamily, TerrainProfile, TerrainRate,
    TreeProfile, MAX_CORE_CELLS, SIZES_AND_PLAYERS,
};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        OnceLock,
    },
    time::{SystemTime, UNIX_EPOCH},
};

const FORMAT: &str = "settlers3-mapgen-rust-configurations";
const R4_FORMAT: &str = "settlers3-mapgen-configurations";
const MAX_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, PartialEq)]
pub(crate) struct Settings {
    pub engine: EngineMode,
    pub custom_resources: Option<CustomResources>,
    pub geography: Geography,
    pub side: usize,
    pub count: usize,
    pub seed: Option<u32>,
    pub departure: DepartureMode,
    pub mirror: MirrorMode,
    pub nations: [u8; 20],
    pub teams: [i8; 20],
    pub random_team_count: u8,
}
impl Settings {
    pub fn document(&self) -> Value {
        let mut value = json!({
            "mode": engine_key(self.engine), "archetype": geography_key(self.geography),
            "size": self.side, "players": self.count, "mirror": self.mirror as u8,
            "starts": departure_key(self.departure), "nations": self.nations,
            "teams": self.teams, "random_team_count": self.random_team_count
        });
        if let Some(p) = &self.custom_resources {
            value["mode"] = json!("custom");
            value["resource_profile"] = resource_document(self.engine, p);
        }
        if let Some(seed) = self.seed {
            value["seed"] = json!(seed);
        }
        value
    }
}
fn resource_document(engine: EngineMode, p: &CustomResources) -> Value {
    let algorithm = match p.minerals.algorithm {
        MineralAlgorithm::Classic => "legacy",
        MineralAlgorithm::Upgraded => "upgraded",
        MineralAlgorithm::Random => "random",
    };
    let variation = match p.minerals.variation {
        DepositVariation::Low => "low",
        DepositVariation::Normal => "normal",
        DepositVariation::High => "high",
    };
    let mut value = json!({"base":engine_key(engine),"minerals":{"algorithm":algorithm,"occupancy":p.minerals.occupancy_percent,"shares":p.minerals.shares,"variation":variation,"mean":p.minerals.mean},
        "fish":{"fill":p.fish.fill_percent,"mean":p.fish.mean,"near_shore":p.fish.near_shore,"band":p.fish.band}});
    if let Some(rivers) = p.rivers {
        let algorithm = match rivers.algorithm {
            RiverAlgorithm::Classic => "native",
            RiverAlgorithm::Improved => "improved",
        };
        value["rivers"] = json!({"algorithm": algorithm, "rate_percent": rivers.rate_percent});
    }
    if p.terrains != TerrainProfile::preset(engine) {
        let terrains: serde_json::Map<String, Value> = TerrainFamily::ALL
            .into_iter()
            .map(|family| {
                let rate = p.terrains.rate(family);
                (
                    family.key().into(),
                    json!({"enabled": rate.enabled, "rate_percent": rate.rate_percent}),
                )
            })
            .collect();
        value["terrains"] = Value::Object(terrains);
    }
    if p.trees != TreeProfile::preset(engine) {
        let TreeProfile {
            base_quota_percent,
            palm_quota_percent,
            saplings,
            forests,
        } = p.trees;
        value["trees"] = json!({
            "base_quota_percent": base_quota_percent, "palm_quota_percent": palm_quota_percent,
            "saplings": {
                "enabled": saplings.enabled, "in_global_pool": saplings.in_global_pool,
                "global_share_percent": saplings.global_share_percent, "quota_percent": saplings.quota_percent,
                "placement": saplings.placement.key()
            },
            "forests": {
                "enabled": forests.enabled, "share_percent": forests.share_percent,
                "trees_per_forest": forests.trees_per_forest,
                "tree_count_variation_percent": forests.variation_percent
            }
        });
    }
    if p.stones != StoneProfile::preset(engine) {
        let stones = p.stones;
        value["building_stones"] = json!({
            "anchor_density_percent": stones.anchor_density_percent, "average_quantity": stones.average_quantity,
            "groups": {
                "enabled": stones.groups_enabled, "share_percent": stones.group_share_percent,
                "stones_per_group": stones.stones_per_group,
                "stone_count_variation_percent": stones.variation_percent
            }
        });
    }
    if p.decorations != DecorationProfile::preset(engine) {
        let rates: serde_json::Map<String, Value> = DecorationFamily::ALL
            .into_iter()
            .map(|family| (family.key().into(), json!(p.decorations.rate(family))))
            .collect();
        value["decorations"] =
            json!({"rates": rates, "grass_variants": p.decorations.grass_variants});
    }
    if let Some(swamp) = p.start_swamp {
        value["start_swamp"] = json!({
            "enabled": swamp.enabled,
            "shape": match swamp.shape { SwampShape::Native => "native", SwampShape::Hexagon => "hex" },
            "radius": swamp.radius,
            "distance_from_border": swamp.distance_from_border,
            "force_extended": swamp.force_extended,
            "center_extension_limit": swamp.center_extension_limit,
        });
    }
    if p.start_objects != StartObjectsProfile::default() {
        let objects = p.start_objects;
        value["start_objects"] = json!({
            "forest_enabled": objects.forest_enabled, "adults": objects.adults,
            "saplings": objects.saplings, "stones_enabled": objects.stones_enabled,
            "anchors": objects.anchors, "average_quantity": objects.average_quantity,
        });
    }
    if p.start_minerals != StartMineralsProfile::preset(engine) {
        let mineral = p.start_minerals;
        value["start_minerals"] = json!({
            "enabled": mineral.enabled,
            "shape": match mineral.shape { MineralZoneShape::Hexagon => "hexagon", MineralZoneShape::Organic => "organic" },
            "allocation": match mineral.allocation {
                MineralZoneAllocation::Equal => "equal",
                MineralZoneAllocation::Proportional => "proportional",
                MineralZoneAllocation::Custom => "custom",
            },
            "radius": mineral.radius, "total_core_cells": mineral.total_core_cells,
            "active": mineral.active, "core_cells": mineral.core_cells, "mean": mineral.mean,
        });
    }
    value
}

fn inspect_resources(value: &Value) -> Result<(EngineMode, CustomResources), String> {
    let error = || "Profil de ressources Rust invalide.".to_owned();
    let engine = match string(value, "base")? {
        "legacy" => EngineMode::Classic,
        "upgraded" => EngineMode::Upgraded,
        _ => return Err(error()),
    };
    let m = &value["minerals"];
    let f = &value["fish"];
    let algorithm = match string(m, "algorithm")? {
        "legacy" => MineralAlgorithm::Classic,
        "upgraded" => MineralAlgorithm::Upgraded,
        "random" => MineralAlgorithm::Random,
        _ => return Err(error()),
    };
    let variation = match string(m, "variation")? {
        "low" => DepositVariation::Low,
        "normal" => DepositVariation::Normal,
        "high" => DepositVariation::High,
        _ => return Err(error()),
    };
    let pct = |v: &Value| {
        v.as_f64()
            .filter(|n| (0.0..=100.0).contains(n))
            .ok_or_else(error)
    };
    let s = m["shares"]
        .as_array()
        .filter(|a| a.len() == 5)
        .ok_or_else(error)?;
    let q = m["mean"]
        .as_array()
        .filter(|a| a.len() == 5)
        .ok_or_else(error)?;
    let mut shares = [0.; 5];
    let mut mean = [0; 5];
    for i in 0..5 {
        shares[i] = pct(&s[i])?;
        mean[i] = integer(&q[i], 1, 15)? as u8;
    }
    let rivers = value
        .get("rivers")
        .map(|v| {
            let algorithm = match string(v, "algorithm")? {
                "native" => RiverAlgorithm::Classic,
                "improved" => RiverAlgorithm::Improved,
                _ => return Err(error()),
            };
            let rate_percent = v["rate_percent"]
                .as_f64()
                .filter(|n| (0.0..=500.0).contains(n))
                .ok_or_else(error)?;
            Ok(RiverProfile {
                algorithm,
                rate_percent,
            })
        })
        .transpose()?;
    let mut terrains = TerrainProfile::preset(engine);
    if let Some(value) = value.get("terrains") {
        let entries = value.as_object().ok_or_else(error)?;
        for family in TerrainFamily::ALL {
            let entry = entries.get(family.key()).ok_or_else(error)?;
            let enabled = entry["enabled"].as_bool().ok_or_else(error)?;
            let min = if enabled { 1.0 } else { 0.0 };
            let rate_percent = entry["rate_percent"]
                .as_f64()
                .filter(|rate| (min..=500.0).contains(rate))
                .ok_or_else(error)?;
            *terrains.rate_mut(family) = TerrainRate {
                enabled,
                rate_percent,
            };
        }
    }
    let mut trees = TreeProfile::preset(engine);
    if let Some(value) = value.get("trees") {
        let saplings = &value["saplings"];
        let forests = &value["forests"];
        let number = |v: &Value, key: &str| v[key].as_f64().ok_or_else(error);
        let flag = |v: &Value, key: &str| v[key].as_bool().ok_or_else(error);
        let placement = match string(saplings, "placement")? {
            "everywhere" => SaplingPlacement::Everywhere,
            "forests_only" => SaplingPlacement::ForestsOnly,
            "outside_forests" => SaplingPlacement::OutsideForests,
            _ => return Err(error()),
        };
        trees = TreeProfile {
            base_quota_percent: number(value, "base_quota_percent")?,
            palm_quota_percent: number(value, "palm_quota_percent")?,
            saplings: SaplingProfile {
                enabled: flag(saplings, "enabled")?,
                in_global_pool: flag(saplings, "in_global_pool")?,
                global_share_percent: number(saplings, "global_share_percent")?,
                quota_percent: number(saplings, "quota_percent")?,
                placement,
            },
            forests: ForestProfile {
                enabled: flag(forests, "enabled")?,
                share_percent: number(forests, "share_percent")?,
                trees_per_forest: number(forests, "trees_per_forest")?,
                variation_percent: number(forests, "tree_count_variation_percent")?,
            },
        };
        if !trees.is_valid() {
            return Err(error());
        }
    }
    let mut stones = StoneProfile::preset(engine);
    if let Some(value) = value.get("building_stones") {
        let groups = &value["groups"];
        let number = |v: &Value, key: &str| v[key].as_f64().ok_or_else(error);
        stones = StoneProfile {
            anchor_density_percent: number(value, "anchor_density_percent")?,
            average_quantity: number(value, "average_quantity")?,
            groups_enabled: groups["enabled"].as_bool().ok_or_else(error)?,
            group_share_percent: number(groups, "share_percent")?,
            stones_per_group: number(groups, "stones_per_group")?,
            variation_percent: number(groups, "stone_count_variation_percent")?,
        };
        if !stones.is_valid() {
            return Err(error());
        }
    }
    let mut decorations = DecorationProfile::preset(engine);
    if let Some(value) = value.get("decorations") {
        decorations.grass_variants = value["grass_variants"].as_bool().ok_or_else(error)?;
        for family in DecorationFamily::ALL {
            *decorations.rate_mut(family) =
                value["rates"][family.key()].as_f64().ok_or_else(error)?;
        }
        if !decorations.is_valid() {
            return Err(error());
        }
    }
    let start_swamp = value
        .get("start_swamp")
        .map(|swamp| {
            let shape = match string(swamp, "shape")? {
                "native" => SwampShape::Native,
                "hex" => SwampShape::Hexagon,
                _ => return Err(error()),
            };
            Ok(StartSwampProfile {
                enabled: swamp["enabled"].as_bool().ok_or_else(error)?,
                shape,
                radius: integer(&swamp["radius"], 1, 16)? as u8,
                distance_from_border: integer(&swamp["distance_from_border"], 0, 512)? as u16,
                force_extended: swamp["force_extended"].as_bool().ok_or_else(error)?,
                center_extension_limit: integer(&swamp["center_extension_limit"], 2, 512)? as u16,
            })
        })
        .transpose()?;
    let mut start_objects = StartObjectsProfile::default();
    if let Some(objects) = value.get("start_objects") {
        start_objects = StartObjectsProfile {
            forest_enabled: objects["forest_enabled"].as_bool().ok_or_else(error)?,
            adults: integer(&objects["adults"], 1, 100)? as u8,
            saplings: integer(&objects["saplings"], 1, 100)? as u8,
            stones_enabled: objects["stones_enabled"].as_bool().ok_or_else(error)?,
            anchors: integer(&objects["anchors"], 1, 50)? as u8,
            average_quantity: objects["average_quantity"].as_f64().ok_or_else(error)?,
        };
        if !start_objects.is_valid() {
            return Err(error());
        }
    }
    let mut start_minerals = StartMineralsProfile::preset(engine);
    if let Some(mineral) = value.get("start_minerals") {
        start_minerals.enabled = mineral["enabled"].as_bool().ok_or_else(error)?;
        start_minerals.shape = match string(mineral, "shape")? {
            "hexagon" => MineralZoneShape::Hexagon,
            "organic" => MineralZoneShape::Organic,
            _ => return Err(error()),
        };
        start_minerals.allocation = match string(mineral, "allocation")? {
            "equal" => MineralZoneAllocation::Equal,
            "proportional" => MineralZoneAllocation::Proportional,
            "custom" => MineralZoneAllocation::Custom,
            _ => return Err(error()),
        };
        start_minerals.radius = integer(&mineral["radius"], 1, 16)? as u8;
        start_minerals.total_core_cells =
            integer(&mineral["total_core_cells"], 1, (5 * MAX_CORE_CELLS) as i64)? as u16;
        for i in 0..5 {
            start_minerals.active[i] = mineral["active"][i].as_bool().ok_or_else(error)?;
            start_minerals.core_cells[i] =
                integer(&mineral["core_cells"][i], 1, MAX_CORE_CELLS as i64)? as u16;
            start_minerals.mean[i] = integer(&mineral["mean"][i], 1, 15)? as u8;
        }
    }
    let profile = CustomResources {
        start_minerals,
        start_objects,
        start_swamp,
        decorations,
        stones,
        trees,
        rivers,
        terrains,
        minerals: MineralProfile {
            algorithm,
            occupancy_percent: pct(&m["occupancy"])?,
            shares,
            variation,
            mean,
        },
        fish: FishProfile {
            fill_percent: pct(&f["fill"])?,
            mean: integer(&f["mean"], 1, 15)? as u8,
            near_shore: f["near_shore"].as_bool().ok_or_else(error)?,
            band: integer(&f["band"], 1, 4096)? as u16,
        },
    };
    Ok((engine, profile.normalized(engine)))
}
fn engine_key(engine: EngineMode) -> &'static str {
    match engine {
        EngineMode::Classic => "legacy",
        EngineMode::Upgraded => "upgraded",
    }
}
fn geography_key(geography: Geography) -> &'static str {
    match geography {
        Geography::Classic => "classic",
        Geography::Continental => "continental",
        Geography::Islands(IslandKind::IndividualSimplex) => "large_islands",
        Geography::Islands(IslandKind::Teams) => "team_islands",
        Geography::Islands(IslandKind::Individual) => "wavy_islands",
    }
}
fn departure_key(departure: DepartureMode) -> &'static str {
    match departure {
        DepartureMode::Automatic => "auto",
        DepartureMode::Classic => "classic",
        DepartureMode::Spacing => "balanced",
        DepartureMode::Fair => "fair",
        DepartureMode::Teams => "teams",
        DepartureMode::Islands => "islands",
    }
}

pub fn mode_label(key: &str) -> &str {
    match key {
        "legacy" => "Classique",
        "upgraded" => "Amélioré",
        "custom" => "Personnalisé",
        _ => key,
    }
}
pub fn geography_label(key: &str) -> &str {
    match key {
        "classic" => "Classique",
        "continental" => "Continental",
        "large_islands" => "Îles individuelles",
        "team_islands" => "Îles par équipe",
        "wavy_islands" => "Îles individuelles — relief ondulé",
        "small_islands" => "Petites îles",
        _ => key,
    }
}
pub fn departure_label(key: &str) -> &str {
    match key {
        "auto" => "Automatique",
        "classic" => "Classique",
        "balanced" => "Éloignement",
        "fair" => "Équilibré",
        "teams" => "Par équipes",
        "islands" => "Îles",
        _ => key,
    }
}
pub fn mirror_label(value: u64) -> &'static str {
    ["Aucun", "Axe long", "Axe court", "Les deux"]
        .get(value as usize)
        .copied()
        .unwrap_or("—")
}

#[derive(Clone)]
pub(crate) struct Entry {
    pub id: String,
    pub name: String,
    pub payload: Value,
    // Cached compatibility: do not compare large imported masks on every frame.
    pub settings: Option<Settings>,
    pub geography: String,
}
impl Entry {
    pub fn new(id: String, name: String, payload: Value) -> Result<Self, String> {
        let name = valid_name(&name)?;
        let (settings, geography) = inspect(&payload)?;
        Ok(Self {
            id,
            name,
            payload,
            settings,
            geography,
        })
    }
    pub fn document(&self) -> Value {
        json!({"id":self.id, "name":self.name, "configuration":self.payload})
    }
    pub fn new_native(name: String, settings: Settings) -> Result<Self, String> {
        Self::new(new_id(), name, settings.document())
    }
    pub fn is_r4(&self) -> bool {
        self.payload.get("custom").is_some()
    }
}
fn integer(value: &Value, low: i64, high: i64) -> Result<i64, String> {
    value
        .as_i64()
        .filter(|n| (low..=high).contains(n))
        .ok_or_else(|| "Configuration : entier hors limites.".into())
}
fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Configuration : champ {key} invalide."))
}
fn slots<T: Copy>(
    value: &Value,
    default: T,
    parse: impl Fn(&Value) -> Result<T, String>,
) -> Result<[T; 20], String> {
    let values = value
        .as_array()
        .filter(|a| a.len() == 20)
        .ok_or("Configuration : vingt joueurs requis.")?;
    let mut result = [default; 20];
    for (slot, item) in result.iter_mut().zip(values) {
        *slot = parse(item)?;
    }
    Ok(result)
}
fn inspect(v: &Value) -> Result<(Option<Settings>, String), String> {
    let mode = string(v, "mode")?;
    let archetype = string(v, "archetype")?;
    let r4 = v.get("custom").is_some();
    let required = [
        "mode",
        "archetype",
        "size",
        "players",
        "mirror",
        "starts",
        "nations",
        "teams",
        "random_team_count",
    ];
    let object = v.as_object().ok_or("Configuration invalide.")?;
    if required.iter().any(|k| !object.contains_key(*k))
        || object.keys().any(|k| {
            !required.contains(&k.as_str())
                && k != "seed"
                && k != "custom"
                && k != "resource_profile"
        })
    {
        return Err("Champs de configuration inconnus ou manquants.".into());
    }
    if !matches!(mode, "legacy" | "upgraded" | "custom") {
        return Err("Mode de génération inconnu.".into());
    }
    let custom_rust = match (r4, mode, v.get("resource_profile")) {
        (false, "custom", Some(profile)) => Some(inspect_resources(profile)?),
        (false, "custom", None) | (_, _, Some(_)) => {
            return Err("Profil de ressources Rust absent ou inattendu.".into())
        }
        _ => None,
    };
    let size = integer(&v["size"], 256, 768)? as usize;
    let limit = SIZES_AND_PLAYERS
        .iter()
        .find(|(s, _)| *s == size)
        .map(|(_, n)| *n)
        .ok_or("Taille inconnue.")?;
    let count = integer(&v["players"], 2, limit as i64)? as usize;
    let mirror = MirrorMode::try_from(integer(&v["mirror"], 0, 3)? as u8).unwrap();
    let random_team_count = integer(&v["random_team_count"], 2, 20)? as u8;
    let nations = slots(&v["nations"], 255, |n| {
        let n = integer(n, 0, 255)? as u8;
        if matches!(n, 0..=3 | 255) {
            Ok(n)
        } else {
            Err("Civilisation inconnue.".into())
        }
    })?;
    let teams = slots(&v["teams"], 0, |n| Ok(integer(n, -1, 20)? as i8))?;
    let departure = match string(v, "starts")? {
        "auto" => DepartureMode::Automatic,
        "classic" => DepartureMode::Classic,
        "balanced" => DepartureMode::Spacing,
        "fair" => DepartureMode::Fair,
        "teams" => DepartureMode::Teams,
        "islands" => DepartureMode::Islands,
        _ => return Err("Algorithme de départ inconnu.".into()),
    };
    let seed = v
        .get("seed")
        .and_then(Value::as_u64)
        .and_then(|n| u32::try_from(n).ok());
    if let Some(raw) = v.get("seed") {
        // R4 accepts signed and arbitrarily large integers. Keep them intact,
        // but allow loading only when representable by the current Rust UI.
        if !raw.is_number() || raw.to_string().contains(['.', 'e', 'E']) {
            return Err("Seed entier requis.".into());
        }
        if !r4 && seed.is_none() {
            return Err("Seed Rust hors limites.".into());
        }
    }
    let mut geography = archetype;
    let mut compatible =
        (mode != "custom" || custom_rust.is_some()) && (v.get("seed").is_none() || seed.is_some());
    if r4 {
        if !matches!(
            archetype,
            "continental" | "large_islands" | "team_islands" | "small_islands"
        ) {
            return Err("Archétype R4 inconnu.".into());
        }
        let custom = &v["custom"];
        let base = string(custom, "base_mode")?;
        if integer(&custom["schema_version"], 2, 2).is_err()
            || !matches!(base, "legacy" | "upgraded")
            || string(custom, "base_archetype")? != archetype
            || (mode != "custom" && base != mode)
            || !custom["profile"].is_object()
            || !custom["sections"].is_object()
            || !custom["archetype_profile"].is_object()
            || !custom["start_packages"]
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_string))
        {
            return Err("Profil Custom R4 invalide ou incohérent.".into());
        }
        // A standard Rust preset can replace only the exact R4 preset it ports.
        // Preserve all JSON for edited profiles and never silently approximate.
        static BASELINES: OnceLock<Value> = OnceLock::new();
        let baselines = BASELINES.get_or_init(|| {
            serde_json::from_str(include_str!("../../data/r4_configurations.json"))
                .expect("R4 presets")
        });
        if let Some(baseline) = baselines
            .as_array()
            .unwrap()
            .iter()
            .find(|p| &p["custom"] == custom)
        {
            geography = baseline["geography"].as_str().unwrap();
        } else {
            compatible = false;
        }
        if archetype == "continental" && !compatible {
            geography = "continental";
        }
    }
    let geo = match geography {
        "classic" => Geography::Classic,
        "continental" => Geography::Continental,
        "large_islands" => Geography::Islands(IslandKind::IndividualSimplex),
        "team_islands" => Geography::Islands(IslandKind::Teams),
        "wavy_islands" if !r4 => Geography::Islands(IslandKind::Individual),
        "small_islands" if r4 => {
            compatible = false;
            Geography::Continental
        }
        _ => return Err("Archétype inconnu.".into()),
    };
    if matches!(geo, Geography::Islands(_)) {
        compatible &= mirror == MirrorMode::None
            && (matches!(
                departure,
                DepartureMode::Automatic | DepartureMode::Islands | DepartureMode::Spacing
            ) || (geo == Geography::Islands(IslandKind::Teams)
                && departure == DepartureMode::Teams));
    } else {
        compatible &= departure != DepartureMode::Islands;
    }
    let (engine, custom_resources) = match custom_rust {
        Some((base, p)) => (base, Some(p)),
        None => (
            if mode == "legacy" {
                EngineMode::Classic
            } else {
                EngineMode::Upgraded
            },
            None,
        ),
    };
    let settings = compatible.then_some(Settings {
        engine,
        custom_resources,
        geography: geo,
        side: size,
        count,
        seed,
        departure,
        mirror,
        nations,
        teams,
        random_team_count,
    });
    Ok((settings, geography.to_owned()))
}

pub fn valid_name(name: &str) -> Result<String, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 100 || name.chars().any(char::is_control) {
        Err("Nom requis (1–100 caractères).".into())
    } else {
        Ok(trimmed.to_owned())
    }
}
fn name_key(name: &str) -> String {
    static EXCEPTIONS: OnceLock<std::collections::HashMap<char, &str>> = OnceLock::new();
    let exceptions = EXCEPTIONS.get_or_init(|| {
        include_str!("../../data/configuration_casefold.tsv")
            .lines()
            .map(|line| {
                let (code, folded) = line.split_once('\t').expect("casefold table");
                (
                    char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap(),
                    folded,
                )
            })
            .collect()
    });
    let mut key = String::new();
    for c in name.chars() {
        if let Some(folded) = exceptions.get(&c) {
            key.push_str(folded);
        } else {
            key.extend(c.to_lowercase());
        }
    }
    key
}
pub fn name_exists(entries: &[Entry], name: &str, except: Option<&str>) -> bool {
    entries
        .iter()
        .any(|e| Some(e.id.as_str()) != except && name_key(&e.name) == name_key(name))
}
pub fn new_id() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{:032x}-{:08x}-{:016x}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}
pub fn merge(existing: &[Entry], incoming: Vec<Entry>) -> Vec<Entry> {
    let mut names: HashSet<_> = existing.iter().map(|e| name_key(&e.name)).collect();
    incoming
        .into_iter()
        .map(|mut entry| {
            let base = entry.name.clone();
            let mut number = 2;
            while names.contains(&name_key(&entry.name)) {
                let suffix = format!(" ({number})");
                entry.name = base.chars().take(100 - suffix.len()).collect::<String>() + &suffix;
                number += 1;
            }
            names.insert(name_key(&entry.name));
            entry.id = new_id();
            entry
        })
        .collect()
}
pub fn read(path: &Path) -> Result<Vec<Entry>, String> {
    let mut file = fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_BYTES + 1);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Collection supérieure à 64 Mio.".into());
    }
    let root: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let format = string(&root, "format")?;
    if !matches!(format, FORMAT | R4_FORMAT) || root["version"].as_u64() != Some(1) {
        return Err("Format de collection inconnu.".into());
    }
    let rows = root["configurations"]
        .as_array()
        .ok_or("Liste de configurations manquante.")?;
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        if row.as_object().map(|o| o.len()) != Some(3) {
            return Err("Entrée de collection invalide.".into());
        }
        let id = string(row, "id")?;
        if id.is_empty() || id.chars().count() > 100 || !ids.insert(id) {
            return Err("Identifiant invalide ou en double.".into());
        }
        let entry = Entry::new(
            id.to_owned(),
            string(row, "name")?.to_owned(),
            row["configuration"].clone(),
        )?;
        if format == R4_FORMAT && !entry.is_r4() {
            return Err("Profil R4 manquant.".into());
        }
        if !names.insert(name_key(&entry.name)) {
            return Err("Nom en double.".into());
        }
        entries.push(entry);
    }
    Ok(entries)
}
pub fn write(path: &Path, entries: &[Entry]) -> Result<(), String> {
    let value = json!({"format":FORMAT,"version":1,"configurations":entries.iter().map(Entry::document).collect::<Vec<_>>()});
    let bytes = serde_json::to_vec(&value).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Collection supérieure à 64 Mio.".into());
    }
    let parent = path.parent().ok_or("Dossier indisponible.")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = parent.join(format!(".configurations-{}.tmp", new_id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|e| e.to_string())
}
pub fn local_path() -> Option<PathBuf> {
    crate::appearance::Appearance::path()
        .map(|p| p.with_file_name("rust-configurations.json"))
        .or_else(|| {
            let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
            Some(
                PathBuf::from(home)
                    .join("Settlers3MapGen")
                    .join("rust-configurations.json"),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn native() -> Settings {
        Settings {
            engine: EngineMode::Upgraded,
            custom_resources: None,
            geography: Geography::Islands(IslandKind::Teams),
            side: 768,
            count: 12,
            seed: None,
            departure: DepartureMode::Teams,
            mirror: MirrorMode::None,
            nations: std::array::from_fn(|i| [0, 1, 2, 3, 255][i % 5]),
            teams: std::array::from_fn(|i| [-1, 0, 1, 2, 20][i % 5]),
            random_team_count: 4,
        }
    }
    #[test]
    fn native_roundtrip_keeps_all_slots_and_seed_policy() {
        let generation = native();
        let mut fixed = generation.clone();
        fixed.seed = Some(42);
        let path = std::env::temp_dir().join(format!("mapgen-config-{}.json", new_id()));
        let entries = vec![
            Entry::new_native("Îles".into(), generation.clone()).unwrap(),
            Entry::new_native("Fixe".into(), fixed.clone()).unwrap(),
        ];
        write(&path, &entries).unwrap();
        let loaded = read(&path).unwrap();
        assert!(loaded[0].settings.as_ref() == Some(&generation));
        assert!(loaded[1].settings.as_ref() == Some(&fixed));
        assert_eq!(loaded[0].id, entries[0].id);
        assert_eq!(loaded[0].payload, entries[0].payload);
        // Replace existing collection atomically.
        write(&path, &loaded[..1]).unwrap();
        assert_eq!(read(&path).unwrap().len(), 1);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn native_custom_profile_roundtrips_without_losing_base_or_resources() {
        let mut settings = native();
        settings.engine = EngineMode::Classic;
        let mut profile = CustomResources::preset(settings.engine);
        profile.minerals.algorithm = MineralAlgorithm::Random;
        profile.minerals.occupancy_percent = 67.2;
        profile.fish.mean = 13;
        profile.rivers = Some(RiverProfile {
            algorithm: RiverAlgorithm::Improved,
            rate_percent: 350.0,
        });
        // Old Rust profiles omit the terrains key and inherit engine defaults.
        settings.custom_resources = Some(profile.clone());
        let previous = settings.document();
        assert!(previous["resource_profile"].get("terrains").is_none());
        assert_eq!(
            inspect_resources(&previous["resource_profile"])
                .unwrap()
                .1
                .terrains,
            profile.terrains
        );

        profile.terrains.rate_mut(TerrainFamily::Desert).enabled = false;
        profile
            .terrains
            .rate_mut(TerrainFamily::Details)
            .rate_percent = 250.5;
        profile.trees.base_quota_percent = 240.5;
        profile.trees.forests.enabled = true;
        profile.trees.forests.share_percent = 80.0;
        profile.trees.saplings.enabled = true;
        profile.trees.saplings.placement = SaplingPlacement::OutsideForests;
        profile.stones.average_quantity = 9.5;
        profile.stones.groups_enabled = true;
        profile.stones.group_share_percent = 70.0;
        profile.stones.stones_per_group = 14.0;
        *profile.decorations.rate_mut(DecorationFamily::Reefs) = 240.0;
        profile.decorations.grass_variants = true;
        profile.start_minerals = StartMineralsProfile {
            enabled: true,
            shape: MineralZoneShape::Organic,
            allocation: MineralZoneAllocation::Custom,
            core_cells: [19, 62, 18, 30, 21],
            ..StartMineralsProfile::preset(settings.engine)
        };
        profile.start_objects = StartObjectsProfile {
            forest_enabled: true,
            adults: 16,
            saplings: 15,
            stones_enabled: true,
            anchors: 7,
            average_quantity: 8.5,
        };
        profile.start_swamp = Some(StartSwampProfile {
            shape: SwampShape::Hexagon,
            radius: 5,
            distance_from_border: 8,
            force_extended: true,
            center_extension_limit: 50,
            ..StartSwampProfile::preset(settings.geography)
        });
        settings.custom_resources = Some(profile);
        let entry = Entry::new_native("Personnalisé".into(), settings.clone()).unwrap();
        assert_eq!(entry.payload["mode"], "custom");
        assert!(entry.settings.as_ref() == Some(&settings));
        let path = std::env::temp_dir().join(format!("mapgen-config-{}.json", new_id()));
        write(&path, &[entry]).unwrap();
        assert!(read(&path).unwrap()[0].settings.as_ref() == Some(&settings));
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn r4_defaults_load_and_custom_mask_survives_roundtrip() {
        let baselines: Value =
            serde_json::from_str(include_str!("../../data/r4_configurations.json")).unwrap();
        for baseline in baselines.as_array().unwrap() {
            let custom = baseline["custom"].clone();
            let mut payload = native().document();
            payload["custom"] = custom.clone();
            payload["mode"] = custom["base_mode"].clone();
            payload["archetype"] = custom["base_archetype"].clone();
            payload["starts"] = json!("auto");
            let e = Entry::new(new_id(), "R4".into(), payload).unwrap();
            assert!(e.settings.is_some(), "{}", baseline["geography"]);
            assert_eq!(e.geography, baseline["geography"].as_str().unwrap());
        }
        let custom = baselines
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["geography"] == "team_islands" && b["custom"]["base_mode"] == "upgraded")
            .unwrap()["custom"]
            .clone();
        let mut payload = native().document();
        payload["mode"] = json!("custom");
        payload["custom"] = custom;
        let mask: Vec<_> = (0..4096).map(|n| n % 256).collect();
        payload["custom"]["archetype_profile"]["morphology"]["mask_layers"][0]
            ["provider_settings"] = json!({"grid_side":64,"grid":mask});
        let entry = Entry::new(new_id(), "Masque".into(), payload.clone()).unwrap();
        assert!(entry.settings.is_none());
        let path = std::env::temp_dir().join(format!("mapgen-config-{}.json", new_id()));
        write(&path, &[entry]).unwrap();
        assert_eq!(read(&path).unwrap()[0].payload, payload);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn collisions_and_invalid_entries_are_handled() {
        let a = Entry::new_native("Straße".into(), native()).unwrap();
        let b = Entry::new_native("STRASSE".into(), native()).unwrap();
        let id = b.id.clone();
        let merged = merge(&[a], vec![b]);
        assert_eq!(merged[0].name, "STRASSE (2)");
        assert_ne!(merged[0].id, id);
        let mut invalid = native().document();
        invalid["nations"][19] = json!(4);
        assert!(Entry::new(new_id(), "Invalid".into(), invalid).is_err());
        let mut wrong = native().document();
        wrong["mirror"] = json!(1);
        assert!(Entry::new(new_id(), "Unavailable".into(), wrong)
            .unwrap()
            .settings
            .is_none());
    }
    #[test]
    fn loading_seedless_preserves_seed_and_all_player_choices() {
        let mut generation = crate::generation::Generation::default();
        let original_seed = generation.configuration(true).seed;
        let settings = native();
        generation.apply_configuration(&settings);
        assert!(generation.configuration(false) == settings);
        assert_eq!(generation.configuration(true).seed, original_seed);
        let mut fixed = settings;
        fixed.seed = Some(9876);
        generation.apply_configuration(&fixed);
        assert!(generation.configuration(true) == fixed);
    }
}
