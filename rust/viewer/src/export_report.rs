//! Portable statistics reports from the same analysis used by the viewer.
use mapgen_edm::{
    analysis::{MapStats, FAMILIES, OBJECT_FAMILIES},
    Map,
};
use std::collections::BTreeMap;

type Row = (String, String, String, String);
const MINERALS: [&str; 5] = ["coal", "iron", "gold", "gems", "sulfur"];
const TERRAIN: [&str; 11] = [
    "grass",
    "mountain",
    "desert",
    "swamp",
    "mud",
    "shore",
    "river",
    "water",
    "path",
    "agriculture",
    "other",
];

pub(crate) struct Report {
    rows: Vec<Row>,
    name: String,
}
impl Report {
    pub fn new(
        name: &str,
        map: &Map,
        stats: &MapStats,
        snapshot: &crate::session::Snapshot,
    ) -> Self {
        let mut report = Self {
            rows: Vec::new(),
            name: name.into(),
        };
        let rows = &mut report.rows;
        let mut put = |section: &str, metric: &str, key: &str, value: usize| {
            rows.push((section.into(), metric.into(), key.into(), value.to_string()));
        };
        let cells = map.side() * map.side();
        let water = stats.families[7];
        let land = cells - water;
        for (metric, value) in [
            ("side", map.side()),
            ("cells", cells),
            ("players", stats.players.len()),
            ("land_cells", land),
            ("water_cells", water),
            ("ocean_cells", stats.ocean),
            ("inland_water_cells", water.saturating_sub(stats.ocean)),
            ("mountain_cells", stats.families[1]),
            ("desert_cells", stats.families[2]),
            ("swamp_cells", stats.families[3]),
            ("mud_cells", stats.families[4]),
            ("shore_cells", stats.families[5]),
            ("river_cells", stats.families[6]),
            (
                "snow_family_cells",
                stats.terrain[35] + stats.terrain[128] + stats.terrain[129],
            ),
            ("green_grass_cells", stats.terrain[16]),
            ("grass_detail_cells", stats.terrain[18] + stats.terrain[19]),
            ("dry_grass_cells", stats.terrain[24]),
            ("rocky_grass_patch_cells", stats.terrain[34]),
            (
                "mountain_non_snow_cells",
                stats.terrain[17] + stats.terrain[32] + stats.terrain[33] + stats.terrain[34],
            ),
        ] {
            put("general", metric, "", value);
        }
        for (i, count) in stats.families.iter().enumerate() {
            put("terrain_family", "cells", TERRAIN[i], *count);
        }
        for (section, values) in [
            ("terrain_id", &stats.terrain),
            ("object_id", &stats.objects),
            ("land_height", &stats.heights),
        ] {
            for (id, count) in values.iter().enumerate() {
                put(section, "cells", &id.to_string(), *count);
            }
        }
        for (name, ids) in OBJECT_FAMILIES {
            put(
                "object_family",
                "count",
                name,
                ids.iter().map(|&id| stats.objects[id as usize]).sum(),
            );
        }
        for (name, data) in MINERALS.iter().zip(&stats.minerals) {
            put("mineral", "cells", name, data.cells);
            put("mineral", "stock", name, data.open_stock + data.snow_stock);
            put("mineral", "open_stock", name, data.open_stock);
            put("mineral", "snow_stock", name, data.snow_stock);
        }
        put("resources", "fish_cells", "", stats.fish_cells);
        put("resources", "fish_stock", "", stats.fish_stock);
        let sum =
            |ids: std::ops::RangeInclusive<usize>| ids.map(|id| stats.objects[id]).sum::<usize>();
        for (name, count) in [
            ("adult_wood_trees", sum(68..=77) + sum(80..=81)),
            ("palms", sum(78..=79)),
            ("adult_trees_including_palms", sum(68..=81)),
            ("plantations", stats.objects[84]),
            ("saplings_stage_2", sum(216..=222)),
            ("saplings_stage_1", sum(224..=230)),
            ("saplings", stats.objects[84]),
            ("tree_saplings_stage_2", sum(216..=222) - stats.objects[221]),
            ("palm_saplings_stage_2", stats.objects[221]),
            ("tree_saplings_stage_1", sum(224..=230) - stats.objects[229]),
            ("palm_saplings_stage_1", stats.objects[229]),
            (
                "tree_saplings",
                sum(216..=222) + sum(224..=230) - stats.objects[221] - stats.objects[229],
            ),
            ("palm_saplings", stats.objects[221] + stats.objects[229]),
        ] {
            put("vegetation", name, "", count);
        }
        for id in 115..=127 {
            put(
                "building_stone",
                "anchors",
                &id.to_string(),
                stats.objects[id],
            );
            put(
                "building_stone",
                "stock",
                &id.to_string(),
                stats.objects[id] * (127 - id),
            );
        }
        put("building_stones", "anchors_total", "", sum(115..=127));
        put("building_stones", "anchors_active", "", sum(115..=126));
        put(
            "building_stones",
            "anchors_exhausted_127",
            "",
            stats.objects[127],
        );
        put(
            "building_stones",
            "stock_total",
            "",
            (115..127).map(|id| stats.objects[id] * (127 - id)).sum(),
        );
        for (name, count) in [
            ("wheat", sum(85..=93)),
            ("vine", sum(94..=102)),
            ("rice", sum(103..=110)),
            ("bee_nests", sum(247..=253)),
        ] {
            put("agriculture", "cells", name, count);
        }
        for (name, components) in [
            ("island", &stats.islands),
            ("mountain", &stats.mountains),
            ("lake", &stats.lakes),
            ("river", &stats.rivers),
        ] {
            put(name, "count", "", components.len());
            for (index, count) in components.iter().enumerate() {
                put(name, "cells", &(index + 1).to_string(), *count);
            }
        }
        for player in &stats.players {
            let key = format!("P{}", player.slot + 1);
            put(
                "player_metadata",
                "start_x",
                &key,
                player.position.0 as usize,
            );
            put(
                "player_metadata",
                "start_y",
                &key,
                player.position.1 as usize,
            );
            if let Some((distance, slot)) = player.nearest {
                put("player_metadata", "nearest_player", &key, slot + 1);
                put("player_metadata", "nearest_distance_hex", &key, distance);
            }
            for (radius, stock) in [("0-50", &player.inner), ("51-100", &player.outer)] {
                let key = format!("{key}_{radius}");
                put("player_local", "trees", &key, stock.trees);
                put("player_local", "building_stone_stock", &key, stock.stone);
                put("player_local", "fish_stock", &key, stock.fish);
                for (ore, value) in MINERALS.iter().zip(stock.ore) {
                    put("player_local", &format!("{ore}_stock"), &key, value);
                }
            }
        }
        put("source_format", "version", "", map.version() as usize);
        match snapshot {
            crate::session::Snapshot::Generated(_, data) => {
                for (slot, player) in data.slots.iter().enumerate() {
                    let key = format!("P{}", slot + 1);
                    put("player_metadata", "nation", &key, player.nation as usize);
                    put("player_metadata", "team", &key, player.team as usize);
                    put(
                        "player_metadata",
                        "placed",
                        &key,
                        usize::from(player.position.is_some()),
                    );
                }
                for check in &data.checks {
                    put(
                        "generation_checks",
                        "passed",
                        &check.label,
                        usize::from(check.passed),
                    );
                }
            }
            crate::session::Snapshot::Imported(..) => {
                for (slot, nation) in map.start_nations().iter().enumerate() {
                    if let Some(nation) = nation {
                        put(
                            "player_metadata",
                            "nation",
                            &format!("P{}", slot + 1),
                            *nation as usize,
                        );
                    }
                }
            }
        }
        for (name, count) in [
            ("birch", sum(68..=69)),
            ("elm", sum(70..=71)),
            ("oak", stats.objects[72]),
            ("other_adult", sum(73..=77) + sum(80..=81)),
            ("palm", sum(78..=79)),
        ] {
            put("vegetation_family", "count", name, count);
        }
        let mut ore_support = 0usize;
        let mut ore_open = [0usize; 5];
        let mut ore_snow = [0usize; 5];
        let mut all_heights = [0usize; 256];
        let mut claims = [0usize; 256];
        for cell in map.area().chunks_exact(6) {
            all_heights[cell[0] as usize] += 1;
            claims[cell[3] as usize] += 1;
            if let Some(ore) = mapgen_edm::analysis::ore_family(cell[5]) {
                if mapgen_edm::analysis::snowy(cell[1]) {
                    ore_snow[ore] += 1;
                } else {
                    ore_open[ore] += 1;
                }
                if mapgen_edm::analysis::terrain_family(cell[1]) == 1 {
                    ore_support += 1;
                }
            }
        }
        put("resources", "mining_support_cells", "", stats.families[1]);
        put("resources", "mining_occupied_cells", "", ore_support);
        for (i, ore) in MINERALS.iter().enumerate() {
            put("mineral", "open_cells", ore, ore_open[i]);
            put("mineral", "snow_covered_cells", ore, ore_snow[i]);
        }
        for id in 0..256 {
            put("height", "cells", &id.to_string(), all_heights[id]);
            put("claims", "cells", &id.to_string(), claims[id]);
        }
        for (name, count) in &stats.checks {
            put("diagnostics", "cells", name, *count);
        }
        let pct = |count: usize, total: usize| {
            if total == 0 {
                0.0
            } else {
                100.0 * count as f64 / total as f64
            }
        };
        for (metric, value) in [
            ("land_pct", pct(land, cells)),
            ("water_pct", pct(water, cells)),
            ("mountain_pct_land", pct(stats.families[1], land)),
        ] {
            rows.push((
                "general".into(),
                metric.into(),
                String::new(),
                format!("{value:.6}"),
            ));
        }
        for (i, count) in stats.families.iter().enumerate() {
            rows.push((
                "terrain_family".into(),
                "pct_map".into(),
                TERRAIN[i].into(),
                format!("{:.6}", pct(*count, cells)),
            ));
        }
        let stone_stock: usize = (115..127).map(|id| stats.objects[id] * (127 - id)).sum();
        let ore_stock: usize = stats
            .minerals
            .iter()
            .map(|m| m.open_stock + m.snow_stock)
            .sum();
        for (metric, count, denom) in [
            (
                "adult_trees_per_1000_land",
                sum(68..=77) + sum(80..=81),
                land,
            ),
            ("palms_per_1000_land", sum(78..=79), land),
            ("saplings_per_1000_land", stats.objects[84], land),
            ("building_stone_stock_per_1000_land", stone_stock, land),
            ("fish_stock_per_1000_water", stats.fish_stock, water),
            (
                "mineral_stock_per_1000_mountain",
                ore_stock,
                stats.families[1],
            ),
            (
                "agriculture_cells_per_1000_land",
                sum(85..=110) + sum(247..=253),
                land,
            ),
        ] {
            rows.push((
                "densities".into(),
                "per_1000".into(),
                metric.into(),
                format!("{:.4}", 10.0 * pct(count, denom)),
            ));
        }
        rows.push((
            "resources".into(),
            "mining_support_occupancy_pct".into(),
            String::new(),
            format!("{:.6}", pct(ore_support, stats.families[1])),
        ));
        for (section, hist) in [("height", &all_heights), ("land_height", &stats.heights)] {
            for quantile in [0, 25, 50, 75, 100] {
                let value = mapgen_edm::analysis::height_percentile(hist, quantile as f64);
                rows.push((
                    section.into(),
                    "percentile".into(),
                    quantile.to_string(),
                    format!("{value:.4}"),
                ));
            }
        }
        // All raw IDs and family counts are present, even when zero.
        debug_assert_eq!(TERRAIN.len(), FAMILIES.len());
        report
    }
    pub fn csv(&self) -> Vec<u8> {
        let mut s = String::from("\u{feff}section,metric,key,value\r\n");
        for (section, metric, key, value) in &self.rows {
            let quote = |v: &str| format!("\"{}\"", v.replace('"', "\"\""));
            s.push_str(&format!(
                "{},{},{},{}\r\n",
                quote(section),
                quote(metric),
                quote(key),
                value
            ));
        }
        s.into_bytes()
    }
    pub fn json(&self) -> Vec<u8> {
        let mut sections: BTreeMap<&str, BTreeMap<&str, Vec<(&str, &str)>>> = BTreeMap::new();
        for (section, metric, key, value) in &self.rows {
            sections
                .entry(section)
                .or_default()
                .entry(metric)
                .or_default()
                .push((key, value));
        }
        let mut text=format!("{{\n  \"schema_version\": 1,\n  \"source\": {{\"name\": {}, \"analysis\": \"mapgen-rust\"}}",json_string(&self.name));
        for (section, metrics) in sections {
            text.push_str(&format!(",\n  {}: {{", json_string(section)));
            let mut first = true;
            for (metric, values) in metrics {
                if !first {
                    text.push(',');
                }
                first = false;
                text.push_str(&format!("\n    {}: ", json_string(metric)));
                if values.len() == 1 && values[0].0.is_empty() {
                    text.push_str(values[0].1);
                } else {
                    text.push('{');
                    for (index, (key, value)) in values.iter().enumerate() {
                        if index > 0 {
                            text.push(',');
                        }
                        text.push_str(&format!("{}:{}", json_string(key), value));
                    }
                    text.push('}');
                }
            }
            text.push_str("\n  }");
        }
        text.push_str("\n}\n");
        text.into_bytes()
    }
}

fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
