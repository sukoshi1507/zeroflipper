// SPDX-License-Identifier: MIT
//! ZeroFlipper: a demoscene pinball for the M5Stack CardputerZero, drawn straight to the framebuffer.
//!
//!   zeroflipper [--stats] [--lang fr|en]
//!   zeroflipper --png OUT.png [--scene title|play|hit|lock|multiball|jackpot|kickback|orbit|tilt|pause|over] [--after FRAMES] [--at SECONDS] [--lang fr|en]
//!   zeroflipper --demo-wav OUT.wav | --sfx-wav OUT.wav | --music-wav OUT.wav [--genre 1..16] [--seed N] | --imu-log SECONDS | --bench
//!
//! The loop plays 60 frames a second, each of four physics steps. `--png` plays by itself for the given time and saves
//! the picture (no screen, no keyboard). `--stats` prints, every five seconds, the time a frame costs.

mod arcade;
mod audio;
mod chooser;
mod cjk;
mod club;
mod fb;
mod game;
mod gfx;
mod gh0st;
mod i18n;
mod imu;
mod input;
mod jukebox;
mod legends;
mod physics;
mod render;
mod sfx;
mod space;
mod stage;
mod synthwave;
mod table;
mod title;
mod tune;

use audio::Mixer;
use game::{Controls, Game, Signal};
use gfx::Font;
use gfx::{Frame, H, W};
use imu::{Listening, Sense, Sensor};
use input::{Action, Keys, LEFT, NUDGE, PLUNGER, RIGHT};
use jukebox::{Jukebox, FIRST_GENRE, GENRES, SYNTHWAVE};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use table::{TableId, TABLES};
use zerostack_cardputer3d::synth::RATE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Fr,
    En,
    Ja,
    Zh,
}

impl Lang {
    /// From a locale such as `fr_FR.UTF-8` or `zh_CN`. Japanese and Chinese need the font of the system.
    fn from_code(code: &str) -> Lang {
        let code = code.to_lowercase();
        match code.get(..2) {
            Some("en") => Lang::En,
            Some("ja") if cjk::available() => Lang::Ja,
            Some("zh") if cjk::available() => Lang::Zh,
            Some("ja" | "zh") => Lang::En,
            _ => Lang::Fr,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Zh => "zh",
        }
    }
    /// The one F2 goes to.
    fn next(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En if cjk::available() => Lang::Ja,
            Lang::Ja => Lang::Zh,
            _ => Lang::Fr,
        }
    }
    /// The text in this language, from its French and its English; the others are in [`i18n`].
    pub fn pick<'a>(self, fr: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Fr => fr,
            Lang::En => en,
            Lang::Ja => i18n::find(en).map_or(en, |t| t.0),
            Lang::Zh => i18n::find(en).map_or(en, |t| t.1),
        }
    }
    pub fn pick_owned(self, fr: &str, en: &str) -> String {
        self.pick(fr, en).to_owned()
    }
}

const FRAME: Duration = Duration::from_nanos(1_000_000_000 / physics::FPS as u64);
/// Without a key for this long, the title stops moving and a waiting ball pauses the game, to spare the battery.
const IDLE: Duration = Duration::from_secs(120);

/// What is to be heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Audio {
    All,
    Effects,
    Off,
}

impl Audio {
    fn from_code(code: &str) -> Audio {
        match code {
            "fx" => Audio::Effects,
            "off" => Audio::Off,
            _ => Audio::All,
        }
    }
    fn code(self) -> &'static str {
        match self {
            Audio::All => "all",
            Audio::Effects => "fx",
            Audio::Off => "off",
        }
    }
    fn next(self) -> Audio {
        match self {
            Audio::All => Audio::Effects,
            Audio::Effects => Audio::Off,
            Audio::Off => Audio::All,
        }
    }
}

struct App {
    lang: Lang,
    /// None on the title.
    game: Option<Game>,
    /// The title is shown over a game in progress (help).
    helping: bool,
    paused: bool,
    sound: Audio,
    /// The table chosen.
    table: TableId,
    /// The title shows the choice of the table.
    choosing: bool,
    /// The kind of music of the games of each table (see [`jukebox::GENRES`]).
    genres: [usize; TABLES.len()],
    /// Other pieces are wanted.
    fresh: bool,
    /// A line shown for a few seconds at the foot of the screen.
    toast: Option<(String, Instant)>,
    /// No flashes of the whole screen.
    calm: bool,
    /// The accelerometer, on the devices that have one, and how it is listened to.
    sensor: Option<Sensor>,
    sense: Sense,
    /// A knock on the device waits for the next step of the game.
    knocked: bool,
    quit: bool,
    /// The best score of each table.
    highs: [u32; TABLES.len()],
    title_since: Instant,
    home: Option<PathBuf>,
}

