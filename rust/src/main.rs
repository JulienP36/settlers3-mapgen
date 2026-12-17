use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::str::FromStr;

use mapgen_edm::{
    export::{self, ExportFormat, ExportPlayers},
    relief::{
        select_classic_starts_with_mirror, ClassicRelief, ClassicSlot, DepartureMode, EngineMode,
        FinishedRelief, Geography, IslandGeometry, IslandKind, IslandRelief, IslandTerrain,
        MapRequest, MirrorMode, PlayerOptions, StartArea,
    },
    Map,
};

const USAGE: &str = "Usage: mapgen-inspect FILE [--area-out PATH] [--rgb-out PATH]\n       mapgen-inspect --upgraded-ground SIDE SEED classic|continental MIRROR OUTPUT_DIR\n       mapgen-inspect --upgraded-resources SIDE SEED classic|continental MIRROR OUTPUT_DIR [auto|spacing|fair|teams TEAMS]\n       mapgen-inspect --upgraded-objects SIDE SEED classic|continental MIRROR OUTPUT_DIR auto|spacing|fair|teams|classic TEAMS\n       mapgen-inspect --playable SIDE SEED classic|continental|individual|individual-simplex|teams|upgraded-classic|upgraded-continental|upgraded-individual-simplex|upgraded-teams MIRROR STARTS TEAMS[:COUNT] NATIONS OUTPUT_DIR [test|empty]\n       mapgen-inspect --relief SIDE SEED RAW_PATH NORMALIZED_PATH\n       mapgen-inspect --relief-finish SIDE SEED SCULPTED_PATH RELAXED_PATH TERRAIN_PATH\n       mapgen-inspect --relief-terrain SIDE SEED TERRAIN_PATH RGB_PATH\n       mapgen-inspect --relief-rivers SIDE SEED OUTPUT_DIR\n       mapgen-inspect --relief-transitions SIDE SEED TERRAIN_PATH RGB_PATH\n       mapgen-inspect --relief-surface SIDE SEED OUTPUT_DIR\n       mapgen-inspect --relief-content SIDE SEED OUTPUT_DIR\n       mapgen-inspect --relief-starts SIDE SEED GOODS SLOTS OUTPUT_DIR [RAW_AREA]\n       mapgen-inspect --relief-mirror SIDE SEED MODE GOODS SLOTS OUTPUT_DIR [RAW_AREA]\n       mapgen-inspect --relief-project-starts SIDE SEED MIRROR ALGORITHM PLAYERS OUTPUT_DIR [TEAMS]\n       mapgen-inspect --island-layout SIDE SEED individual|individual-simplex|teams TEAMS OUTPUT_DIR\n       mapgen-inspect --continental-relief SIDE SEED OUTPUT_DIR\n       mapgen-inspect --island-relief SIDE SEED individual|individual-simplex|teams TEAMS OUTPUT_DIR\n       mapgen-inspect --island-terrain SIDE SEED individual|individual-simplex|teams TEAMS OUTPUT_DIR\n       mapgen-inspect --island-content SIDE SEED individual|individual-simplex|teams TEAMS OUTPUT_DIR [NATIONS]\n       mapgen-inspect --island-starts SIDE SEED individual|individual-simplex|teams PLAYER_LABELS RAW_AREA LABELS";

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or(USAGE)?;
    if input == "--help" || input == "-h" {
        println!("{USAGE}");
        return Ok(());
    }

    if input == "--upgraded-ground"
        || input == "--upgraded-resources"
        || input == "--upgraded-objects"
    {
        use mapgen_edm::relief::UpgradedGround;
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let geography = match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("classic") => Geography::Classic,
            Some("continental") => Geography::Continental,
            _ => return Err(USAGE.into()),
        };
        let mirror = MirrorMode::try_from(parse_number::<u8>(args.next())?)?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        let departure = match args.next() {
            None => None,
            Some(value) if input != "--upgraded-ground" => {
                let mode = match value.to_str() {
                    Some("auto") => DepartureMode::Automatic,
                    Some("spacing") => DepartureMode::Spacing,
                    Some("fair") => DepartureMode::Fair,
                    Some("teams") => DepartureMode::Teams,
                    Some("classic") if input == "--upgraded-objects" => DepartureMode::Classic,
                    _ => return Err(USAGE.into()),
                };
                let input_teams = args.next().ok_or(USAGE)?;
                let teams = input_teams
                    .to_str()
                    .ok_or(USAGE)?
                    .split('/')
                    .map(str::parse)
                    .collect::<Result<Vec<u8>, _>>()?;
                Some((mode, teams))
            }
            _ => return Err(USAGE.into()),
        };
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let ground = UpgradedGround::generate(side, seed, geography, mirror)?;
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("height.bin"), ground.surface.height())?;
        fs::write(directory.join("terrain.bin"), ground.surface.ids())?;
        if input != "--upgraded-ground" {
            let mut resources = ground.resources()?;
            if let Some((mode, teams)) = departure {
                let starts = if mode == DepartureMode::Classic {
                    println!("deferred");
                    None
                } else {
                    let result = ground.departures(&resources, mode, &teams)?;
                    let (starts, missing) = format_slots(&result.positions);
                    println!("{starts}|{missing}");
                    Some(result)
                };
                if input == "--upgraded-objects" {
                    let objects = ground.objects(&mut resources, starts.as_ref(), teams.len());
                    fs::write(directory.join("trees.bin"), objects.trees)?;
                    fs::write(directory.join("decorations.bin"), objects.decorated)?;
                    fs::write(directory.join("stones.bin"), objects.final_objects)?;
                }
            } else if input == "--upgraded-objects" {
                return Err(USAGE.into());
            }
            fs::write(directory.join("minerals.bin"), resources.minerals)?;
            fs::write(directory.join("fish.bin"), resources.with_fish)?;
        }
        return Ok(());
    }

    if input == "--playable" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let name = args.next().ok_or(USAGE)?;
        let name = name.to_str().ok_or(USAGE)?;
        let (engine, name) = name
            .strip_prefix("upgraded-")
            .map_or((EngineMode::Classic, name), |name| {
                (EngineMode::Upgraded, name)
            });
        let geography = match name {
            "classic" => Geography::Classic,
            "continental" => Geography::Continental,
            "individual" => Geography::Islands(IslandKind::Individual),
            "individual-simplex" => Geography::Islands(IslandKind::IndividualSimplex),
            "teams" => Geography::Islands(IslandKind::Teams),
            _ => return Err(USAGE.into()),
        };
        let mirror = MirrorMode::try_from(parse_number::<u8>(args.next())?)?;
        let departure = match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("auto") => DepartureMode::Automatic,
            Some("classic") => DepartureMode::Classic,
            Some("spacing") => DepartureMode::Spacing,
            Some("fair") => DepartureMode::Fair,
            Some("teams") => DepartureMode::Teams,
            Some("islands") => DepartureMode::Islands,
            _ => return Err(USAGE.into()),
        };
        let parse_slots = |arg: Option<OsString>| -> Result<Vec<u8>, Box<dyn Error>> {
            Ok(arg
                .ok_or(USAGE)?
                .to_str()
                .ok_or(USAGE)?
                .split('/')
                .map(str::parse)
                .collect::<Result<Vec<_>, _>>()?)
        };
        let team_arg = args.next().ok_or(USAGE)?;
        let team_arg = team_arg.to_str().ok_or(USAGE)?;
        let (teams, random_team_count) = match team_arg.split_once(':') {
            Some((teams, count)) => (teams, count.parse()?),
            None => (team_arg, 2),
        };
        let teams = teams
            .split('/')
            .map(str::parse)
            .collect::<Result<Vec<i8>, _>>()?;
        let nations = parse_slots(args.next())?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        if teams.len() != nations.len() {
            return Err(USAGE.into());
        }
        let players = teams
            .into_iter()
            .zip(nations)
            .map(|(team, nation)| PlayerOptions { team, nation })
            .collect();
        let selection = match args.next().as_deref().and_then(|arg| arg.to_str()) {
            None => ExportPlayers::All,
            Some("test") => ExportPlayers::Placed,
            Some("empty") => ExportPlayers::Empty,
            _ => return Err(USAGE.into()),
        };
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let result = MapRequest {
            engine,
            custom_resources: None,
            side,
            seed,
            geography,
            departure,
            mirror,
            players,
            random_team_count,
        }
        .generate()?;
        let edm = export::encode(
            &result.map,
            &result.slots,
            ExportFormat::Edm,
            selection,
            result.goods,
        )?;
        let map = if selection == ExportPlayers::All {
            Some(export::encode(
                &result.map,
                &result.slots,
                ExportFormat::Map,
                selection,
                result.goods,
            )?)
        } else {
            None
        };
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("preview.area"), result.map.area())?;
        fs::write(directory.join("generated.edm"), edm)?;
        if let Some(map) = map {
            fs::write(directory.join("generated.map"), map)?;
        }
        let positions: Vec<_> = result.slots.iter().map(|slot| slot.position).collect();
        let (starts, disabled) = format_slots(&positions);
        println!("{starts}|{disabled}");
        return Ok(());
    }

    if input == "--relief" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let raw_path = args.next().ok_or(USAGE)?;
        let normalized_path = args.next().ok_or(USAGE)?;
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let relief = ClassicRelief::generate(side, seed)?;
        fs::write(raw_path, relief.raw())?;
        fs::write(normalized_path, relief.normalized())?;
        return Ok(());
    }

    if input == "--relief-finish" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let sculpted_path = args.next().ok_or(USAGE)?;
        let relaxed_path = args.next().ok_or(USAGE)?;
        let terrain_path = args.next().ok_or(USAGE)?;
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let relief = ClassicRelief::generate_finished(side, seed)?;
        fs::write(sculpted_path, relief.sculpted())?;
        fs::write(relaxed_path, relief.relaxed())?;
        fs::write(terrain_path, relief.terrain())?;
        report_relief_state(&relief);
        return Ok(());
    }

    if input == "--relief-terrain" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let terrain_path = args.next().ok_or(USAGE)?;
        let rgb_path = args.next().ok_or(USAGE)?;
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let relief = ClassicRelief::generate_finished(side, seed)?;
        let terrain = relief.classify();
        fs::write(terrain_path, terrain.ids())?;
        fs::write(rgb_path, terrain.rgb())?;
        report_relief_state(&relief);
        return Ok(());
    }

    if input == "--relief-rivers" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let (_, rivers) = ClassicRelief::generate_finished(side, seed)?.route_rivers()?;
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("terrain.bin"), rivers.ids())?;
        fs::write(directory.join("marker.bin"), rivers.markers())?;
        fs::write(directory.join("variant.bin"), rivers.variants())?;
        fs::write(directory.join("rgb.bin"), rivers.rgb())?;
        let [a, b, c] = rivers.rng_state;
        println!(
            "{a} {b} {c} {} {} {}",
            rivers.systems,
            rivers.path_cells,
            rivers.river_cells()
        );
        return Ok(());
    }

    if input == "--relief-transitions" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let terrain_path = args.next().ok_or(USAGE)?;
        let rgb_path = args.next().ok_or(USAGE)?;
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let (_, rivers) = ClassicRelief::generate_finished(side, seed)?.route_rivers()?;
        let linked = rivers.transitions();
        fs::write(terrain_path, linked.ids())?;
        fs::write(rgb_path, linked.rgb())?;
        let [a, b, c] = rivers.rng_state;
        println!("{a} {b} {c}");
        return Ok(());
    }

    if input == "--relief-surface" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let mut surface = ClassicRelief::generate_finished(side, seed)?
            .terrain_stages()?
            .surface;
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("before.bin"), surface.ids())?;
        surface.normalize_ocean_edge();
        fs::write(directory.join("terrain.bin"), surface.ids())?;
        fs::write(directory.join("height.bin"), surface.height())?;
        fs::write(directory.join("rgb.bin"), surface.rgb())?;
        let [a, b, c] = surface.rng_state;
        let [grass_a, grass_b, rock] = surface.detail_hits;
        println!("{a} {b} {c} {grass_a} {grass_b} {rock}");
        return Ok(());
    }

    if input == "--relief-content" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let mut surface = ClassicRelief::generate_finished(side, seed)?
            .terrain_stages()?
            .surface;
        let content = surface.finish_content();
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("objects.bin"), content.objects())?;
        fs::write(directory.join("flags.bin"), content.flags())?;
        fs::write(directory.join("resources.bin"), content.resources())?;
        fs::write(
            directory.join("rgb.bin"),
            surface.rgb_with_content(&content),
        )?;
        let [a, b, c] = content.rng_state;
        let stats = &content.counts;
        let [m50, m40, m30, m20, m10] = stats.mineral_cells;
        println!(
            "{a} {b} {c} {} {} {} {} {m50} {m40} {m30} {m20} {m10} {} {}",
            stats.fixed_attempts,
            stats.fixed_objects,
            stats.ranged_attempts,
            stats.ranged_objects,
            stats.fish_writes,
            stats.fish_cells
        );
        return Ok(());
    }

    if input == "--relief-starts" || input == "--relief-mirror" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let mirror = if input == "--relief-mirror" {
            MirrorMode::try_from(parse_number::<u8>(args.next())?)?
        } else {
            MirrorMode::None
        };
        let goods = parse_number(args.next())?;
        let spec = args.next().ok_or(USAGE)?;
        let slots = spec
            .to_str()
            .ok_or(USAGE)?
            .split('/')
            .map(|slot| {
                let (nation, kind) = slot.split_once(':').ok_or(USAGE)?;
                Ok(ClassicSlot {
                    nation: nation.parse()?,
                    kind: kind.parse()?,
                })
            })
            .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        let raw_area = args.next();
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let mut generated = None;
        let area = if let Some(path) = raw_area {
            StartArea::from_interleaved(side, &fs::read(path)?)?
        } else {
            let finished = ClassicRelief::generate_finished_with_mirror(side, seed, mirror)?;
            let mut terrain = finished.terrain_stages()?;
            let content = terrain.surface.finish_content();
            let area = terrain.surface.start_area(&content)?;
            generated = Some((finished.passes, terrain, content));
            area
        };
        let selection = select_classic_starts_with_mirror(area, seed, &slots, goods, mirror)?;
        let mirrored_diagnostics = input == "--relief-mirror" && generated.is_some();
        if let Some((passes, terrain, content)) = generated.filter(|_| mirrored_diagnostics) {
            fs::create_dir_all(&directory)?;
            let surface = terrain.surface;
            for (file, data) in [
                ("terrain.bin", surface.ids()),
                ("height.bin", surface.height()),
                ("variant.bin", surface.variants()),
                ("marker.bin", terrain.rivers.markers()),
                ("objects.bin", content.objects()),
                ("flags.bin", content.flags()),
                ("resources.bin", content.resources()),
            ] {
                fs::write(directory.join(file), data)?;
            }
            fs::write(
                directory.join("rgb.bin"),
                surface.rgb_with_content(&content),
            )?;
            let [a, b, c] = content.rng_state;
            let [grass_a, grass_b, rock] = surface.detail_hits;
            print!("{a} {b} {c} {passes} {grass_a} {grass_b} {rock}|");
        }
        let area = selection.simulated;
        fs::create_dir_all(&directory)?;
        let prefix = if mirrored_diagnostics { "sim_" } else { "" };
        for (file, data) in [
            ("claim.bin", area.claims()),
            ("height.bin", area.height()),
            ("objects.bin", area.objects()),
            ("access.bin", area.access()),
        ] {
            fs::write(directory.join(format!("{prefix}{file}")), data)?;
        }
        let [a, b, c] = selection.rng_state;
        let (starts, disabled) = format_slots(&selection.positions);
        println!("{starts}|{disabled}|{a} {b} {c}");
        return Ok(());
    }

    if input == "--relief-project-starts" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let mirror = MirrorMode::try_from(parse_number::<u8>(args.next())?)?;
        let algorithm = args.next().ok_or(USAGE)?;
        let players: usize = parse_number(args.next())?;
        if !(1..=20).contains(&players) {
            return Err(USAGE.into());
        }
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        let teams = args
            .next()
            .map(|value| {
                value
                    .to_str()
                    .ok_or(USAGE)?
                    .split('/')
                    .map(str::parse)
                    .collect::<Result<Vec<u8>, _>>()
                    .map_err(|_| USAGE)
            })
            .transpose()?;
        if teams
            .as_ref()
            .is_some_and(|teams| teams.len() != players || algorithm != "teams")
        {
            return Err(USAGE.into());
        }
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let mut surface = ClassicRelief::generate_finished_with_mirror(side, seed, mirror)?
            .terrain_stages()?
            .surface;
        let (content, selection) = match algorithm.to_str() {
            Some("fair") => surface.finish_content_with_fair_starts(seed, players)?,
            Some("auto" | "balanced") => {
                let content = surface.finish_content();
                let positions = surface.spacing_starts(&content, seed, players)?;
                (content, positions)
            }
            Some("teams") => {
                let content = surface.finish_content();
                let teams = teams.unwrap_or_else(|| vec![0; players]);
                let positions = surface.team_starts(&content, seed, &teams)?;
                (content, positions)
            }
            _ => return Err(USAGE.into()),
        };
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("objects.bin"), content.objects())?;
        fs::write(directory.join("resources.bin"), content.resources())?;
        let (starts, disabled) = format_slots(&selection.positions);
        let [a, b, c] = content.rng_state;
        if algorithm == "fair" {
            println!(
                "{starts}|{disabled}|{a} {b} {c}|{} {}",
                selection.valid_candidates, selection.scored_candidates
            );
        } else {
            println!(
                "{starts}|{disabled}|{a} {b} {c}|{}",
                selection.scored_candidates
            );
        }
        return Ok(());
    }

    if input == "--continental-relief" {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let layout = IslandGeometry::continental(side, seed)?;
        fs::create_dir_all(&directory)?;
        fs::write(directory.join("contour.bin"), layout.labels())?;
        return write_island_relief(&layout, &directory);
    }
    if [
        "--island-layout",
        "--island-starts",
        "--island-relief",
        "--island-terrain",
        "--island-content",
    ]
    .iter()
    .any(|&flag| input == flag)
    {
        let side = parse_number(args.next())?;
        let seed = parse_number(args.next())?;
        let kind = match args.next().as_deref().and_then(|arg| arg.to_str()) {
            Some("individual") => IslandKind::Individual,
            Some("individual-simplex") => IslandKind::IndividualSimplex,
            Some("teams") => IslandKind::Teams,
            _ => return Err(USAGE.into()),
        };
        let teams = args.next().ok_or(USAGE)?;
        let teams = teams
            .to_str()
            .ok_or(USAGE)?
            .split('/')
            .map(str::parse)
            .collect::<Result<Vec<u8>, _>>()?;
        if input == "--island-starts" {
            let area = fs::read(args.next().ok_or(USAGE)?)?;
            let labels = fs::read(args.next().ok_or(USAGE)?)?;
            if args.next().is_some() {
                return Err(USAGE.into());
            }
            let area = StartArea::from_interleaved(side, &area)?;
            let result =
                mapgen_edm::relief::select_island_starts(&area, &labels, &teams, kind, seed)?;
            let (starts, missing) = format_slots(&result.players.positions);
            let sizes = result
                .candidates_by_island
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            println!("{starts}|{missing}|{sizes}");
            return Ok(());
        }
        let directory = PathBuf::from(args.next().ok_or(USAGE)?);
        let nations = if input == "--island-content" {
            args.next()
                .map(|arg| {
                    arg.to_str()
                        .ok_or(USAGE)?
                        .split('/')
                        .map(str::parse)
                        .collect::<Result<Vec<u8>, _>>()
                        .map_err(|error| error.to_string())
                })
                .transpose()?
                .unwrap_or_else(|| vec![255; teams.len()])
        } else {
            Vec::new()
        };
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        let layout = IslandGeometry::generate(side, seed, kind, &teams)?;
        fs::create_dir_all(&directory)?;
        if input == "--island-content" {
            let terrain = IslandTerrain::generate(&layout)?;
            let result = terrain.finish_content(&nations)?;
            let bonus = result
                .bonus_reservation
                .iter()
                .copied()
                .map(u8::from)
                .collect::<Vec<_>>();
            for (name, data) in [
                ("bonus", bonus.as_slice()),
                ("terrain", result.area.terrain()),
                ("height", result.area.height()),
                ("objects", result.content.objects()),
                ("resources", result.content.resources()),
                ("flags", result.content.flags()),
                ("access", result.area.access()),
            ] {
                fs::write(directory.join(format!("{name}.bin")), data)?;
            }
            let (starts, _) = format_slots(&terrain.starts.players.positions);
            let swamps = result
                .swamp_cells_by_slot
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            let [a, b, c] = result.surface_rng;
            let [d, e, f] = result.content.rng_state;
            let checks: String = result
                .checks
                .iter()
                .map(|check| if check.passed { '1' } else { '0' })
                .collect();
            println!("{a} {b} {c}|{d} {e} {f}|{swamps}|{starts}|{checks}");
            return Ok(());
        }
        if input == "--island-terrain" {
            let result = IslandTerrain::generate(&layout)?;
            for (name, data) in [
                ("primary", result.primary.ids()),
                ("rivers", result.rivers.ids()),
                ("markers", result.rivers.markers()),
                ("variants", result.rivers.variants()),
                ("terrain", result.transitions.ids()),
            ] {
                fs::write(directory.join(format!("{name}.bin")), data)?;
            }
            let (starts, missing) = format_slots(&result.starts.players.positions);
            let domains = result
                .starts
                .candidates_by_island
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(" ");
            let [a, b, c] = result.rivers.rng_state;
            println!("{a} {b} {c}|{starts}|{missing}|{domains}");
            return Ok(());
        }
        if input == "--island-relief" {
            return write_island_relief(&layout, &directory);
        }
        fs::write(directory.join("labels.bin"), layout.labels())?;
        let centres = layout
            .centres
            .iter()
            .map(|(x, y)| format!("{x}:{y}"))
            .collect::<Vec<_>>()
            .join(" ");
        let slots = layout
            .player_labels
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let sizes = layout
            .contour_sizes
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(" ");
        let calibration = layout
            .calibration
            .iter()
            .map(|p| format!("{}:{}:{}", p.amplitude_percent, p.mountain, p.snow))
            .collect::<Vec<_>>()
            .join(" ");
        println!(
            "{}|{}|{centres}|{slots}|{sizes}|{calibration}",
            layout.channel, layout.layout_attempt
        );
        return Ok(());
    }

    let mut area_out = None;
    let mut rgb_out = None;
    while let Some(flag) = args.next() {
        let path = PathBuf::from(args.next().ok_or(USAGE)?);
        if flag == "--area-out" && area_out.is_none() {
            area_out = Some(path);
        } else if flag == "--rgb-out" && rgb_out.is_none() {
            rgb_out = Some(path);
        } else {
            return Err(USAGE.into());
        }
    }

    let map = Map::from_bytes(&fs::read(input)?)?;
    println!("Version: {}", map.version());
    println!("Size: {} x {}", map.side(), map.side());
    for (slot, (x, y)) in map.starts().iter().enumerate() {
        println!("Player {}: {x}, {y}", slot + 1);
    }

    if let Some(path) = area_out {
        fs::write(path, map.area())?;
    }
    if let Some(path) = rgb_out {
        fs::write(path, map.global_rgb())?;
    }
    Ok(())
}

