// SPDX-License-Identifier: MIT
//! The rules over the physics: balls, score, lamps and skill shot, saucer and multiball, spinner, kickback, combos,
//! nudge and tilt, ball saver, end of ball bonus, the plunger and the camera. Whatever happens that is worth showing
//! or hearing is put in [`Game::cues`].

use crate::physics::{vec2, Event, Happened, Vec2, World, FPS};
use crate::table::{SaucerRule, Table, TableId, BRICKS, BRICK_COLS, DRAIN_Y, HEIGHT, KEYS, LANE_X, ROLLOVERS, SHIELDS, SHIPS, STONES, TARGETS};

pub const BALLS: u32 = 3;
pub const VIEW_H: f32 = 170.0;
/// Catches in the saucer that start the multiball.
pub const LOCKS: u32 = 2;
/// Balls of a multiball.
pub const MULTI: u32 = 3;
/// How long a message stays.
pub const MESSAGE_FRAMES: u32 = 2 * FPS + FPS / 2;
/// Seconds of full charge of the plunger.
const CHARGE_SECS: f32 = 1.0;
/// Even a feeble strike sends the ball out of the lane.
pub const LAUNCH_MIN: f32 = 665.0;
const LAUNCH_MAX: f32 = 850.0;
/// A ball lost this soon after it reached the playfield is given back.
const SAVE_FRAMES: u32 = 8 * FPS;
const MULTIBALL_SAVE: u32 = 12 * FPS;
/// Major shots closer than this make a combo.
const COMBO_FRAMES: u32 = 5 * FPS;
const SKILL_FRAMES: u32 = 7 * FPS;
/// Jumps into the hyperspace that make the second act.
pub const JUMPS: u32 = 2;
/// The squadron comes back this long after its last ship is shot down; the shields after theirs, outside the last act.
const SHIPS_BACK: u32 = 3 * FPS;
const SHIELDS_BACK: u32 = 7 * FPS;
/// The hype that brings the encore.
pub const HYPE_FULL: u32 = 100;
/// The stones to light before the dragon wakes.
pub const STONES_ALL: usize = STONES.len();
/// The keys to light before the bar gives a jam session.
pub const KEYS_ALL: usize = KEYS;
/// A cleared wall is built again after this long.
const WALL_BACK: u32 = 2 * FPS;
/// What a nudge adds to the tilt meter, which empties by one a frame.
const NUDGE: u32 = 3 * FPS;
const TILT_AT: u32 = 2 * NUDGE + NUDGE / 2;

/// Follows the ball up and down, a little ahead of it, and never beyond the ends of the table.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub y: f32,
}

impl Camera {
    pub const MAX: f32 = HEIGHT - VIEW_H;

    fn glide(&mut self, ball_y: f32, ball_vy: f32, rate: f32) {
        let want = ball_y + (ball_vy * 0.14).clamp(-35.0, 55.0) - VIEW_H / 2.0;
        self.y += (want - self.y) * rate.min(1.0);
        self.y = self.y.clamp(0.0, Self::MAX);
    }

    pub fn follow(&mut self, ball_y: f32, ball_vy: f32, dt: f32) {
        self.glide(ball_y, ball_vy, dt * 9.0);
        // however fast it goes, the ball stays on the screen
        self.y = self.y.clamp(ball_y - VIEW_H + 22.0, ball_y - 24.0).clamp(0.0, Self::MAX);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Saved,
    /// With the bonus of the lost ball.
    Lost(u32),
    Multiplier,
    Jackpot,
    SuperJackpot,
    SkillShot,
    Lock(u32),
    Multiball,
    Kickback,
    Warning,
    Tilt,
    /// An act of the film begins, 1 to 3.
    Act(u8),
    CoreOpen,
    Docked,
    Finale,
    Victory,
    /// The wall is down: the bonus stage, towards this level.
    Level(u32),
    /// What the mystery slot gave.
    Prize(Prize),
    /// The whole keyboard is lit: the bar is waiting.
    ToTheBar,
    /// The jam session, a multiball.
    Jam,
    Solo,
    /// The bar turned the record the other way.
    Scratch,
    /// All the runes are lit.
    Wake,
    /// The dragon beaten: its hoard, a multiball.
    Hoard,
    /// The well lit a rune.
    Wish,
    /// The crowd is full of it: a multiball.
    Encore,
    /// The ball played in the follow spot.
    Spotlight,
}

/// The gifts of the mystery slot of the arcade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prize {
    Points(u32),
    Multiplier,
    Kickback,
    /// A row of the wall falls.
    Bomb,
}

const PRIZES: [Prize; 6] = [Prize::Points(2_000), Prize::Multiplier, Prize::Points(5_000), Prize::Bomb, Prize::Kickback, Prize::Points(10_000)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Flipper,
    Knock,
    Bumper(usize),
    Sling(usize),
    Target,
    Lamp,
    Spin,
    Saucer,
    Eject,
    Lock,
    Multiball,
    MultiballOver,
    Jackpot,
    SuperJackpot,
    Multiplier,
    SkillShot,
    Combo(u32),
    Kickback,
    Nudge,
    Warning,
    Tilt,
    Launch,
    Saved,
    Lost,
    Over,
    Ship,
    Shield,
    Core,
    Jump,
    Act,
    Brick,
    Warp,
    Prize,
    Level,
    Key(usize),
    Solo,
    Jam,
    Scratch,
    Stone(usize),
    Wake,
    Wound,
    Slain,
    Breath,
    Well,
    Speaker(usize),
    Thump,
    Spot,
    Encore,
    Backstage,
}

/// Something to show and to hear, where it happened on the table, and the points it brought (0 for none).
#[derive(Clone, Copy, Debug)]
pub struct Signal {
    pub cue: Cue,
    pub at: Vec2,
    pub points: u32,
}

/// What the player holds down during one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub plunger: bool,
    /// The plunger key went down since the last frame.
    pub plunger_pressed: bool,
    /// The nudge key went down since the last frame.
    pub nudge: bool,
}