impl App {
    fn new(home: Option<PathBuf>, lang: Lang, now: Instant) -> App {
        let read = |p: &str| home.as_ref().and_then(|h| std::fs::read_to_string(h.join(p)).ok());
        let lang = read(".config/zeroflipper/lang").map_or(lang, |c| Lang::from_code(c.trim()));
        let highs = TABLES.map(|t| read(&score_file(t)).and_then(|s| s.trim().parse().ok()).unwrap_or(0));
        let table = read(".config/zeroflipper/table").map_or_else(TableId::default, |s| TableId::from_code(s.trim()));
        let sound = read(".config/zeroflipper/sound").map_or(Audio::All, |s| Audio::from_code(s.trim()));
        let calm = read(".config/zeroflipper/flashes").is_some_and(|s| s.trim() == "off");
        let genres = TABLES.map(|t| read(&genre_file(t)).and_then(|s| s.trim().parse().ok()).filter(|g| *g < GENRES).unwrap_or(FIRST_GENRE[t.index()]));
        let sense = read(".config/zeroflipper/imu").map_or_else(Sense::default, |s| Sense::from_code(s.trim()));
        App {
            sensor: None,
            sense,
            knocked: false,
            table,
            choosing: false,
            genres,
            fresh: false,
            toast: None,
            lang,
            game: None,
            helping: false,
            paused: false,
            sound,
            calm,
            quit: false,
            highs,
            title_since: now,
            home,
        }
    }

    fn keep(&self, path: &str, text: &str) {
        let Some(home) = &self.home else { return };
        let path = home.join(path);
        let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&path, text));
        if let Err(e) = written {
            eprintln!("zeroflipper: {}: {e}", path.display());
        }
    }

    fn record(&mut self) {
        let Some((score, table)) = self.game.as_ref().map(|g| (g.score, g.world.table.id)) else { return };
        if score > self.highs[table.index()] {
            self.highs[table.index()] = score;
            self.keep(&score_file(table), &score.to_string());
        }
    }

    /// The table in play, else the one chosen.
    fn current(&self) -> TableId {
        self.game.as_ref().map_or(self.table, |g| g.world.table.id)
    }

    fn genre(&self) -> usize {
        self.genres[self.current().index()]
    }

    fn high(&self) -> u32 {
        self.highs[self.current().index()]
    }

    /// The flipper keys on the title: the choice of the table opens, then turns.
    fn choose(&mut self, way: i32) {
        if self.choosing {
            self.table = self.table.turned(way);
            self.keep(".config/zeroflipper/table", self.table.code());
        }
        self.choosing = true;
    }

    fn tell(&mut self, line: String, now: Instant) {
        self.toast = Some((line, now));
    }

    fn on_title(&self) -> bool {
        self.game.is_none() || self.helping
    }

    fn act(&mut self, a: Action, now: Instant) {
        match a {
            Action::Sound => {
                self.sound = self.sound.next();
                self.keep(".config/zeroflipper/sound", self.sound.code());
            }
            Action::Genre => {
                let table = self.current();
                let genre = (self.genre() + 1) % GENRES;
                self.genres[table.index()] = genre;
                self.keep(&genre_file(table), &genre.to_string());
                self.tell(format!("{} : {}", self.lang.pick("MUSIQUE", "MUSIC"), jukebox::genre_name(table, genre).to_uppercase()), now);
            }
            Action::NewTune if self.genre() > 0 => {
                self.fresh = true;
                self.tell(self.lang.pick_owned("COMPOSITION D'UN MORCEAU...", "COMPOSING A PIECE..."), now);
            }
            Action::NewTune => self.tell(self.lang.pick_owned("G : CHOISIR UN GENRE", "G: PICK A GENRE"), now),
            Action::Sensor if self.sensor.is_some() => {
                self.sense = self.sense.next();
                self.keep(".config/zeroflipper/imu", self.sense.code());
                let level = match self.sense {
                    Sense::Low => self.lang.pick("PEU SENSIBLE", "FIRM"),
                    Sense::Medium => self.lang.pick("NORMAL", "NORMAL"),
                    Sense::High => self.lang.pick("TRÈS SENSIBLE", "LIGHT"),
                    Sense::Off => self.lang.pick("COUPÉ", "OFF"),
                };
                self.tell(format!("{} : {level}", self.lang.pick("COUPS RÉELS", "REAL KNOCKS")), now);
            }
            Action::Sensor => {}
            Action::Flashes => {
                self.calm = !self.calm;
                self.keep(".config/zeroflipper/flashes", if self.calm { "off" } else { "on" });
            }
            Action::Language => {
                self.lang = self.lang.next();
                self.keep(".config/zeroflipper/lang", self.lang.code());
            }
            Action::Help => {
                if self.helping {
                    self.helping = false;
                } else if self.game.is_some() {
                    (self.helping, self.paused, self.title_since) = (true, true, now);
                }
            }
            Action::Go if self.helping => self.helping = false,
            Action::Go if self.game.as_ref().is_none_or(|g| g.over) => {
                self.record();
                // the pieces heard in a game make room for others at the next
                self.fresh |= self.game.is_some();
                let table = self.current();
                (self.game, self.paused, self.choosing) = (Some(Game::on(table)), false, false);
            }
            Action::Go => self.paused = false,
            Action::Pause if !self.on_title() => self.paused = !self.paused,
            Action::Back if self.helping => self.helping = false,
            Action::Back if self.game.is_some() => {
                self.record();
                self.fresh = true;
                (self.game, self.paused, self.title_since) = (None, false, now);
            }
            Action::Back if self.choosing => (self.choosing, self.title_since) = (false, now),
            Action::Back => self.quit = true,
            Action::Pause | Action::Screenshot => {}
        }
    }

    /// One sixtieth of a second of play.
    fn step(&mut self, keys: &mut Keys, signals: &mut Vec<Signal>) {
        if self.game.is_none() {
            if keys.pressed(&LEFT) {
                self.choose(-1);
            } else if keys.pressed(&RIGHT) {
                self.choose(1);
            }
        }
        if self.on_title() || self.paused {
            keys.seen();
            self.knocked = false;
            return;
        }
        let Some(g) = self.game.as_mut() else { return };
        let was_over = g.over;
        g.frame(Controls {
            left: keys.down(&LEFT),
            right: keys.down(&RIGHT),
            plunger: keys.down(&PLUNGER),
            plunger_pressed: keys.pressed(&PLUNGER),
            nudge: keys.pressed(&NUDGE) || std::mem::take(&mut self.knocked),
        });
        signals.append(&mut g.cues);
        keys.seen();
        if g.over && !was_over {
            self.record();
        }
    }

    fn draw(&self, frame: &mut Frame, painter: &mut render::Painter, now: Instant) {
        let playing = self.game.as_ref().filter(|_| !self.helping);
        let choosing = self.choosing && self.game.is_none();
        // the pictures of a table are painted when it is first shown
        if (playing.is_some() || choosing) && painter.table != self.current() {
            *painter = render::Painter::new(&table::Table::of(self.current()));
        }
        let secs = now.duration_since(self.title_since).as_secs_f32();
        cjk::use_chinese(self.lang == Lang::Zh);
        match playing {
            Some(g) => {
                painter.calm = self.calm;
                painter.draw(frame, g, self.lang, self.high().max(g.score), self.paused)
            }
            None if choosing => {
                let music = jukebox::genre_name(self.table, self.genre());
                chooser::render(frame, secs, self.lang, self.table, painter.miniature(), self.high(), music)
            }
            None => title::render(frame, secs, self.lang, self.high(), self.sensor.is_some()),
        }
        if let Some((line, _)) = self.toast.as_ref().filter(|t| now.saturating_duration_since(t.1) < Duration::from_secs(3)) {
            let w = Font::Tiny.width(line) + 14;
            frame.veil(160 - w / 2, 139, w, 12, synthwave::NIGHT, 0.85);
            frame.rect(160 - w / 2, 139, w, 1, synthwave::CYAN);
            frame.rect(160 - w / 2, 150, w, 1, synthwave::MAGENTA);
            frame.centred(line, 160, 141, Font::Tiny, 0xffffff);
        }
    }
}