fn format_slots(positions: &[Option<(u32, u32)>]) -> (String, String) {
    let starts = positions
        .iter()
        .enumerate()
        .filter_map(|(slot, &point)| point.map(|(x, y)| format!("{slot}:{x}:{y}")))
        .collect::<Vec<_>>()
        .join(" ");
    let disabled = positions
        .iter()
        .enumerate()
        .filter_map(|(slot, point)| point.is_none().then(|| slot.to_string()))
        .collect::<Vec<_>>()
        .join(" ");
    (starts, disabled)
}

fn parse_number<T: FromStr>(arg: Option<OsString>) -> Result<T, &'static str> {
    arg.and_then(|value| value.into_string().ok())
        .and_then(|value| value.parse().ok())
        .ok_or(USAGE)
}

fn report_relief_state(relief: &FinishedRelief) {
    let [a, b, c] = relief.rng_state;
    println!("{} {a} {b} {c}", relief.passes);
}

fn write_island_relief(
    layout: &IslandGeometry,
    directory: &std::path::Path,
) -> Result<(), Box<dyn Error>> {
    let relief = IslandRelief::generate(layout)?;
    for (name, data) in [
        ("labels", &relief.labels),
        ("raw", &relief.raw),
        ("coastal", &relief.coastal),
        ("relaxed", &relief.relaxed),
        ("height", &relief.height),
    ] {
        fs::write(directory.join(format!("{name}.bin")), data)?;
    }
    let format_counts = |counts: &[usize]| {
        counts
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("/")
    };
    println!(
        "{};{};{};{};{};{}",
        format_counts(&relief.lake_counts),
        format_counts(&relief.lake_cells),
        format_counts(&relief.attempts),
        relief.relaxation_passes,
        relief.detail_changed_cells,
        relief.detail_passes
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