/// The film told on Zero Odyssey: the squadron, the jump, the fortress, then the finale, a multiball against it. After
/// the finale the next episode starts over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Film {
    /// 1 to 3.
    pub act: u8,
    pub jumps: u32,
    pub finale: bool,
    /// Finales played.
    pub episodes: u32,
    /// Acts played to their end.
    pub acts: u32,
    ships_back: u32,
    shields_back: u32,
}

pub struct Game {
    pub film: Film,
    pub keys_lit: [bool; KEYS],
    pub stones_lit: [bool; STONES_ALL],
    /// Blows the waking dragon has taken, frames it still flashes from the last, and how many were beaten.
    pub wounds: u32,
    pub dragon_flash: u8,
    pub slain: u32,
    /// The hype of the crowd, frames since the last thump (counting down), the flash of each loudspeaker, the encores.
    pub hype: u32,
    pub thump: u8,
    pub speaker_flash: [u8; 2],
    pub encores: u32,
    /// The level of the arcade, from 1.
    pub level: u32,
    wall_back: u32,
    /// Which gift the slot shows next.
    prize: usize,
    pub world: World,
    pub camera: Camera,
    pub score: u32,
    /// The ball being played, from 1.
    pub ball: u32,
    pub multiplier: u32,
    pub lamps: [bool; 4],
    /// The lamp of the skill shot, until the first lamp is crossed or time is up.
    pub skill: Option<usize>,
    skill_left: u32,
    pub locks: u32,
    /// Balls waiting to come out of the saucer.
    pending: u32,
    spawn_in: u32,
    pub multiball: bool,
    save_left: u32,
    saver_armed: bool,
    combo: u32,
    combo_left: u32,
    /// Half turns per second of the spinner, and its angle in half turns.
    pub spin: f32,
    pub spin_angle: f32,
    tilt_meter: u32,
    pub tilted: bool,
    bonus: u32,
    pub over: bool,
    /// 0 to 1 while the plunger is drawn back.
    pub charge: f32,
    charging: bool,
    flipping: (bool, bool),
    pub frames: u32,
    /// Frames left of the flash of each bumper and slingshot.
    pub bumper_flash: [u8; 3],
    pub sling_flash: [u8; 2],
    pub core_flash: u8,
    pub shake: u8,
    pub message: Option<(Message, u32)>,
    pub cues: Vec<Signal>,
    events: Vec<Happened>,
}

impl Game {
    pub fn new() -> Game {
        Game::on(TableId::Neon)
    }

    pub fn on(table: TableId) -> Game {
        Game {
            film: Film { act: 1, ..Film::default() },
            keys_lit: [false; KEYS],
            stones_lit: [false; STONES_ALL],
            wounds: 0,
            dragon_flash: 0,
            slain: 0,
            hype: 0,
            thump: 0,
            speaker_flash: [0; 2],
            encores: 0,
            level: 1,
            wall_back: 0,
            prize: 0,
            world: World::new(Table::of(table)),
            camera: Camera { y: Camera::MAX },
            score: 0,
            ball: 1,
            multiplier: 1,
            lamps: [false; 4],
            skill: Some(1),
            skill_left: 0,
            locks: 0,
            pending: 0,
            spawn_in: 0,
            multiball: false,
            save_left: 0,
            saver_armed: true,
            combo: 0,
            combo_left: 0,
            spin: 0.0,
            spin_angle: 0.0,
            tilt_meter: 0,
            tilted: false,
            bonus: 0,
            over: false,
            charge: 0.0,
            charging: false,
            flipping: (false, false),
            frames: 0,
            bumper_flash: [0; 3],
            sling_flash: [0; 2],
            core_flash: 0,
            shake: 0,
            message: None,
            cues: Vec::new(),
            events: Vec::new(),
        }
    }

    /// A ball waits on the plunger.
    pub fn ready(&self) -> bool {
        !self.over && self.world.balls.iter().any(|b| b.pos.x > LANE_X && b.pos.y > 560.0 && b.vel.len() < 40.0)
    }

    pub fn saving(&self) -> bool {
        self.save_left > 0
    }

    fn cue(&mut self, cue: Cue, at: Vec2, points: u32) {
        self.cues.push(Signal { cue, at, points });
    }

    /// Scores `points` times the multiplier (nothing once tilted), and tells how many that made.
    fn add(&mut self, points: u32) -> u32 {
        let made = if self.tilted { 0 } else { points * self.multiplier };
        self.score = self.score.saturating_add(made);
        made
    }

    fn award(&mut self, cue: Cue, at: Vec2, points: u32) {
        let made = self.add(points);
        self.cue(cue, at, made);
    }

    fn say(&mut self, m: Message) {
        self.message = Some((m, MESSAGE_FRAMES));
    }

    /// A major shot: one soon after another is worth more each time.
    fn shot(&mut self, at: Vec2) {
        self.combo = if self.combo_left > 0 { self.combo + 1 } else { 1 };
        self.combo_left = COMBO_FRAMES;
        if self.combo >= 2 && !self.tilted {
            let combo = self.combo.min(8);
            self.award(Cue::Combo(combo), at, 1_000 * combo);
        }
    }

    /// Lights the letter `i`; the four together raise the multiplier.
    fn light(&mut self, i: usize, at: Vec2) {
        self.lamps[i] = true;
        if self.lamps == [true; 4] && !self.tilted {
            self.lamps = [false; 4];
            self.multiplier = (self.multiplier + 1).min(5);
            self.say(Message::Multiplier);
            self.award(Cue::Multiplier, at, 2_000);
            self.shot(at);
        }
    }

    /// The spinner and the saucer each light the first dark letter.
    fn light_next(&mut self, at: Vec2) {
        if let Some(i) = self.lamps.iter().position(|lit| !lit).filter(|_| !self.tilted) {
            self.cue(Cue::Lamp, vec2(ROLLOVERS[i].0, ROLLOVERS[i].1), 0);
            self.light(i, at);
        }
    }