fn score_file(table: TableId) -> String {
    match table {
        TableId::Neon => ".local/share/zeroflipper/highscore".to_owned(),
        t => format!(".local/share/zeroflipper/highscore-{}", t.code()),
    }
}

fn genre_file(table: TableId) -> String {
    match table {
        TableId::Neon => ".config/zeroflipper/genre".to_owned(),
        t => format!(".config/zeroflipper/genre-{}", t.code()),
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn fail(msg: &str) -> ! {
    eprintln!("zeroflipper: {msg}");
    std::process::exit(1)
}

fn wav(pcm: &[i16]) -> Vec<u8> {
    let data = pcm.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    for v in [16u32, 0x0001_0001, RATE, RATE * 2, 0x0010_0002] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend(pcm.iter().flat_map(|s| s.to_le_bytes()));
    out
}

fn png(frame: &Frame, path: &Path) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), W as u32, H as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = frame.pixels().iter().flat_map(|&v| gfx::unpack(v).to_be_bytes()[1..].to_vec()).collect();
    encoder.write_header().and_then(|mut w| w.write_image_data(&data)).map_err(|e| e.to_string())
}

/// A simple player for the captures: it launches, and flips when a ball comes down on a flipper.
fn autopilot(g: &Game, n: u32) -> Controls {
    let coming =
        |x0: f32, x1: f32, y0: f32, y1: f32| g.world.balls.iter().any(|b| b.vel.y > 0.0 && b.pos.x > x0 && b.pos.x < x1 && b.pos.y > y0 && b.pos.y < y1);
    let upper = |side: f32| g.world.flippers.iter().skip(2).any(|f| f.side == side);
    Controls {
        left: coming(90.0, table::MIDDLE + 4.0, 522.0, 575.0) || upper(1.0) && coming(12.0, 54.0, 282.0, 322.0),
        right: coming(table::MIDDLE - 4.0, 212.0, 522.0, 575.0) || upper(-1.0) && coming(248.0, 290.0, 282.0, 322.0),
        plunger: g.ready() && n % 90 < 50,
        plunger_pressed: g.ready() && n.is_multiple_of(90),
        nudge: false,
    }
}

