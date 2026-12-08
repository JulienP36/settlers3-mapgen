use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use mapgen_edm::Map;

const USAGE: &str = "Usage: mapgen-inspect FILE [--area-out PATH] [--rgb-out PATH]";

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let input = args.next().ok_or(USAGE)?;
    if input == "--help" || input == "-h" {
        println!("{USAGE}");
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

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