    /// The crowd likes it; when it has had enough it calls for an encore.
    fn cheer(&mut self, by: u32, at: Vec2) {
        if self.multiball || self.tilted {
            return;
        }
        self.hype += by;
        if self.hype >= HYPE_FULL {
            self.hype = 0;
            self.encores += 1;
            self.award(Cue::Encore, at, 10_000 * self.encores);
            self.start_multiball();
            self.say(Message::Encore);
        }
    }

    /// Blows it takes to beat the next dragon.
    pub fn dragon_needs(&self) -> u32 {
        (3 + self.slain).min(6)
    }

    /// Lights the rune of stone `i`; the last one wakes the dragon.
    fn light_stone(&mut self, i: usize, at: Vec2) {
        self.stones_lit[i] = true;
        self.bonus += 2;
        if self.stones_lit == [true; STONES_ALL] {
            self.stones_lit = [false; STONES_ALL];
            (self.world.awake, self.wounds) = (Some(0.0), 0);
            self.say(Message::Wake);
            self.award(Cue::Wake, at, 5_000);
        }
    }

    pub fn start_multiball(&mut self) {
        let hole = vec2(self.world.table.saucer.x, self.world.table.saucer.y);
        self.multiball = true;
        self.locks = 0;
        self.pending += MULTI - 1;
        self.spawn_in = 40;
        self.save_left = MULTIBALL_SAVE;
        self.say(Message::Multiball);
        self.award(Cue::Multiball, hole, 5_000);
    }

    fn handle(&mut self, e: Event, at: Vec2) {
        // on the stage the usual shots please the crowd too
        if self.world.table.gig {
            match e {
                Event::Bumper(i) if self.bumper_flash[i] == 0 => self.cheer(2, at),
                Event::Target(_) => self.cheer(3, at),
                Event::Spinner(_) if self.spin < 2.0 => self.cheer(2, at),
                _ => {}
            }
        }
        match e {
            Event::Knock(_) => self.cue(Cue::Knock, at, 0),
            Event::Bumper(i) => {
                if self.bumper_flash[i] == 0 {
                    self.award(Cue::Bumper(i), at, 100);
                    self.shake = self.shake.max(4);
                    self.bonus += 1;
                }
                self.bumper_flash[i] = 8;
            }
            Event::Sling(i) => {
                if self.sling_flash[i] == 0 {
                    self.award(Cue::Sling(i), at, 50);
                }
                self.sling_flash[i] = 8;
            }
            Event::Target(i) => {
                self.award(Cue::Target, at, 500);
                self.bonus += 3;
                // the left bank down arms the kickback again
                if i < 3 && self.world.targets_down[..3] == [true; 3] && !self.world.kickback {
                    self.world.kickback = true;
                    self.say(Message::Kickback);
                }
                if self.world.targets_down == [true; TARGETS] {
                    self.world.targets_down = [false; TARGETS];
                    self.say(Message::Jackpot);
                    self.award(Cue::Jackpot, at, 10_000);
                }
            }
            Event::Rollover(i) => {
                if let Some(skill) = self.skill.take() {
                    if skill == i {
                        self.say(Message::SkillShot);
                        self.award(Cue::SkillShot, at, 5_000);
                    }
                }
                self.award(Cue::Lamp, at, 250);
                self.light(i, at);
            }
            Event::Spinner(speed) => {
                // a new pass, not the same one still turning
                if self.spin < 2.0 {
                    self.shot(at);
                    self.light_next(at);
                }
                self.spin = (self.spin + speed / 28.0).min(30.0);
            }
            Event::Stone(i) => {
                if self.multiball {
                    self.award(Cue::Stone(i), at, 1_000);
                } else if self.world.awake.is_some() || self.stones_lit[i] || self.tilted {
                    self.award(Cue::Stone(i), at, 100);
                } else {
                    self.award(Cue::Stone(i), at, 500);
                    self.light_stone(i, at);
                }
            }
            Event::Dragon => {
                if self.dragon_flash > 0 {
                    return;
                }
                self.dragon_flash = 20;
                self.shake = self.shake.max(7);
                self.shot(at);
                if self.tilted {
                    return;
                }
                self.wounds += 1;
                self.bonus += 8;
                self.award(Cue::Wound, at, 3_000);
                if self.wounds >= self.dragon_needs() {
                    self.slain += 1;
                    (self.world.awake, self.wounds) = (None, 0);
                    self.award(Cue::Slain, at, 20_000 * self.slain);
                    self.start_multiball();
                    self.say(Message::Hoard);
                }
            }
            Event::Breath => self.cue(Cue::Breath, at, 0),
            Event::Speaker(i) => {
                if self.speaker_flash[i] == 0 {
                    let points = if self.multiball { 1_500 } else { 200 };
                    self.award(Cue::Speaker(i), at, points);
                    self.shake = self.shake.max(5);
                    self.bonus += 2;
                    self.cheer(5, at);
                }
                self.speaker_flash[i] = 10;
            }
            Event::Thump => {
                self.thump = 18;
                self.cue(Cue::Thump, at, 0);
            }
            Event::Spot => {
                let points = if self.multiball { 2_000 } else { 750 };
                self.say(Message::Spotlight);
                self.award(Cue::Spot, at, points);
                self.cheer(8, at);
            }
            Event::Key(i) => {
                if self.multiball {
                    self.award(Cue::Key(i), at, 1_000);
                } else if self.keys_lit[i] || self.tilted {
                    self.award(Cue::Key(i), at, 50);
                } else {
                    self.keys_lit[i] = true;
                    self.bonus += 2;
                    self.award(Cue::Key(i), at, 300);
                    if self.keys_lit == [true; KEYS] {
                        self.say(Message::ToTheBar);
                    }
                }
            }
            Event::Solo => {
                self.say(Message::Solo);
                self.bonus += 3;
                self.shot(at);
                self.award(Cue::Solo, at, 1_500);
            }
            Event::Saucer => self.caught(at),
            Event::Eject => {
                self.shake = self.shake.max(6);
                self.cue(Cue::Eject, at, 0);
            }
            Event::Kickback => {
                self.shake = 10;
                self.cue(Cue::Kickback, at, 0);
            }
            Event::Ship(_) => {
                self.award(Cue::Ship, at, 750);
                self.bonus += 4;
                if self.world.ships_down == [true; SHIPS] {
                    self.film.ships_back = SHIPS_BACK;
                    if self.film.act == 1 && !self.film.finale && !self.tilted {
                        self.next_act(at);
                    }
                }
            }
            Event::Brick(_, broken) => {
                let points = if broken { 150 } else { 50 } * self.level * if self.multiball { 2 } else { 1 };
                self.award(Cue::Brick, at, points);
                if broken {
                    self.bonus += 1;
                    self.wall_down(at);
                }
            }
            Event::Jump if self.world.table.id == TableId::Arcade => {
                self.award(Cue::Warp, at, 1_000);
                self.light_next(at);
                self.shot(at);
                self.bonus += 4;
            }
            Event::Jump => {
                self.award(Cue::Jump, at, 1_000);
                self.light_next(at);
                self.shot(at);
                self.bonus += 4;
                if self.film.act == 2 && !self.film.finale && !self.tilted {
                    self.film.jumps += 1;
                    if self.film.jumps >= JUMPS {
                        self.next_act(at);
                    }
                }
            }
            Event::Shield(_) => {
                self.award(Cue::Shield, at, 750);
                self.bonus += 4;
                if self.world.shields_down == [true; SHIELDS] {
                    self.say(Message::CoreOpen);
                    // in the last act they stay down until the reactor is hit
                    self.film.shields_back = if self.film.act == 3 && !self.film.finale { 0 } else { SHIELDS_BACK };
                }
            }
            Event::Core => {
                if self.core_flash == 0 {
                    if self.film.finale {
                        self.say(Message::SuperJackpot);
                        self.shake = 10;
                        self.award(Cue::SuperJackpot, at, 25_000);
                    } else if self.film.act == 3 && self.world.shields_down == [true; SHIELDS] && !self.tilted {
                        self.film.acts += 1;
                        self.film.finale = true;
                        self.world.shields_down = [false; SHIELDS];
                        self.shake = 14;
                        self.award(Cue::Jackpot, at, 15_000);
                        self.start_multiball();
                        self.say(Message::Finale);
                    } else {
                        self.award(Cue::Core, at, 200);
                    }
                }
                self.core_flash = 20;
            }
        }
    }