/// One frame of the automatic player, with its effects.
fn watch(g: &mut Game, painter: &mut render::Painter, n: u32) -> Vec<game::Cue> {
    g.frame(autopilot(g, n));
    let signals = std::mem::take(&mut g.cues);
    signals.iter().for_each(|s| painter.react(s, g));
    signals.iter().map(|s| s.cue).collect()
}

fn capture(args: &[String], out: &str, lang: Lang) {
    let now = Instant::now();
    let mut app = App::new(None, lang, now);
    let mut frame = Frame::new(W as i32, H as i32);
    let seconds: f32 = arg_value(args, "--at").and_then(|s| s.parse().ok()).unwrap_or(3.0);
    let scene = arg_value(args, "--scene").unwrap_or_else(|| "title".into());
    app.table = TableId::from_code(&arg_value(args, "--table").unwrap_or_default());
    if scene == "title" {
        title::render(&mut frame, seconds, app.lang, 123_450, args.iter().any(|a| a == "--sensor"));
    } else if scene == "choose" {
        let mut painter = render::Painter::new(&table::Table::of(app.table));
        let music = jukebox::genre_name(app.table, FIRST_GENRE[app.table.index()]);
        chooser::render(&mut frame, seconds, app.lang, app.table, painter.miniature(), 123_450, music);
    } else {
        let mut g = Game::on(app.table);
        let mut painter = render::Painter::new(&g.world.table);
        let end = (seconds * physics::FPS as f32) as u32;
        let delay: u32 = arg_value(args, "--after").and_then(|s| s.parse().ok()).unwrap_or(6);
        // the automatic player until `--at`; then, for the scenes of one event, a ball is sent at what makes it, and
        // the picture is taken `--after` frames later (`hit`: after the next bumper)
        for n in 0..end {
            watch(&mut g, &mut painter, n);
            painter.draw(&mut frame, &g, app.lang, 123_450, false);
        }
        let aim = |g: &mut Game, x: f32, y: f32, vx: f32, vy: f32| {
            g.world.balls = vec![physics::Ball::new(physics::vec2(x, y), physics::vec2(vx, vy))];
            g.camera.y = (y - 85.0).clamp(0.0, game::Camera::MAX);
        };
        match scene.as_str() {
            "lock" => aim(&mut g, table::SAUCER.x, table::SAUCER.y - 11.0, 0.0, 90.0),
            "jackpot" => {
                g.world.targets_down = [false, true, true, true, true, true];
                aim(&mut g, 30.0, 338.0, -300.0, 0.0);
            }
            "kickback" => aim(&mut g, table::OUTLANE_X, 540.0, 0.0, 150.0),
            "orbit" => aim(&mut g, 24.0, 345.0, 0.0, -420.0),
            "multiball" => g.start_multiball(),
            "ship" => {
                let ((x, y), _) = table::ship(1, g.world.secs);
                aim(&mut g, x, y + 20.0, 0.0, -420.0);
            }
            "shield" => {
                g.film.act = 3;
                g.world.ships_down = [true; 3];
                aim(&mut g, 151.0, 244.0, 0.0, -500.0);
            }
            "jump" => aim(&mut g, 278.0, 330.0, 0.0, -380.0),
            "brick" => aim(&mut g, 120.0, 232.0, 0.0, -430.0),
            "warp" => aim(&mut g, 62.0, 372.0, 0.0, -330.0),
            "slot" => aim(&mut g, table::MIDDLE, 274.0, 0.0, 120.0),
            "level" => {
                g.world.bricks = [0; table::BRICKS];
                g.world.bricks[17] = 1;
                let (x, y) = table::brick(17);
                aim(&mut g, x + 9.0, y + 24.0, 0.0, -430.0);
            }
            "record" => aim(&mut g, 120.0, 200.0, 20.0, 40.0),
            "bar" => {
                let s = g.world.table.saucer;
                aim(&mut g, s.x, s.y - 11.0, 0.0, 90.0);
            }
            "jam" => {
                g.keys_lit = [true; table::KEYS];
                let s = g.world.table.saucer;
                aim(&mut g, s.x, s.y - 11.0, 0.0, 90.0);
            }
            "stone" => aim(&mut g, table::MIDDLE, 300.0, 0.0, -260.0),
            "wake" => {
                g.stones_lit = [true; game::STONES_ALL];
                g.stones_lit[2] = false;
                aim(&mut g, table::MIDDLE, 300.0, 0.0, -260.0);
            }
            "dragon" => {
                g.world.awake = Some(0.0);
                aim(&mut g, table::MIDDLE, 178.0, 0.0, 220.0);
            }
            "fire" => {
                g.world.awake = Some(2.45);
                aim(&mut g, 66.0, 232.0, 0.0, -40.0);
            }
            "slain" => {
                g.world.awake = Some(0.0);
                g.wounds = 2;
                aim(&mut g, table::MIDDLE, 178.0, 0.0, 220.0);
            }
            "speaker" => aim(&mut g, 96.0, 284.0, 0.0, -300.0),
            "spot" => {
                let (x, y) = table::spot(0.5);
                aim(&mut g, x, y + 28.0, 0.0, -220.0);
            }
            "encore" => {
                g.hype = game::HYPE_FULL - 2;
                aim(&mut g, 96.0, 284.0, 0.0, -300.0);
            }
            "act" => {
                g.world.ships_down = [true, false, true];
                let ((x, y), _) = table::ship(1, g.world.secs);
                aim(&mut g, x, y + 20.0, 0.0, -420.0);
            }
            "finale" => {
                g.film.act = 3;
                g.world.shields_down = [true; 3];
                aim(&mut g, 151.0, 240.0, 0.0, -500.0);
            }
            "tilt" => {
                aim(&mut g, 150.0, 300.0, 0.0, 0.0);
                for _ in 0..3 {
                    g.frame(game::Controls { nudge: true, ..Default::default() });
                }
            }
            _ => {}
        }
        if scene == "multiball" || scene == "tilt" {
            let signals = std::mem::take(&mut g.cues);
            signals.iter().for_each(|s| painter.react(s, &g));
        }
        let mut since = None;
        let mut n = end;
        while !["play", "pause", "over"].contains(&scene.as_str()) && since.unwrap_or(0) < delay && n < end + 7200 {
            let cues = watch(&mut g, &mut painter, n);
            painter.draw(&mut frame, &g, app.lang, 123_450, false);
            let wanted = match scene.as_str() {
                "hit" => cues.iter().any(|c| matches!(c, game::Cue::Bumper(_))),
                "lock" => cues.contains(&game::Cue::Saucer),
                "jackpot" => cues.contains(&game::Cue::Jackpot),
                "kickback" => cues.contains(&game::Cue::Kickback),
                "ship" => cues.contains(&game::Cue::Ship),
                "shield" => cues.contains(&game::Cue::Shield),
                "jump" => cues.contains(&game::Cue::Jump),
                "act" => cues.contains(&game::Cue::Act),
                "speaker" => cues.contains(&game::Cue::Speaker(0)),
                "spot" => cues.contains(&game::Cue::Spot),
                "encore" => cues.contains(&game::Cue::Encore),
                "stone" => cues.contains(&game::Cue::Stone(2)),
                "wake" => cues.contains(&game::Cue::Wake),
                "dragon" => cues.contains(&game::Cue::Wound),
                "fire" => cues.contains(&game::Cue::Breath),
                "slain" => cues.contains(&game::Cue::Slain),
                "bar" => cues.contains(&game::Cue::Scratch),
                "jam" => cues.contains(&game::Cue::Jam),
                "brick" => cues.contains(&game::Cue::Brick),
                "warp" => cues.contains(&game::Cue::Warp),
                "slot" => cues.contains(&game::Cue::Prize),
                "level" => cues.contains(&game::Cue::Level),
                "finale" => cues.contains(&game::Cue::Multiball),
                _ => true,
            };
            since = since.map(|k: u32| k + 1).or(wanted.then_some(0));
            n += 1;
        }
        g.over |= scene == "over";
        app.paused = scene == "pause";
        if scene == "over" {
            for _ in 0..delay {
                g.frames += 1;
                painter.draw(&mut frame, &g, app.lang, 123_450, false);
            }
        }
        painter.draw(&mut frame, &g, app.lang, 123_450, app.paused);
    }
    png(&frame, Path::new(out)).unwrap_or_else(|e| fail(&e));
}

