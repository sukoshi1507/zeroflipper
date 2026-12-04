// SPDX-License-Identifier: MIT
//! The rules over the physics: balls, score, lamps and skill shot, saucer and multiball, spinner, kickback, combos,
//! nudge and tilt, ball saver, end of ball bonus, the plunger and the camera. Whatever happens that is worth showing
//! or hearing is put in [`Game::cues`].

use crate::physics::{vec2, Ball, Event, Happened, Vec2, World, FPS};
use crate::table::{Table, DRAIN_Y, HEIGHT, LANE_X, ROLLOVERS, SAUCER, TARGETS};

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
const LAUNCH_MIN: f32 = 650.0;
const LAUNCH_MAX: f32 = 850.0;
/// A ball lost this soon after it reached the playfield is given back.
const SAVE_FRAMES: u32 = 8 * FPS;
const MULTIBALL_SAVE: u32 = 12 * FPS;
/// Major shots closer than this make a combo.
const COMBO_FRAMES: u32 = 5 * FPS;
const SKILL_FRAMES: u32 = 7 * FPS;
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
}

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

pub struct Game {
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
    pub shake: u8,
    pub message: Option<(Message, u32)>,
    pub cues: Vec<Signal>,
    events: Vec<Happened>,
}

impl Game {
    pub fn new() -> Game {
        Game {
            world: World::new(Table::test()),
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

    pub fn start_multiball(&mut self) {
        let hole = vec2(SAUCER.x, SAUCER.y);
        self.multiball = true;
        self.locks = 0;
        self.pending += MULTI - 1;
        self.spawn_in = 40;
        self.save_left = MULTIBALL_SAVE;
        self.say(Message::Multiball);
        self.award(Cue::Multiball, hole, 5_000);
    }

    fn handle(&mut self, e: Event, at: Vec2) {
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
            Event::Saucer => {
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
            Event::Eject => {
                self.shake = self.shake.max(6);
                self.cue(Cue::Eject, at, 0);
            }
            Event::Kickback => {
                self.shake = 10;
                self.cue(Cue::Kickback, at, 0);
            }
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
        self.world.flippers[0].held = left;
        self.world.flippers[1].held = right;
        self.world.flippers[2].held = right;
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
                let at = vec2(24.0, crate::table::SPINNER_Y);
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
                let ball = Ball::ejected(self.pending);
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
        for b in &mut self.world.balls {
            let waiting = b.pos.x > LANE_X && b.pos.y > 560.0;
            let held = ((c.left || c.right) && b.pos.y > 500.0) || (c.right && b.pos.x > 240.0 && b.pos.y < 330.0);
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