    /// The hole has caught a ball: each table has its rule.
    fn caught(&mut self, at: Vec2) {
        match self.world.table.rule {
            SaucerRule::Lock => {
                self.light_next(at);
                self.shot(at);
                self.bonus += 5;
                if self.multiball {
                    self.say(Message::SuperJackpot);
                    self.shake = 10;
                    self.award(Cue::SuperJackpot, at, 25_000);
                } else if !self.tilted {
                    self.award(Cue::Saucer, at, 1_000);
                    self.locks += 1;
                    if self.locks >= LOCKS {
                        self.start_multiball();
                    } else {
                        self.say(Message::Lock(self.locks));
                        self.cue(Cue::Lock, at, 0);
                    }
                }
            }
            SaucerRule::Dock => {
                self.light_next(at);
                self.shot(at);
                self.bonus += 5;
                // docking mends the ship: the kickback is armed again
                if !self.tilted {
                    self.say(if self.world.kickback { Message::Docked } else { Message::Kickback });
                    self.world.kickback = true;
                    self.award(Cue::Saucer, at, 1_500);
                }
            }
            SaucerRule::Slot => {
                self.light_next(at);
                self.shot(at);
                self.bonus += 5;
                if !self.tilted {
                    self.open_slot(at);
                }
            }
            SaucerRule::Bar => {
                self.light_next(at);
                self.shot(at);
                self.bonus += 5;
                if !self.tilted && !self.multiball && self.keys_lit == [true; KEYS] {
                    // the whole keyboard is lit: the band sits down at the bar and plays
                    self.keys_lit = [false; KEYS];
                    self.award(Cue::Jam, at, 10_000);
                    self.start_multiball();
                    self.say(Message::Jam);
                } else if !self.tilted {
                    // a round at the bar, and the record turns the other way
                    self.world.record_way = -self.world.record_way;
                    self.say(Message::Scratch);
                    self.award(Cue::Scratch, at, 2_000);
                }
            }
            SaucerRule::Well => {
                self.shot(at);
                self.bonus += 5;
                self.light_next(at);
                if !self.tilted {
                    self.award(Cue::Well, at, 2_000);
                    // a wish: one more rune
                    let dark = self.stones_lit.iter().position(|lit| !lit);
                    if let Some(i) = dark.filter(|_| !self.multiball && self.world.awake.is_none()) {
                        self.say(Message::Wish);
                        self.light_stone(i, at);
                    } else if !self.world.kickback {
                        self.world.kickback = true;
                        self.say(Message::Kickback);
                    }
                }
            }
            SaucerRule::Backstage => {
                self.shot(at);
                self.bonus += 5;
                self.light_next(at);
                if !self.tilted {
                    self.award(Cue::Backstage, at, if self.multiball { 10_000 } else { 2_000 });
                    self.cheer(14, at);
                }
            }
        }
    }

    /// The slot gives one of its gifts in turn, starting where the time puts it.
    fn open_slot(&mut self, at: Vec2) {
        self.prize = (self.prize + 1 + (self.frames / 97) as usize % 2) % PRIZES.len();
        let prize = PRIZES[self.prize];
        self.say(Message::Prize(prize));
        let points = match prize {
            Prize::Points(p) => p,
            _ => 500,
        };
        self.award(Cue::Prize, at, points);
        match prize {
            Prize::Points(_) => {}
            Prize::Multiplier => self.multiplier = (self.multiplier + 1).min(5),
            Prize::Kickback => self.world.kickback = true,
            Prize::Bomb => {
                // the lowest row that still stands
                if let Some(row) = self.world.bricks.chunks_mut(BRICK_COLS).rfind(|r| r.iter().any(|b| *b > 0)) {
                    row.fill(0);
                    self.shake = 12;
                    self.wall_down(at);
                }
            }
        }
    }