/// What the parts cost on this machine.
fn bench() {
    let at = Instant::now();
    sfx::pcm(game::Cue::Flipper);
    println!("effects in {:?}", at.elapsed());
    let at = Instant::now();
    let samples = tune::pcm().len();
    println!("tune: {samples} samples in {:?}", at.elapsed());
    let at = Instant::now();
    let (piece, bpm) = jukebox::compose(SYNTHWAVE, 1);
    println!("a piece of the engine ({bpm} bpm, {:.0} s) composed and played in {:?}", piece.len() as f32 / RATE as f32, at.elapsed());
    let mut frame = Frame::new(W as i32, H as i32);
    let mut g = Game::new();
    let at = Instant::now();
    let mut painter = render::Painter::new(&g.world.table);
    println!("board painted in {:?}", at.elapsed());
    let (mut sim, mut draw) = (Duration::ZERO, Duration::ZERO);
    const N: u32 = 3600;
    for n in 0..N {
        let at = Instant::now();
        watch(&mut g, &mut painter, n);
        sim += at.elapsed();
        let at = Instant::now();
        painter.draw(&mut frame, &g, Lang::En, 0, false);
        draw += at.elapsed();
    }
    println!("physics {:?}, table {:?} per frame (score {}, ball {})", sim / N, draw / N, g.score, g.ball);
    let at = Instant::now();
    for n in 0..300 {
        title::render(&mut frame, n as f32 / 30.0, Lang::En, 0, false);
    }
    println!("title {:?} per frame", at.elapsed() / 300);
    let at = Instant::now();
    let mut g = Game::on(TableId::Odyssey);
    let mut painter = render::Painter::new(&g.world.table);
    painter.miniature();
    println!("Zero Odyssey painted, and small, in {:?}", at.elapsed());
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Odyssey {:?} per frame (score {}, act {})", at.elapsed() / N, g.score, g.film.act);
    let at = Instant::now();
    println!("its overture: {} samples in {:?}", tune::overture().len(), at.elapsed());
    let mut g = Game::on(TableId::Arcade);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Arcade {:?} per frame (score {}, level {})", at.elapsed() / N, g.score, g.level);
    let mut g = Game::on(TableId::Club);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Club {:?} per frame (score {})", at.elapsed() / N, g.score);
    let mut g = Game::on(TableId::Legends);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Legends {:?} per frame (score {}, dragons {})", at.elapsed() / N, g.score, g.slain);
    let mut g = Game::on(TableId::Stage);
    let mut painter = render::Painter::new(&g.world.table);
    let at = Instant::now();
    for n in 0..N {
        watch(&mut g, &mut painter, n);
        painter.draw(&mut frame, &g, Lang::En, 0, false);
    }
    println!("Zero Stage {:?} per frame (score {}, encores {})", at.elapsed() / N, g.score, g.encores);
}

