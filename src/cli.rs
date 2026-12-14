// SPDX-License-Identifier: MIT
//! The command line, read strictly: an unknown option, an option without its value or a value that means nothing is an
//! error. Otherwise a mistyped capture would start the game.

use crate::capture::SCENES;
use crate::jukebox::{GENRES, SYNTHWAVE};
use crate::table::{TableId, TABLES};
use std::path::PathBuf;

pub const USAGE: &str = "usage: zeroflipper [--stats] [--lang fr|en|ja|zh]
       zeroflipper --png OUT.png [--scene NAME] [--table neon|odyssey|arcade|club|legends|stage]
                   [--at SECONDS] [--after FRAMES] [--sensor] [--lang fr|en|ja|zh]
       zeroflipper --demo-wav OUT.wav | --sfx-wav OUT.wav | --music-wav OUT.wav [--genre 1..16] [--seed N]
       zeroflipper --imu-log SECONDS | --bench | --help
scenes: title choose play pause over hit lock multiball jackpot kickback orbit tilt ship shield jump act finale brick
        warp slot level record bar jam stone wake dragon fire slain speaker spot encore";

/// A picture to take.
#[derive(Debug, PartialEq)]
pub struct Shot {
    pub out: PathBuf,
    pub scene: &'static str,
    pub table: TableId,
    /// Seconds played by the automatic player first.
    pub at: f32,
    /// Frames between the event of the scene and the picture.
    pub after: u32,
    pub sensor: bool,
}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Play { stats: bool },
    Png(Shot),
    DemoWav(PathBuf),
    SfxWav(PathBuf),
    MusicWav { out: PathBuf, genre: usize, seed: u64 },
    ImuLog(f32),
    Bench,
    Help,
}

#[derive(Debug, PartialEq)]
pub struct Cli {
    pub lang: Option<String>,
    pub mode: Mode,
}

/// The options that say what to do; one at most.
const MODES: [&str; 7] = ["--png", "--demo-wav", "--sfx-wav", "--music-wav", "--imu-log", "--bench", "--help"];
/// The options that take no value.
const FLAGS: [&str; 4] = ["--stats", "--sensor", "--bench", "--help"];

/// The options that go with a mode (`""` to play).
fn allowed(mode: &str) -> &'static [&'static str] {
    match mode {
        "" => &["--stats", "--lang"],
        "--png" => &["--scene", "--table", "--at", "--after", "--sensor", "--lang"],
        "--music-wav" => &["--genre", "--seed"],
        "--bench" => &["--lang"],
        _ => &[],
    }
}

fn number<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
    value.parse().map_err(|_| format!("{name}: not a number: {value}"))
}

/// The arguments after the name of the program.
pub fn parse(args: &[String]) -> Result<Cli, String> {
    let mut given: Vec<(&str, &str)> = Vec::new();
    let mut rest = args.iter().map(|a| if a == "-h" { "--help" } else { a.as_str() });
    while let Some(name) = rest.next() {
        if !MODES.contains(&name) && !["--stats", "--lang", "--scene", "--table", "--at", "--after", "--sensor", "--genre", "--seed"].contains(&name) {
            return Err(format!("unknown option: {name}"));
        }
        if given.iter().any(|g| g.0 == name) {
            return Err(format!("{name} is given twice"));
        }
        let value = if FLAGS.contains(&name) { "" } else { rest.next().filter(|v| !v.starts_with("--")).ok_or_else(|| format!("{name} needs a value"))? };
        given.push((name, value));
    }
    let mut modes = given.iter().filter(|g| MODES.contains(&g.0));
    let (mode, value) = modes.next().copied().unwrap_or(("", ""));
    if let Some(other) = modes.next() {
        return Err(format!("{mode} and {} do not go together", other.0));
    }
    if let Some(stray) = given.iter().find(|g| g.0 != mode && !allowed(mode).contains(&g.0)) {
        return Err(format!("{} does not go with {}", stray.0, if mode.is_empty() { "playing" } else { mode }));
    }
    let get = |name: &str| given.iter().find(|g| g.0 == name).map(|g| g.1);
    let lang = get("--lang").map(str::to_owned);
    if let Some(l) = lang.as_deref().filter(|l| !["fr", "en", "ja", "zh"].contains(l)) {
        return Err(format!("--lang: fr, en, ja or zh, not {l}"));
    }
    let out = PathBuf::from(value);
    let mode = match mode {
        "--png" => {
            let scene = get("--scene").unwrap_or("title");
            let scene = SCENES.into_iter().find(|s| *s == scene).ok_or_else(|| format!("--scene: unknown scene: {scene}"))?;
            let table = match get("--table") {
                Some(code) => TABLES.into_iter().find(|t| t.code() == code).ok_or_else(|| format!("--table: unknown table: {code}"))?,
                None => TableId::default(),
            };
            let at = get("--at").map_or(Ok(3.0), |v| number::<f32>("--at", v))?;
            if !(0.0..=3600.0).contains(&at) {
                return Err("--at: from 0 to 3600 seconds".to_owned());
            }
            let after = get("--after").map_or(Ok(6), |v| number("--after", v))?;
            Mode::Png(Shot { out, scene, table, at, after, sensor: get("--sensor").is_some() })
        }
        "--demo-wav" => Mode::DemoWav(out),
        "--sfx-wav" => Mode::SfxWav(out),
        "--music-wav" => {
            let genre = get("--genre").map_or(Ok(SYNTHWAVE), |v| number("--genre", v))?;
            if !(1..GENRES).contains(&genre) {
                return Err(format!("--genre: from 1 to {}", GENRES - 1));
            }
            Mode::MusicWav { out, genre, seed: get("--seed").map_or(Ok(1), |v| number("--seed", v))? }
        }
        "--imu-log" => Mode::ImuLog(number("--imu-log", value)?),
        "--bench" => Mode::Bench,
        "--help" => Mode::Help,
        _ => Mode::Play { stats: get("--stats").is_some() },
    };
    Ok(Cli { lang, mode })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(line: &str) -> Result<Cli, String> {
        parse(&line.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }

    #[test]
    fn what_is_asked_is_read() {
        assert_eq!(read("").unwrap(), Cli { lang: None, mode: Mode::Play { stats: false } });
        assert_eq!(read("--lang ja --stats").unwrap(), Cli { lang: Some("ja".to_owned()), mode: Mode::Play { stats: true } });
        let shot = Shot { out: "a.png".into(), scene: "over", table: TableId::Club, at: 8.0, after: 6, sensor: false };
        assert_eq!(read("--scene over --png a.png --table club --at 8").unwrap().mode, Mode::Png(shot));
        assert_eq!(read("--music-wav a.wav --seed 3").unwrap().mode, Mode::MusicWav { out: "a.wav".into(), genre: SYNTHWAVE, seed: 3 });
        assert_eq!(read("-h").unwrap().mode, Mode::Help);
    }

    #[test]
    fn what_means_nothing_is_refused() {
        for line in [
            "--png",
            "--png --scene play",
            "--pgn a.png",
            "a.png",
            "--png a.png --scene typo",
            "--png a.png --table moon",
            "--png a.png --at soon",
            "--scene play",
            "--lang de",
            "--png a.png --bench",
            "--stats --stats",
            "--music-wav a.wav --genre 0",
            "--music-wav a.wav --genre 99",
            "--imu-log",
        ] {
            assert!(read(line).is_err(), "{line}");
        }
    }
}