    /// If no brick is left: the next level, through a bonus stage with three balls.
    fn wall_down(&mut self, at: Vec2) {
        if self.world.bricks != [0; BRICKS] || self.wall_back > 0 {
            return;
        }
        self.wall_back = WALL_BACK;
        self.level += 1;
        self.award(Cue::Level, at, 10_000 * (self.level - 1));
        if !self.multiball && !self.tilted {
            self.start_multiball();
        }
        self.say(Message::Level(self.level));
    }

    /// The wall comes back, tougher from the top as the levels go.
    fn build_wall(&mut self) {
        if self.wall_back > 0 {
            self.wall_back -= 1;
            if self.wall_back == 0 {
                let tough = (self.level - 1).min(3) as usize;
                self.world.bricks = std::array::from_fn(|i| if i / BRICK_COLS < tough { 2 } else { 1 });
            }
        }
    }

    fn next_act(&mut self, at: Vec2) {
        self.film.acts += 1;
        self.film.act += 1;
        self.film.jumps = 0;
        if self.film.act == 3 {
            self.world.shields_down = [false; SHIELDS];
        }
        self.say(Message::Act(self.film.act));
        self.award(Cue::Act, at, 5_000 * (self.film.episodes + 1));
    }

    /// What comes back by itself, and the end of the finale.
    fn roll_film(&mut self) {
        if self.film.ships_back > 0 {
            self.film.ships_back -= 1;
            if self.film.ships_back == 0 {
                self.world.ships_down = [false; SHIPS];
            }
        }
        if self.film.shields_back > 0 {
            self.film.shields_back -= 1;
            if self.film.shields_back == 0 {
                self.world.shields_down = [false; SHIELDS];
            }
        }
        if self.film.finale && !self.multiball && !self.over {
            self.film = Film { act: 1, episodes: self.film.episodes + 1, acts: self.film.acts, ships_back: self.film.ships_back, ..Film::default() };
            self.say(Message::Victory);
            let at = self.world.focus().pos;
            self.award(Cue::Act, at, 20_000);
        }
    }

    /// One frame of 1/60 s. New [`Signal`]s are added to `cues`; the caller empties it.
    pub fn frame(&mut self, c: Controls) {
        self.frames = self.frames.wrapping_add(1);
        let (left, right) = (c.left && !self.over && !self.tilted, c.right && !self.over && !self.tilted);
        // each stroke of a flipper also moves the lit lamps one place its way
        if left && !self.flipping.0 {
            self.lamps.rotate_left(1);
            self.cue(Cue::Flipper, self.world.flippers[0].pivot, 0);
        }
        if right && !self.flipping.1 {
            self.lamps.rotate_right(1);
            self.cue(Cue::Flipper, self.world.flippers[1].pivot, 0);
        }
        self.flipping = (left, right);
        // a flipper obeys the key of the side it hangs on
        for f in &mut self.world.flippers {
            f.held = if f.side > 0.0 { left } else { right };
        }
        // the plunger: drawn back while held, from a fresh press only; let go, it strikes
        let ready = self.ready();
        if c.plunger_pressed && ready {
            self.charging = true;
        }
        if self.charging {
            if c.plunger {
                self.charge = (self.charge + 1.0 / (CHARGE_SECS * FPS as f32)).min(1.0);
            } else {
                if ready {
                    let v = LAUNCH_MIN + (LAUNCH_MAX - LAUNCH_MIN) * self.charge;
                    if let Some(b) = self.world.balls.iter_mut().find(|b| b.pos.x > LANE_X && b.pos.y > 560.0) {
                        b.vel = vec2(0.0, -v);
                        let at = b.pos;
                        self.cue(Cue::Launch, at, 0);
                    }
                    if self.skill.is_some() {
                        self.skill_left = SKILL_FRAMES;
                    }
                }
                self.charging = false;
                self.charge = 0.0;
            }
        }
        if c.nudge && !self.over && !self.tilted && !ready {
            self.tilt_meter += NUDGE;
            self.shake = 14;
            let way = if self.frames.is_multiple_of(2) { 75.0 } else { -75.0 };
            for b in self.world.balls.iter_mut().filter(|b| b.held == 0) {
                b.vel = b.vel + vec2(way, -95.0);
            }
            let at = self.world.focus().pos;
            if self.tilt_meter >= TILT_AT {
                (self.tilted, self.save_left) = (true, 0);
                self.world.kickback = false;
                self.say(Message::Tilt);
                self.cue(Cue::Tilt, at, 0);
            } else if self.tilt_meter > NUDGE {
                self.say(Message::Warning);
                self.cue(Cue::Warning, at, 0);
            } else {
                self.cue(Cue::Nudge, at, 0);
            }
        }

        let mut events = std::mem::take(&mut self.events);
        if !self.over {
            self.world.frame(&mut events);
        }
        for (e, at) in events.drain(..) {
            self.handle(e, at);
        }
        self.events = events;

        // the spinner slows down, and pays at each half turn
        if self.spin > 0.0 {
            let before = self.spin_angle.floor();
            self.spin_angle += self.spin / FPS as f32;
            if self.spin_angle.floor() > before {
                let t = &self.world.table;
                let at = vec2((t.spinner_x.0 + t.spinner_x.1) / 2.0, t.spinner_y);
                self.award(Cue::Spin, at, 30);
            }
            self.spin *= 0.976;
            if self.spin < 0.8 {
                (self.spin, self.spin_angle) = (0.0, self.spin_angle.round());
            }
        }
        // the balls the multiball still owes come out one by one
        if self.pending > 0 {
            self.spawn_in = self.spawn_in.saturating_sub(1);
            if self.spawn_in == 0 {
                let ball = self.world.ejected(self.pending);
                self.world.balls.push(ball);
                self.pending -= 1;
                self.spawn_in = 36;
                self.cue(Cue::Eject, ball.pos, 0);
            }
        }

        // the saver starts when the first ball leaves the lane
        if self.saver_armed && self.world.balls.iter().any(|b| b.pos.x < LANE_X - 10.0) {
            self.saver_armed = false;
            self.save_left = self.save_left.max(SAVE_FRAMES);
        }
        self.save_left = self.save_left.saturating_sub(1);
        if !self.over {
            self.drain();
        }
        self.unstick(c);
        self.roll_film();
        self.build_wall();
        self.core_flash = self.core_flash.saturating_sub(1);

        self.dragon_flash = self.dragon_flash.saturating_sub(1);
        self.thump = self.thump.saturating_sub(1);
        for f in &mut self.speaker_flash {
            *f = f.saturating_sub(1);
        }
        // a quiet moment cools the crowd
        if self.world.table.gig && !self.multiball && !self.ready() && self.frames.is_multiple_of(80) {
            self.hype = self.hype.saturating_sub(1);
        }
        for f in self.bumper_flash.iter_mut().chain(&mut self.sling_flash) {
            *f = f.saturating_sub(1);
        }
        self.shake = self.shake.saturating_sub(1);
        self.combo_left = self.combo_left.saturating_sub(1);
        self.tilt_meter = self.tilt_meter.saturating_sub(1);
        if self.skill_left > 0 {
            self.skill_left -= 1;
            if self.skill_left == 0 {
                self.skill = None;
            }
        }
        self.message = self.message.and_then(|(m, n)| (n > 1).then(|| (m, n - 1)));
        let focus = self.world.focus();
        if self.multiball {
            // several balls: glide towards the lowest, without jumping from one to the other
            self.camera.glide(focus.pos.y, focus.vel.y, 4.0 / FPS as f32);
        } else {
            self.camera.follow(focus.pos.y, focus.vel.y, 1.0 / FPS as f32);
        }
    }