/// Prints the readings of the accelerometer for some seconds and marks the knocks: to find the thresholds and axes.
fn imu_log(seconds: f32) {
    let sensor = Sensor::find(Path::new(imu::DEVICES)).unwrap_or_else(|| fail("no accelerometer on this device"));
    let mut detector = imu::Detector::new(Sense::Medium.threshold().unwrap_or(6.0));
    let start = Instant::now();
    println!("ms,x,y,z,knock_x,knock_y,knock_z");
    while start.elapsed().as_secs_f32() < seconds && !gh0st::quit_requested() {
        let Some(a) = sensor.read() else { fail("the accelerometer stopped answering") };
        let knock = detector.feed(a, Instant::now()).map_or_else(|| ",,".to_owned(), |j| format!("{:.2},{:.2},{:.2}", j[0], j[1], j[2]));
        println!("{},{:.2},{:.2},{:.2},{knock}", start.elapsed().as_millis(), a[0], a[1], a[2]);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(seconds) = arg_value(&args, "--imu-log") {
        return imu_log(seconds.parse().unwrap_or(10.0));
    }
    if let Some(out) = arg_value(&args, "--demo-wav") {
        return std::fs::File::create(out).and_then(|mut f| f.write_all(&wav(tune::pcm()))).unwrap_or_else(|e| fail(&e.to_string()));
    }
    if let Some(out) = arg_value(&args, "--sfx-wav") {
        return std::fs::File::create(out).and_then(|mut f| f.write_all(&wav(&sfx::reel()))).unwrap_or_else(|e| fail(&e.to_string()));
    }
    if let Some(out) = arg_value(&args, "--music-wav") {
        let number = |name: &str, or: u64| arg_value(&args, name).and_then(|v| v.parse().ok()).unwrap_or(or);
        let (pcm, bpm) = jukebox::compose(number("--genre", SYNTHWAVE as u64) as usize, number("--seed", 1));
        println!("{bpm} bpm, {:.1} s", pcm.len() as f32 / RATE as f32);
        return std::fs::File::create(out).and_then(|mut f| f.write_all(&wav(&pcm))).unwrap_or_else(|e| fail(&e.to_string()));
    }
    let lang = Lang::from_code(&arg_value(&args, "--lang").or_else(|| std::env::var("LANG").ok()).unwrap_or_default());
    cjk::use_chinese(lang == Lang::Zh);
    if let Some(out) = arg_value(&args, "--png") {
        return capture(&args, &out, lang);
    }
    if args.iter().any(|a| a == "--bench") {
        return bench();
    }
    run(lang, args.iter().any(|a| a == "--stats"));
}

fn run(lang: Lang, stats: bool) {
    gh0st::catch_signals();
    // before anything that starts a program: the link's descriptor must not be inherited
    let mut shell = gh0st::Shell::new(Instant::now());
    let mut screen = fb::Framebuffer::open().unwrap_or_else(|e| fail(&e));
    let mut devices = input::discover();
    if devices.is_empty() {
        eprintln!("zeroflipper: no keyboard found in /dev/input");
    }
    // the tune is worked out aside, so that the first picture comes at once
    std::thread::spawn(|| {
        sfx::pcm(game::Cue::Flipper);
    });
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty()).map(PathBuf::from);
    let mut app = App::new(home, lang, Instant::now());
    app.sensor = Sensor::find(Path::new(imu::DEVICES));
    // only while a ball can be played
    let mut listening: Option<Listening> = None;
    let mut keys = Keys::default();
    let mut frame = Frame::new(W as i32, H as i32);
    let mut painter = render::Painter::new(&table::Table::of(app.table));
    let seed = std::time::UNIX_EPOCH.elapsed().map_or(1, |d| d.as_nanos() as u64);
    // the pieces are composed aside from now on
    let mut jukebox = Jukebox::new(app.table, app.genre(), seed);
    // None while silent; Some(None) if no player program could be started
    let mut mixer: Option<Option<Mixer>> = None;
    let mut signals = Vec::new();
    let (mut next, mut last_key) = (Instant::now(), Instant::now());
    let mut drawn_still = false;
    let (mut count, mut cost, mut since) = (0u32, Duration::ZERO, Instant::now());
    while !app.quit && !gh0st::quit_requested() {
        let now = Instant::now();
        match shell.follow(now, &mut devices, &mut keys, input::discover) {
            Some(gh0st::Change::Pause) => app.paused = app.game.is_some(),
            Some(gh0st::Change::Resume) => {
                screen.invalidate();
                (drawn_still, next, last_key) = (false, now, now);
            }
            None => {}
        }
        if !shell.behind && input::read(&mut devices, &mut keys) {
            if now.duration_since(last_key) >= IDLE && app.on_title() {
                app.title_since = now; // the title wakes from its start, with its music
                mixer = None;
            }
            (last_key, drawn_still) = (now, false);
        }
        for a in std::mem::take(&mut keys.actions) {
            if a == Action::Screenshot {
                if let Some(h) = &app.home {
                    let dir = h.join("Pictures/Screenshots");
                    let name = format!("zeroflipper_{}.png", std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_millis()));
                    if let Err(e) = std::fs::create_dir_all(&dir).map_err(|e| e.to_string()).and_then(|()| png(&frame, &dir.join(name))) {
                        eprintln!("zeroflipper: {e}");
                    }
                }
            } else {
                app.act(a, now);
            }
        }
        let idle = now.duration_since(last_key) >= IDLE;
        if idle && app.game.as_ref().is_some_and(|g| g.ready() || g.over) {
            app.paused = true;
        }
        // still: nothing on the screen moves until a key
        let still = shell.behind || (app.paused && !app.helping) || (idle && app.on_title());

        // while the table is being chosen nothing is composed for it yet
        if !app.choosing {
            jukebox.set(app.current(), app.genre());
        }
        if std::mem::take(&mut app.fresh) {
            jukebox.refresh();
        }
        if let Some(bpm) = jukebox.poll() {
            if !app.on_title() {
                app.tell(
                    format!(
                        "{} : {}, {bpm} BPM",
                        app.lang.pick("NOUVEAU MORCEAU", "NEW PIECE"),
                        jukebox::genre_name(app.current(), app.genre()).to_uppercase()
                    ),
                    now,
                );
            }
        }
        // the effects are mixed into the tune
        let music = app.sound == Audio::All;
        if app.sound == Audio::Off || still || (!music && app.on_title()) {
            mixer = None;
        } else if let Some(m) = mixer.get_or_insert_with(Mixer::start) {
            // the title plays "Neon Drain", whose bars its show follows; the choice of the table, the tune of the table
            let choosing = app.choosing && app.game.is_none();
            let title = app.on_title() && !choosing;
            let show = if choosing { Some(app.table) } else { title.then_some(TableId::Neon) };
            let wanted = jukebox.track(show, app.game.as_ref().is_some_and(|g| g.multiball)).filter(|_| music);
            // coming to the title, its tune takes the place the show has reached
            if let Some(t) = wanted.filter(|t| title && m.tune() != Some(t.id)) {
                t.at.store((now.duration_since(app.title_since).as_secs_f64() * f64::from(RATE)) as usize % t.pcm.len(), std::sync::atomic::Ordering::Relaxed);
            }
            m.turn_to(wanted);
        }
        let playing = !still && app.game.as_ref().is_some_and(|g| !g.over);
        shell.link.awake(!shell.behind && !idle && (playing || app.on_title()));
        if !playing || app.on_title() || listening.as_ref().is_some_and(|l| l.sense != app.sense) {
            listening = None;
        }
        if let Some(l) = listening.as_mut() {
            app.knocked |= l.knocked(now, keys.moved);
        } else if playing && !app.on_title() {
            listening = app.sensor.as_ref().and_then(|s| Listening::start(s, app.sense));
        }
        if listening.as_ref().is_some_and(Listening::lost) {
            (listening, app.sensor) = (None, None);
        }

        if still {
            if !shell.behind && !drawn_still {
                app.draw(&mut frame, &mut painter, now);
                screen.present(&frame);
                drawn_still = true;
            }
            keys.seen();
            gh0st::wait(&input::descriptors(&devices).chain(shell.link.fd()).collect::<Vec<_>>(), Duration::from_millis(500));
            next = Instant::now();
            continue;
        }
        drawn_still = false;
        // the game keeps real time: if drawing is slow, several steps are played for one picture
        let mut steps = 0;
        while next <= Instant::now() && steps < 4 {
            app.step(&mut keys, &mut signals);
            if let Some(g) = &app.game {
                for s in &signals {
                    painter.react(s, g);
                    if let Some(Some(m)) = &mixer {
                        m.play(s.cue);
                    }
                }
            }
            signals.clear();
            next += FRAME;
            steps += 1;
        }
        if steps == 4 {
            next = Instant::now() + FRAME;
        }
        if steps > 0 {
            let at = Instant::now();
            app.draw(&mut frame, &mut painter, at);
            screen.present(&frame);
            cost += at.elapsed();
            count += 1;
        }
        if stats && since.elapsed() >= Duration::from_secs(5) {
            eprintln!("zeroflipper: {:.1} pictures/s, {:?} to draw and copy one", count as f32 / since.elapsed().as_secs_f32(), cost / count.max(1));
            (count, cost, since) = (0, Duration::ZERO, Instant::now());
        }
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
    drop(listening);
    drop(mixer); // no player left behind
    app.record();
    // leave a black screen rather than the last picture
    screen.present(&Frame::new(W as i32, H as i32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_play_pause_help_and_back() {
        let now = Instant::now();
        let mut a = App::new(None, Lang::Fr, now);
        assert!(a.on_title());
        a.act(Action::Go, now);
        assert!(!a.on_title() && !a.paused);
        a.act(Action::Pause, now);
        assert!(a.paused);
        a.act(Action::Help, now);
        assert!(a.on_title());
        a.act(Action::Go, now);
        assert!(!a.on_title() && a.paused, "back from the help, the game waits");
        a.act(Action::Back, now);
        assert!(a.game.is_none() && !a.quit);
        a.act(Action::Back, now);
        assert!(a.quit);
    }

    #[test]
    fn the_best_score_and_the_language_are_kept_under_home() {
        let dir = std::env::temp_dir().join(format!("zeroflipper-test-{}", std::process::id()));
        let now = Instant::now();
        let mut a = App::new(Some(dir.clone()), Lang::Fr, now);
        a.act(Action::Language, now);
        a.act(Action::Sound, now);
        a.act(Action::Flashes, now);
        a.act(Action::Genre, now);
        a.act(Action::Go, now);
        a.game.as_mut().unwrap().score = 4200;
        a.act(Action::Back, now);
        let b = App::new(Some(dir.clone()), Lang::Fr, now);
        assert_eq!((b.high(), b.lang, b.sound, b.calm, b.genre()), (4200, Lang::En, Audio::Effects, true, SYNTHWAVE + 1));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn without_a_sensor_its_key_does_nothing_and_a_knock_nudges_once() {
        let now = Instant::now();
        let mut a = App::new(None, Lang::Fr, now);
        a.act(Action::Sensor, now);
        assert!(a.sense == Sense::Medium && a.toast.is_none());
        a.act(Action::Go, now);
        a.knocked = true;
        a.step(&mut Keys::default(), &mut Vec::new());
        assert!(!a.knocked);
    }

    /// The version is written in two files; they must agree.
    #[test]
    fn the_store_file_has_the_version_of_the_crate() {
        let store = include_str!("../app-builder.json");
        assert!(store.contains(&format!("\"version\": \"{}\"", env!("CARGO_PKG_VERSION"))));
    }

    #[test]
    fn the_automatic_player_scores_on_every_table() {
        for id in TABLES {
            let mut g = Game::on(id);
            for n in 0..60 * physics::FPS {
                g.frame(autopilot(&g, n));
                g.cues.clear();
            }
            assert!(g.score > 1000, "{id:?} {}", g.score);
        }
    }

    #[test]
    fn the_flippers_on_the_title_choose_a_table_which_keeps_its_own_score_and_music() {
        let dir = std::env::temp_dir().join(format!("zeroflipper-tables-{}", std::process::id()));
        let now = Instant::now();
        let mut a = App::new(Some(dir.clone()), Lang::Fr, now);
        let tap = |a: &mut App, code| {
            let mut k = Keys::default();
            k.event(code, 1);
            a.step(&mut k, &mut Vec::new());
        };
        tap(&mut a, evdev::KeyCode::KEY_M);
        assert!(a.choosing && a.table == TableId::Neon, "the first press only shows the choice");
        tap(&mut a, evdev::KeyCode::KEY_M);
        assert_eq!((a.table, a.genre()), (TableId::Odyssey, FIRST_GENRE[1]));
        let mut painter = render::Painter::new(&table::Table::neon());
        let mut frame = Frame::new(W as i32, H as i32);
        a.draw(&mut frame, &mut painter, now);
        assert_eq!(painter.table, TableId::Odyssey);
        a.act(Action::Back, now);
        assert!(!a.choosing && !a.quit);
        a.act(Action::Go, now);
        assert_eq!(a.game.as_ref().unwrap().world.table.id, TableId::Odyssey);
        a.game.as_mut().unwrap().score = 9000;
        a.act(Action::Back, now);
        let b = App::new(Some(dir.clone()), Lang::Fr, now);
        assert_eq!((b.table, b.highs), (TableId::Odyssey, [0, 9000, 0, 0, 0, 0]));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