    /// A ball that found a place to sleep gets a push, unless the player is holding it on a flipper.
    fn unstick(&mut self, c: Controls) {
        let way = if self.frames.is_multiple_of(2) { 90.0 } else { -90.0 };
        // below this a held flipper of the bottom may be cradling it; around an upper one, within these
        let bottom = self.world.flippers[0].pivot.y - 48.0;
        let upper: Vec<(bool, Vec2, f32)> =
            self.world.flippers.iter().skip(2).map(|f| (if f.side > 0.0 { c.left } else { c.right }, f.pivot, f.len + 10.0)).collect();
        for b in &mut self.world.balls {
            let waiting = b.pos.x > LANE_X && b.pos.y > 560.0;
            let cradled =
                upper.iter().any(|&(up, pivot, reach)| up && (b.pos.x - pivot.x).abs() < reach && b.pos.y > pivot.y - 28.0 && b.pos.y < pivot.y + 32.0);
            let held = ((c.left || c.right) && b.pos.y > bottom) || cradled;
            b.still = if b.vel.len() < 8.0 && b.held == 0 && !waiting && !held { b.still + 1 } else { 0 };
            if b.still > 3 * FPS {
                (b.still, b.vel) = (0, vec2(way, -200.0));
                self.shake = 12;
            }
        }
    }

    fn drain(&mut self) {
        let before = self.world.balls.len();
        let Some(at) = self.world.balls.iter().find(|b| b.pos.y > DRAIN_Y).map(|b| vec2(b.pos.x, DRAIN_Y - 20.0)) else { return };
        self.world.balls.retain(|b| b.pos.y <= DRAIN_Y);
        let gone = (before - self.world.balls.len()) as u32;
        if self.multiball {
            if self.save_left > 0 {
                self.pending += gone;
                self.spawn_in = self.spawn_in.max(30);
                self.cue(Cue::Saved, at, 0);
                return;
            }
            if self.world.balls.len() as u32 + self.pending > 1 {
                self.cue(Cue::Lost, at, 0);
                return;
            }
            self.multiball = false;
            if !self.world.balls.is_empty() || self.pending > 0 {
                self.cue(Cue::MultiballOver, at, 0);
                return;
            }
        }
        if !self.world.balls.is_empty() || self.pending > 0 {
            return;
        }
        if self.save_left > 0 {
            self.save_left = 0;
            self.say(Message::Saved);
            self.cue(Cue::Saved, at, 0);
        } else {
            let bonus = self.add(self.bonus * 100);
            self.bonus = 0;
            if self.ball >= BALLS {
                self.over = true;
                self.message = None;
                self.cue(Cue::Over, at, bonus);
            } else {
                self.ball += 1;
                self.multiplier = 1;
                self.saver_armed = true;
                self.world.kickback = true;
                self.skill = Some((self.frames / 7) as usize % 4);
                self.say(Message::Lost(bonus));
                self.cue(Cue::Lost, at, bonus);
            }
        }
        (self.tilted, self.tilt_meter, self.combo_left, self.skill_left, self.spin) = (false, 0, 0, 0, 0.0);
        if !self.over {
            self.world.place_ball();
        }
        self.charging = false;
        self.charge = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::SAUCER;

    fn frames(g: &mut Game, n: u32, c: Controls) {
        for _ in 0..n {
            g.frame(c);
        }
    }

    fn lose_all(g: &mut Game) {
        for b in &mut g.world.balls {
            b.pos = vec2(150.0, DRAIN_Y + 5.0);
        }
        g.frame(Controls::default());
    }

    #[test]
    fn the_plunger_charges_while_held_and_strikes_on_release() {
        let mut g = Game::new();
        frames(&mut g, 10, Controls::default());
        assert!(g.ready());
        // a key already held (the one that started the game) does nothing
        frames(&mut g, 10, Controls { plunger: true, ..Default::default() });
        assert_eq!(g.charge, 0.0);
        g.frame(Controls { plunger: true, plunger_pressed: true, ..Default::default() });
        frames(&mut g, 90, Controls { plunger: true, ..Default::default() });
        assert_eq!(g.charge, 1.0);
        g.frame(Controls::default());
        assert!(g.world.balls[0].vel.y < -800.0, "{:?}", g.world.balls[0]);
        assert!(g.cues.iter().any(|s| s.cue == Cue::Launch));
    }

    #[test]
    fn a_ball_is_saved_once_then_lost_and_the_third_ends_the_game() {
        let mut g = Game::new();
        g.world.balls[0].pos = vec2(150.0, 300.0);
        g.frame(Controls::default());
        assert!(g.saving());
        for expected in [1, 2, 3] {
            lose_all(&mut g);
            assert_eq!(g.ball, expected);
            g.save_left = 0;
            g.saver_armed = false;
        }
        lose_all(&mut g);
        assert!(g.over);
    }

    #[test]
    fn two_catches_start_a_multiball_that_ends_with_one_ball_left() {
        let mut g = Game::new();
        g.saver_armed = false;
        for n in 1..=LOCKS {
            g.handle(Event::Saucer, vec2(SAUCER.x, SAUCER.y));
            assert_eq!(g.multiball, n == LOCKS);
        }
        g.world.balls[0].pos = vec2(150.0, 300.0);
        frames(&mut g, 90, Controls::default());
        assert_eq!(g.world.balls.len(), MULTI as usize);
        let before = g.score;
        g.handle(Event::Saucer, vec2(SAUCER.x, SAUCER.y));
        assert!(g.score >= before + 25_000);
        // saved while the multiball saver runs, then lost one by one
        g.world.balls[0].pos.y = DRAIN_Y + 5.0;
        g.frame(Controls::default());
        assert_eq!(g.world.balls.len() as u32 + g.pending, 3);
        frames(&mut g, 60, Controls::default());
        g.save_left = 0;
        for left in [2, 1] {
            g.world.balls[0].pos.y = DRAIN_Y + 5.0;
            g.frame(Controls::default());
            assert_eq!((g.world.balls.len(), g.ball), (left, 1));
        }
        assert!(!g.multiball);
        g.save_left = 0;
        lose_all(&mut g);
        assert_eq!((g.ball, g.world.balls.len()), (2, 1));
    }

    #[test]
    fn the_lamp_of_the_skill_shot_pays_once_and_flippers_move_the_lamps() {
        let mut g = Game::new();
        let skill = g.skill.unwrap();
        g.handle(Event::Rollover(skill), vec2(0.0, 0.0));
        assert!(g.score >= 5_250 && g.skill.is_none());
        let before = g.lamps;
        g.frame(Controls { left: true, ..Default::default() });
        g.frame(Controls { left: true, ..Default::default() });
        let mut once = before;
        once.rotate_left(1);
        assert_eq!(g.lamps, once);
    }

    #[test]
    fn the_saucer_and_the_spinner_each_light_a_letter() {
        let mut g = Game::new();
        g.handle(Event::Saucer, vec2(0.0, 0.0));
        g.handle(Event::Spinner(300.0), vec2(0.0, 0.0));
        g.handle(Event::Spinner(300.0), vec2(0.0, 0.0));
        assert_eq!(g.lamps, [true, true, false, false], "the same spin lights only once");
        g.spin = 0.0;
        g.handle(Event::Spinner(300.0), vec2(0.0, 0.0));
        g.spin = 0.0;
        g.handle(Event::Spinner(300.0), vec2(0.0, 0.0));
        assert_eq!((g.lamps, g.multiplier), ([false; 4], 2));
    }

    #[test]
    fn nudging_too_much_tilts_until_the_ball_is_lost() {
        let mut g = Game::new();
        g.world.balls[0].pos = vec2(150.0, 300.0);
        let nudge = Controls { nudge: true, left: true, ..Default::default() };
        g.frame(nudge);
        assert!(!g.tilted);
        g.frame(nudge);
        g.frame(nudge);
        assert!(g.tilted);
        let score = g.score;
        g.handle(Event::Target(0), vec2(0.0, 0.0));
        g.frame(nudge);
        assert!(!g.world.flippers[0].held && g.score == score);
        lose_all(&mut g);
        assert!(!g.tilted && g.ball == 2, "a tilted ball is not saved");
    }

    #[test]
    fn the_spinner_pays_as_it_slows_down() {
        let mut g = Game::new();
        g.handle(Event::Spinner(500.0), vec2(0.0, 0.0));
        frames(&mut g, 600, Controls::default());
        assert!(g.spin == 0.0 && g.score >= 300, "{}", g.score);
    }

    #[test]
    fn the_film_goes_from_the_squadron_to_the_jump_to_the_fortress_and_its_finale() {
        let mut g = Game::on(TableId::Odyssey);
        g.saver_armed = false;
        let at = vec2(100.0, 200.0);
        // a jump before its act counts for nothing in the story
        g.handle(Event::Jump, at);
        assert_eq!((g.film.act, g.film.jumps), (1, 0));
        g.world.ships_down = [true; SHIPS];
        g.handle(Event::Ship(2), at);
        assert_eq!((g.film.act, g.message.map(|m| m.0)), (2, Some(Message::Act(2))));
        g.world.balls[0].pos = vec2(150.0, 300.0);
        frames(&mut g, SHIPS_BACK, Controls::default());
        assert_eq!(g.world.ships_down, [false; SHIPS]);
        for _ in 0..JUMPS {
            g.handle(Event::Jump, at);
        }
        assert_eq!(g.film.act, 3);
        // the reactor behind raised shields is not the end
        g.core_flash = 0;
        g.handle(Event::Core, at);
        assert!(!g.film.finale);
        g.world.shields_down = [true; SHIELDS];
        g.handle(Event::Shield(0), at);
        g.core_flash = 0;
        g.handle(Event::Core, at);
        assert!(g.film.finale && g.multiball && g.world.shields_down == [false; SHIELDS]);
        let before = g.score;
        g.core_flash = 0;
        g.handle(Event::Core, at);
        assert!(g.score >= before + 25_000);
        // the balls of the finale run out: the next episode
        (g.multiball, g.pending) = (false, 0);
        g.world.balls = vec![crate::physics::Ball::new(vec2(150.0, 300.0), vec2(0.0, 0.0))];
        g.frame(Controls::default());
        assert_eq!((g.film.act, g.film.finale, g.film.episodes, g.film.acts), (1, false, 1, 3));
    }

    #[test]
    fn each_table_gives_its_upper_flippers_to_their_sides() {
        for (id, left) in [
            (TableId::Neon, vec![false]),
            (TableId::Odyssey, vec![true]),
            (TableId::Arcade, vec![false, true]),
            (TableId::Club, vec![true]),
            (TableId::Legends, vec![false]),
            (TableId::Stage, vec![false, true]),
        ] {
            let mut g = Game::on(id);
            g.frame(Controls { left: true, ..Default::default() });
            assert_eq!(g.world.flippers.iter().skip(2).map(|f| f.held).collect::<Vec<_>>(), left);
        }
    }

    #[test]
    fn the_whole_keyboard_then_the_bar_open_the_jam() {
        let mut g = Game::on(TableId::Club);
        let at = vec2(100.0, 348.0);
        for i in 0..KEYS {
            assert!(!g.multiball);
            g.handle(Event::Key(i), at);
            g.handle(Event::Key(0), at);
        }
        assert!(!g.multiball && g.keys_lit == [true; KEYS]);
        let way = g.world.record_way;
        g.handle(Event::Saucer, vec2(34.0, 208.0));
        assert!(g.multiball && g.keys_lit == [false; KEYS] && g.world.record_way == way);
        let before = g.score;
        g.handle(Event::Key(3), at);
        assert!(g.score >= before + 1_000);
        let way = g.world.record_way;
        g.handle(Event::Saucer, vec2(34.0, 208.0));
        assert_eq!(g.world.record_way, -way);
    }

    #[test]
    fn the_runes_wake_the_dragon_and_beating_it_opens_the_hoard() {
        let mut g = Game::on(TableId::Legends);
        let at = vec2(150.0, 270.0);
        for i in 0..STONES_ALL - 1 {
            g.handle(Event::Stone(i), at);
        }
        assert!(g.world.awake.is_none());
        // the well grants the last one
        g.handle(Event::Saucer, vec2(34.0, 208.0));
        assert!(g.world.awake.is_some() && !g.multiball);
        for n in 1..=3 {
            g.dragon_flash = 0;
            g.handle(Event::Dragon, at);
            g.handle(Event::Dragon, at); // the same blow
            assert_eq!(g.multiball, n == 3);
        }
        assert!(g.world.awake.is_none());
        assert_eq!((g.slain, g.dragon_needs()), (1, 4));
    }

    #[test]
    fn a_full_crowd_calls_for_an_encore() {
        let mut g = Game::on(TableId::Stage);
        let at = vec2(150.0, 250.0);
        for _ in 0..(HYPE_FULL - 1) / 8 {
            g.handle(Event::Spot, at);
        }
        assert!(!g.multiball && g.hype > 80);
        g.handle(Event::Saucer, at);
        assert!(g.multiball && g.hype == 0 && g.encores == 1);
        g.handle(Event::Spot, at);
        assert_eq!(g.hype, 0);
    }

    #[test]
    fn a_cleared_wall_opens_the_bonus_stage_and_comes_back_tougher() {
        let mut g = Game::on(TableId::Arcade);
        g.saver_armed = false;
        g.world.bricks = [0; BRICKS];
        g.handle(Event::Brick(0, true), vec2(100.0, 170.0));
        assert!(g.multiball && g.level == 2 && g.score >= 10_000);
        g.world.balls[0].pos = vec2(150.0, 420.0);
        frames(&mut g, 1, Controls::default());
        frames(&mut g, WALL_BACK, Controls::default());
        assert_eq!(g.world.bricks.iter().filter(|b| **b == 2).count(), BRICK_COLS);
        assert!(g.world.bricks.iter().all(|b| *b > 0));
    }

    #[test]
    fn the_slot_gives_all_its_gifts_and_its_bomb_takes_a_row() {
        let mut g = Game::on(TableId::Arcade);
        let mut seen = Vec::new();
        for _ in 0..40 {
            g.frames += 53;
            g.world.bricks = [1; BRICKS];
            g.world.kickback = false;
            g.handle(Event::Saucer, vec2(151.0, 286.0));
            let Some((Message::Prize(p), _)) = g.message else { panic!("{:?}", g.message) };
            if p == Prize::Bomb {
                assert_eq!(g.world.bricks.iter().filter(|b| **b == 0).count(), BRICK_COLS);
            }
            if !seen.contains(&p) {
                seen.push(p);
            }
        }
        assert_eq!(seen.len(), PRIZES.len());
    }

    #[test]
    fn the_camera_follows_the_ball_and_stops_at_the_ends() {
        let mut c = Camera { y: 200.0 };
        for _ in 0..300 {
            c.follow(20.0, 0.0, 1.0 / 60.0);
        }
        assert_eq!(c.y, 0.0);
        for _ in 0..300 {
            c.follow(590.0, 0.0, 1.0 / 60.0);
        }
        assert_eq!(c.y, Camera::MAX);
        for _ in 0..300 {
            c.follow(300.0, 0.0, 1.0 / 60.0);
        }
        assert!((c.y - 215.0).abs() < 0.5);
        // a fast ball is never off the screen
        let mut y = 560.0;
        c.y = Camera::MAX;
        while y > 30.0 {
            y -= 14.0;
            c.follow(y, -850.0, 1.0 / 60.0);
            assert!(y - c.y >= 0.0 && y - c.y <= VIEW_H, "{y} {}", c.y);
        }
    }
}
