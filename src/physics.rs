// SPDX-License-Identifier: MIT
//! The balls, gravity, walls, bumpers, flippers, the saucer, the spinner, the kickback and what each table adds. The game runs at 60 frames a second and each frame is cut
//! into [`SUBSTEPS`] steps: at the top speed the ball then moves less than its radius per step, so it cannot cross a
//! wall, and a flipper cannot jump over it.

use crate::table::{
    brick, dragon, key, ship, spot, Kind, Table, BALL_R, BEAT, BREATH_REACH, BRICKS, BRICK_H, BRICK_W, DRAGON_R, KEYS, LANE_X, MIDDLE, OUTLANE_X, ROLLOVERS,
    SHIELDS, SHIPS, SHIP_R, SPEAKERS, SPOT_R, START, STONES, TARGETS, THUMP_REACH,
};

pub const FPS: u32 = 60;
pub const SUBSTEPS: u32 = 4;
pub const DT: f32 = 1.0 / (FPS * SUBSTEPS) as f32;
/// Table units per second squared, along the sloping table.
pub const GRAVITY: f32 = 520.0;
pub const MAX_SPEED: f32 = 850.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

pub const fn vec2(x: f32, y: f32) -> Vec2 {
    Vec2 { x, y }
}

impl std::ops::Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        vec2(self.x + o.x, self.y + o.y)
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        vec2(self.x - o.x, self.y - o.y)
    }
}

impl std::ops::Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        vec2(self.x * k, self.y * k)
    }
}

impl Vec2 {
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn len(self) -> f32 {
        self.x.hypot(self.y)
    }
}

/// Seconds the saucer keeps a ball.
const SAUCER_HOLD: f32 = 1.1;
/// Faster than this, the ball jumps over the saucer.
const SAUCER_CATCH: f32 = 520.0;
/// How fast the record takes a ball along. Weak enough that nothing can hang still on it against the slope.
const GRIP: f32 = 1.6;
/// Seconds on the record that make a solo.
const SOLO: f32 = 0.9;
/// The dragon breathes this long after waking, then at this interval, for so long.
const BREATH_FIRST: f32 = 2.5;
const BREATH_EVERY: f32 = 5.0;
const BREATH_LASTS: f32 = 0.9;
/// What a thump of the loudspeakers adds to the speed of a ball near one.
const THUMP: f32 = 190.0;
/// The push of its fire, downwards.
const BREATH_PUSH: f32 = 520.0;

#[derive(Clone, Copy, Debug)]
pub struct Ball {
    pub pos: Vec2,
    pub vel: Vec2,
    /// Steps left in the saucer; 0 when free.
    pub held: u32,
    /// Steps during which the saucer lets it pass.
    cool: u32,
    /// Frames it has hardly moved.
    pub still: u32,
    over_lamp: Option<usize>,
    over_key: Option<usize>,
    /// Steps spent on the record without leaving it.
    groove: u32,
    lit: bool,
}

impl Ball {
    pub fn new(pos: Vec2, vel: Vec2) -> Ball {
        Ball { pos, vel, held: 0, cool: 0, still: 0, over_lamp: None, over_key: None, groove: 0, lit: false }
    }

    pub fn waiting() -> Ball {
        Ball::new(vec2(START.0, START.1), STILL)
    }
}

pub const FLIPPER_BASE_R: f32 = 5.0;
pub const FLIPPER_TIP_R: f32 = 3.0;
const REST: f32 = 0.52;
const RAISED: f32 = -0.52;
/// Radians per second.
const SWING_UP: f32 = 20.0;
const SWING_DOWN: f32 = 13.0;

#[derive(Clone, Copy, Debug)]
pub struct Flipper {
    pub pivot: Vec2,
    /// 1 for a flipper pointing right, -1 for one pointing left.
    pub side: f32,
    pub len: f32,
    /// Below the horizontal when positive.
    pub angle: f32,
    /// Radians per second during the last step.
    pub omega: f32,
    pub held: bool,
}

impl Flipper {
    fn new(((x, y), side, len): ((f32, f32), f32, f32)) -> Flipper {
        Flipper { pivot: vec2(x, y), side, len, angle: REST, omega: 0.0, held: false }
    }

    pub fn tip(&self) -> Vec2 {
        self.pivot + vec2(self.side * self.angle.cos(), self.angle.sin()) * self.len
    }

    fn swing(&mut self, dt: f32) {
        let before = self.angle;
        self.angle = if self.held { (self.angle - SWING_UP * dt).max(RAISED) } else { (self.angle + SWING_DOWN * dt).min(REST) };
        self.omega = (self.angle - before) / dt;
    }

    /// The speed of the point of the flipper `k` of the way from the pivot to the tip.
    fn speed_at(&self, k: f32) -> Vec2 {
        vec2(-self.side * self.angle.sin(), self.angle.cos()) * (self.omega * k * self.len)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A hard knock on a wall, a post or another ball, with its closing speed.
    Knock(f32),
    Bumper(usize),
    Sling(usize),
    Target(usize),
    Rollover(usize),
    /// Through the spinner at this speed.
    Spinner(f32),
    Saucer,
    Eject,
    Kickback,
    /// A ship of the squadron shot down.
    Ship(usize),
    /// A shield plate broken.
    Shield(usize),
    /// The reactor behind the shields.
    Core,
    /// Into the hyperspace, or a pipe, and out again.
    Jump,
    /// A brick of the wall struck; `true` when that broke it.
    Brick(usize, bool),
    /// A piano key rolled over.
    Key(usize),
    /// A long ride on the record.
    Solo,
    /// A standing stone struck.
    Stone(usize),
    /// A blow to the dragon.
    Dragon,
    /// It starts breathing fire.
    Breath,
    /// A loudspeaker struck.
    Speaker(usize),
    /// The beat: both of them thump.
    Thump,
    /// The ball passes into the follow spot.
    Spot,
}

/// What happened, and where.
pub type Happened = (Event, Vec2);

pub struct World {
    pub table: Table,
    pub balls: Vec<Ball>,
    pub flippers: Vec<Flipper>,
    pub targets_down: [bool; TARGETS],
    /// The kickback in the left outlane is armed.
    pub kickback: bool,
    /// Seconds the table has been running: the ships and the shields move by it.
    pub secs: f32,
    pub ships_down: [bool; SHIPS],
    pub shields_down: [bool; SHIELDS],
    /// Blows each brick still takes; 0 for gone.
    pub bricks: [u8; BRICKS],
    /// 1 or -1: which way the record turns, and the angle it has reached.
    pub record_way: f32,
    pub record_angle: f32,
    /// Seconds since the dragon woke; `None` while it sleeps.
    pub awake: Option<f32>,
}

/// The nearest point of the segment `a`-`b` to `p`, and how far along the segment it is (0 to 1).
fn nearest(a: Vec2, b: Vec2, p: Vec2) -> (Vec2, f32) {
    let d = b - a;
    let k = ((p - a).dot(d) / d.dot(d).max(1e-6)).clamp(0.0, 1.0);
    (a + d * k, k)
}

/// What a surface does to the ball that touches it.
struct Surface {
    bounce: f32,
    /// Speed of the surface where the ball touches it.
    moving: Vec2,
}

/// Pushes the ball out of a round obstacle of radius `r` centred on `q`; returns the normal and the closing speed
/// (positive) when they touched.
fn collide(ball: &mut Ball, q: Vec2, r: f32, s: Surface) -> Option<(Vec2, f32)> {
    let away = ball.pos - q;
    let d = away.len();
    let reach = BALL_R + r;
    if d >= reach {
        return None;
    }
    let n = if d > 1e-4 { away * (1.0 / d) } else { vec2(0.0, -1.0) };
    ball.pos = ball.pos + n * (reach - d);
    let relative = ball.vel - s.moving;
    let vn = relative.dot(n);
    if vn >= 0.0 {
        return Some((n, 0.0));
    }
    // soft touches do not bounce: the ball rolls instead of chattering
    let e = if vn > -60.0 { 0.0 } else { s.bounce };
    let along = relative - n * vn;
    ball.vel = along * 0.999 - n * (vn * e) + s.moving;
    Some((n, -vn))
}

/// Two balls of the same weight that touch: they part and exchange their speed along the line between them.
fn clash(a: &mut Ball, b: &mut Ball) -> f32 {
    let away = b.pos - a.pos;
    let d = away.len();
    if d >= 2.0 * BALL_R || a.held > 0 || b.held > 0 {
        return 0.0;
    }
    let n = if d > 1e-4 { away * (1.0 / d) } else { vec2(1.0, 0.0) };
    let push = n * ((2.0 * BALL_R - d) / 2.0);
    a.pos = a.pos - push;
    b.pos = b.pos + push;
    let closing = (a.vel - b.vel).dot(n);
    if closing > 0.0 {
        let exchange = n * (closing * 0.96);
        a.vel = a.vel - exchange;
        b.vel = b.vel + exchange;
    }
    closing.max(0.0)
}

const STILL: Vec2 = vec2(0.0, 0.0);
const KNOCK: f32 = 230.0;

impl World {
    pub fn new(table: Table) -> World {
        let flippers = table.flippers.iter().copied().map(Flipper::new).collect();
        let bricks = [u8::from(table.wall); BRICKS];
        World {
            bricks,
            record_way: 1.0,
            record_angle: 0.0,
            awake: None,
            table,
            balls: vec![Ball::waiting()],
            flippers,
            targets_down: [false; TARGETS],
            kickback: true,
            secs: 0.0,
            ships_down: [false; SHIPS],
            shields_down: [false; SHIELDS],
        }
    }

    /// A ball coming out of the saucer; `way` 0, 1 or 2 changes its direction.
    pub fn ejected(&self, way: u32) -> Ball {
        let (x, y) = self.table.throws[way as usize % 3];
        let mut b = Ball::new(vec2(self.table.saucer.x, self.table.saucer.y), vec2(x, y));
        b.cool = FPS * SUBSTEPS * 3 / 4;
        b
    }

    /// The ball to watch: the lowest of the free ones.
    pub fn focus(&self) -> Ball {
        let free = self.balls.iter().filter(|b| b.held == 0).max_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        free.or(self.balls.first()).copied().unwrap_or_else(|| Ball::new(vec2(self.table.saucer.x, self.table.saucer.y), STILL))
    }

    pub fn place_ball(&mut self) {
        self.balls = vec![Ball::waiting()];
    }

    /// While the dragon breathes: how far its fire has come, 0 to 1.
    pub fn breath(&self) -> Option<f32> {
        let since = self.awake? - BREATH_FIRST;
        if since < 0.0 {
            return None;
        }
        let into = since % BREATH_EVERY;
        (into < BREATH_LASTS).then(|| (into / (BREATH_LASTS / 3.0)).min(1.0))
    }

    /// One frame of 1/60 s.
    pub fn frame(&mut self, events: &mut Vec<Happened>) {
        for _ in 0..SUBSTEPS {
            self.step(DT, events);
        }
    }

    fn step(&mut self, dt: f32, events: &mut Vec<Happened>) {
        self.secs += dt;
        if let Some(awake) = self.awake {
            let breathing = self.breath().is_some();
            self.awake = Some(awake + dt);
            if !breathing && self.breath().is_some() {
                let ((x, y), _) = dragon(awake);
                events.push((Event::Breath, vec2(x, y)));
            }
        }
        if let Some(r) = self.table.record {
            self.record_angle = (self.record_angle + r.turn * self.record_way * dt).rem_euclid(std::f32::consts::TAU * 100.0);
        }
        if self.table.gig && (self.secs / BEAT) as u32 != ((self.secs - dt) / BEAT) as u32 {
            events.push((Event::Thump, vec2(MIDDLE, SPEAKERS[0].y)));
            for ball in self.balls.iter_mut().filter(|b| b.held == 0) {
                for s in SPEAKERS {
                    let away = ball.pos - vec2(s.x, s.y);
                    let far = away.len();
                    if far < THUMP_REACH && far > 1.0 {
                        ball.vel = ball.vel + away * (THUMP / far);
                    }
                }
            }
        }
        for f in &mut self.flippers {
            f.swing(dt);
        }
        for i in 0..self.balls.len() {
            let mut ball = self.balls[i];
            self.step_ball(&mut ball, dt, events);
            self.balls[i] = ball;
        }
        for i in 1..self.balls.len() {
            let (before, after) = self.balls.split_at_mut(i);
            for a in before {
                let hit = clash(a, &mut after[0]);
                if hit > KNOCK {
                    events.push((Event::Knock(hit), a.pos));
                }
            }
        }
    }

    fn step_ball(&mut self, ball: &mut Ball, dt: f32, events: &mut Vec<Happened>) {
        if ball.held > 0 {
            ball.held -= 1;
            (ball.pos, ball.vel) = (vec2(self.table.saucer.x, self.table.saucer.y), STILL);
            if ball.held == 0 {
                *ball = self.ejected(0);
                events.push((Event::Eject, ball.pos));
            }
            return;
        }
        ball.cool = ball.cool.saturating_sub(1);
        let before = ball.pos;
        ball.vel.y += GRAVITY * dt;
        if let Some(r) = self.table.record {
            let from = ball.pos - vec2(r.x, r.y);
            if from.len() < r.r {
                let wax = vec2(-from.y, from.x) * (r.turn * self.record_way);
                ball.vel = ball.vel + (wax - ball.vel) * (GRIP * dt);
                ball.groove += 1;
                if ball.groove == (SOLO / dt) as u32 {
                    events.push((Event::Solo, ball.pos));
                }
            } else {
                ball.groove = 0;
            }
        }
        if let (Some(awake), Some(strength)) = (self.awake, self.breath()) {
            let ((x, y), _) = dragon(awake);
            let down = ball.pos.y - y;
            if down > 0.0 && down < BREATH_REACH * strength && (ball.pos.x - x).abs() < 8.0 + down * 0.3 {
                ball.vel.y += BREATH_PUSH * dt;
            }
        }
        // the beam of the bay draws the ball in, and slows it so that it does not just swing round
        let away = vec2(self.table.saucer.x, self.table.saucer.y) - ball.pos;
        let far = away.len();
        if ball.cool == 0 && far < self.table.pull && far > 1.0 && ball.pos.x < LANE_X {
            ball.vel = ball.vel * (1.0 - 2.5 * dt) + away * (1900.0 * (1.0 - far / self.table.pull) * dt / far);
        }
        let speed = ball.vel.len();
        if speed > MAX_SPEED {
            ball.vel = ball.vel * (MAX_SPEED / speed);
        }
        ball.pos = ball.pos + ball.vel * dt;

        for seg in &self.table.segments {
            let (a, b) = (vec2(seg.a.0, seg.a.1), vec2(seg.b.0, seg.b.1));
            match seg.kind {
                Kind::Target(i) if self.targets_down[i] => continue,
                Kind::Gate => {
                    // the side above the gate is the only solid one
                    let d = b - a;
                    let up = vec2(d.y, -d.x) * (1.0 / d.len());
                    if (ball.pos - a).dot(up) <= 0.0 || ball.vel.dot(up) >= 0.0 {
                        continue;
                    }
                }
                _ => {}
            }
            let (q, _) = nearest(a, b, ball.pos);
            // radius 1 though the tubes are drawn 3 wide: the ball may lap the glow by a pixel; the tables are tuned so
            let Some((n, hit)) = collide(ball, q, 1.0, Surface { bounce: 0.45, moving: STILL }) else { continue };
            match seg.kind {
                Kind::Sling(i) if hit > 45.0 => {
                    ball.vel = ball.vel + n * 260.0;
                    events.push((Event::Sling(i), q));
                }
                Kind::Target(i) if hit > 20.0 => {
                    self.targets_down[i] = true;
                    events.push((Event::Target(i), q));
                }
                Kind::Wall if hit > KNOCK => events.push((Event::Knock(hit), q)),
                _ => {}
            }
        }
        for p in self.table.posts {
            if let Some((_, hit)) = collide(ball, vec2(p.x, p.y), p.r, Surface { bounce: 0.6, moving: STILL }) {
                if hit > KNOCK / 2.0 {
                    events.push((Event::Knock(hit), vec2(p.x, p.y)));
                }
            }
        }
        for (i, b) in self.table.bumpers.iter().enumerate() {
            if let Some((n, _)) = collide(ball, vec2(b.x, b.y), b.r, Surface { bounce: 0.6, moving: STILL }) {
                // a pop bumper throws the ball out, whatever its speed was
                let out = ball.vel.dot(n);
                ball.vel = ball.vel + n * (330.0 - out).max(0.0);
                events.push((Event::Bumper(i), vec2(b.x, b.y)));
            }
        }
        if let Some(fort) = self.table.fortress {
            let centre = vec2(fort.core.x, fort.core.y);
            for i in 0..SHIELDS {
                if self.shields_down[i] {
                    continue;
                }
                for w in fort.plate(i, self.secs).windows(2) {
                    let (q, _) = nearest(vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1), ball.pos);
                    let arm = q - centre;
                    let moving = vec2(-arm.y, arm.x) * fort.turn;
                    if collide(ball, q, 1.0, Surface { bounce: 0.55, moving }).is_some_and(|h| h.1 > 110.0) {
                        self.shields_down[i] = true;
                        events.push((Event::Shield(i), q));
                        break;
                    }
                }
            }
            if let Some((n, _)) = collide(ball, centre, fort.core.r, Surface { bounce: 0.6, moving: STILL }) {
                let out = ball.vel.dot(n);
                ball.vel = ball.vel + n * (260.0 - out).max(0.0);
                events.push((Event::Core, centre));
            }
        }
        if self.table.squadron {
            for i in 0..SHIPS {
                if self.ships_down[i] {
                    continue;
                }
                let ((x, y), speed) = ship(i, self.secs);
                if collide(ball, vec2(x, y), SHIP_R, Surface { bounce: 0.6, moving: vec2(speed, 0.0) }).is_some_and(|h| h.1 > 40.0) {
                    self.ships_down[i] = true;
                    events.push((Event::Ship(i), vec2(x, y)));
                }
            }
        }
        if self.table.lair {
            for (i, s) in STONES.iter().enumerate() {
                if let Some((n, hit)) = collide(ball, vec2(s.x, s.y), s.r, Surface { bounce: 0.6, moving: STILL }) {
                    if hit > 30.0 {
                        ball.vel = ball.vel + n * 60.0;
                        events.push((Event::Stone(i), vec2(s.x, s.y)));
                    }
                }
            }
            if let Some(awake) = self.awake {
                let ((x, y), speed) = dragon(awake);
                if let Some((n, hit)) = collide(ball, vec2(x, y), DRAGON_R, Surface { bounce: 0.5, moving: vec2(speed, 0.0) }) {
                    if hit > 40.0 {
                        // it shakes the ball off
                        let out = ball.vel.dot(n);
                        ball.vel = ball.vel + n * (200.0 - out).max(0.0);
                        events.push((Event::Dragon, vec2(x, y)));
                    }
                }
            }
        }
        if self.table.gig {
            for (i, s) in SPEAKERS.iter().enumerate() {
                if let Some((n, hit)) = collide(ball, vec2(s.x, s.y), s.r, Surface { bounce: 0.6, moving: STILL }) {
                    if hit > 35.0 {
                        ball.vel = ball.vel + n * 110.0;
                        events.push((Event::Speaker(i), vec2(s.x, s.y)));
                    }
                }
            }
            let (x, y) = spot(self.secs);
            let inside = (ball.pos - vec2(x, y)).len() < SPOT_R;
            if inside && !ball.lit {
                events.push((Event::Spot, ball.pos));
            }
            ball.lit = inside;
        }
        if self.table.wall {
            for (i, left) in self.bricks.iter_mut().enumerate() {
                if *left == 0 {
                    continue;
                }
                let (x, y) = brick(i);
                let q = vec2(ball.pos.x.clamp(x, x + BRICK_W), ball.pos.y.clamp(y, y + BRICK_H));
                let Some((n, hit)) = collide(ball, q, 0.0, Surface { bounce: 0.5, moving: STILL }) else { continue };
                if hit > 25.0 {
                    // a brick pops the ball off: nothing comes to rest on the wall
                    ball.vel = ball.vel + n * 70.0;
                    *left -= 1;
                    events.push((Event::Brick(i, *left == 0), vec2(x + BRICK_W / 2.0, y + BRICK_H / 2.0)));
                    break;
                }
            }
        }
        for f in &self.flippers {
            let (q, k) = nearest(f.pivot, f.tip(), ball.pos);
            let r = FLIPPER_BASE_R + (FLIPPER_TIP_R - FLIPPER_BASE_R) * k;
            collide(ball, q, r, Surface { bounce: 0.28, moving: f.speed_at(k) });
        }

        let lamp = ROLLOVERS.iter().position(|&(x, y)| (ball.pos - vec2(x, y)).len() < 11.0);
        if let Some(i) = lamp.filter(|_| lamp != ball.over_lamp) {
            events.push((Event::Rollover(i), ball.pos));
        }
        ball.over_lamp = lamp;
        if self.table.keyboard {
            let under = (0..KEYS).find(|&i| {
                let (x, y) = key(i);
                (ball.pos.x - x).abs() < 10.0 && (ball.pos.y - y).abs() < 9.0
            });
            if let Some(i) = under.filter(|_| under != ball.over_key) {
                events.push((Event::Key(i), ball.pos));
            }
            ball.over_key = under;
        }
        let (line, span) = (self.table.spinner_y, self.table.spinner_x);
        if (before.y - line) * (ball.pos.y - line) < 0.0 && ball.pos.x > span.0 && ball.pos.x < span.1 {
            events.push((Event::Spinner(ball.vel.y.abs()), ball.pos));
        }
        for h in self.table.warps {
            let mouth = vec2(h.mouth.x, h.mouth.y);
            if ball.cool == 0 && (ball.pos - mouth).len() < h.mouth.r && (!h.rising || ball.vel.y < 0.0) {
                (ball.pos, ball.vel) = (vec2(h.exit.0, h.exit.1), vec2(h.velocity.0, h.velocity.1));
                (ball.cool, ball.over_lamp) = (FPS * SUBSTEPS / 2, None);
                events.push((Event::Jump, mouth));
                break;
            }
        }
        let hole = vec2(self.table.saucer.x, self.table.saucer.y);
        if ball.cool == 0 && (ball.pos - hole).len() < self.table.saucer.r && ball.vel.len() < SAUCER_CATCH {
            (ball.held, ball.pos, ball.vel) = ((SAUCER_HOLD / dt) as u32, hole, STILL);
            events.push((Event::Saucer, hole));
        }
        if self.kickback && ball.pos.x < OUTLANE_X + 10.0 && ball.pos.y > 548.0 && ball.pos.y < 580.0 && ball.vel.y > 0.0 {
            self.kickback = false;
            (ball.pos.x, ball.vel) = (OUTLANE_X, vec2(0.0, -MAX_SPEED));
            events.push((Event::Kickback, ball.pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::table::{brick, dragon, key, spot, TableId, BEAT, BRICK_W, DRAIN_Y, OUTLANE_X, SAUCER, SPEAKERS, SPINNER_Y, TABLES};

    fn world() -> World {
        World::new(Table::neon())
    }

    fn run(w: &mut World, secs: f32) -> Vec<Happened> {
        let mut e = Vec::new();
        for _ in 0..(secs * FPS as f32) as u32 {
            w.frame(&mut e);
        }
        e
    }

    #[test]
    fn four_substeps_keep_the_ball_slower_than_its_radius_per_step() {
        assert_eq!(SUBSTEPS, 4);
        let (travel, radius) = (MAX_SPEED * DT, BALL_R);
        assert!(travel < radius);
    }

    #[test]
    fn the_ball_rests_on_the_plunger() {
        let mut w = world();
        run(&mut w, 3.0);
        assert!((w.balls[0].pos.x - crate::table::START.0).abs() < 0.1, "{:?}", w.balls[0]);
        assert!(w.balls[0].vel.len() < 5.0 && w.balls[0].pos.y < crate::table::PLUNGER_Y);
    }

    #[test]
    fn a_strong_launch_enters_the_playfield_and_a_feeble_one_comes_back() {
        for speed in [800.0, MAX_SPEED] {
            let mut w = world();
            w.balls[0].vel = vec2(0.0, -speed);
            let mut out = false;
            for _ in 0..180 {
                w.frame(&mut Vec::new());
                out |= w.balls[0].pos.x < LANE_X - 20.0;
            }
            assert!(out, "{speed}");
        }
        let mut w = world();
        w.balls[0].vel = vec2(0.0, -400.0);
        run(&mut w, 4.0);
        assert!(w.balls[0].pos.x > LANE_X, "{:?}", w.balls[0]);
    }

    #[test]
    fn a_flipper_strikes_the_ball_up_the_table() {
        for (side, x) in [(0, 122.0), (1, 180.0)] {
            let mut w = world();
            w.balls[0] = Ball::new(vec2(x, 546.0), STILL);
            // it rolls on the resting flipper, then the player hits
            run(&mut w, 0.12);
            w.flippers[side].held = true;
            let mut highest = f32::MAX;
            for _ in 0..90 {
                w.frame(&mut Vec::new());
                highest = highest.min(w.balls[0].pos.y);
            }
            assert!(highest < 420.0, "side {side}: {highest}");
        }
    }

    #[test]
    fn a_ball_between_resting_flippers_drains() {
        let mut w = world();
        w.balls[0] = Ball::new(vec2(crate::table::MIDDLE, 520.0), STILL);
        run(&mut w, 2.0);
        assert!(w.balls[0].pos.y > DRAIN_Y);
    }

    #[test]
    fn the_saucer_catches_a_ball_and_throws_it_back() {
        let mut w = world();
        w.balls[0] = Ball::new(vec2(SAUCER.x, SAUCER.y - 12.0), vec2(0.0, 100.0));
        let e = run(&mut w, 0.3);
        assert!(e.iter().any(|h| h.0 == Event::Saucer) && w.balls[0].held > 0, "{e:?}");
        let e = run(&mut w, 1.5);
        assert!(e.iter().any(|h| h.0 == Event::Eject) && w.balls[0].held == 0);
        assert!((w.balls[0].pos - vec2(SAUCER.x, SAUCER.y)).len() > 30.0, "{:?}", w.balls[0]);
    }

    #[test]
    fn the_spinner_is_crossed_and_the_kickback_saves_once() {
        let mut w = world();
        w.balls[0] = Ball::new(vec2(24.0, SPINNER_Y + 8.0), vec2(0.0, -400.0));
        assert!(run(&mut w, 0.1).iter().any(|h| matches!(h.0, Event::Spinner(v) if v > 300.0)));
        w.balls[0] = Ball::new(vec2(OUTLANE_X, 540.0), vec2(0.0, 150.0));
        assert!(run(&mut w, 0.2).iter().any(|h| h.0 == Event::Kickback) && !w.kickback);
        assert!(w.balls[0].pos.y < 470.0, "{:?}", w.balls[0]);
        w.balls[0] = Ball::new(vec2(OUTLANE_X, 540.0), vec2(0.0, 150.0));
        run(&mut w, 1.0);
        assert!(w.balls[0].pos.y > DRAIN_Y, "{:?}", w.balls[0]);
    }

    #[test]
    fn the_funnel_brings_a_ball_to_the_upper_flipper_which_sends_it_left() {
        // fallen anywhere over the funnel, the ball reaches the flipper; struck in time, it crosses the table
        let mut crossed = 0;
        for x in [258.0, 266.0, 274.0, 282.0, 290.0] {
            let reaching = |w: &World| w.balls[0].pos.y > 288.0 && w.balls[0].pos.x > 250.0;
            let mut w = world();
            w.balls[0] = Ball::new(vec2(x, 180.0), STILL);
            let arrived = (0..240).any(|_| {
                w.frame(&mut Vec::new());
                reaching(&w)
            });
            assert!(arrived, "{x}: {:?}", w.balls[0]);
            // strike at one of a few moments after it arrives
            crossed += u32::from([0, 5, 10, 15].iter().any(|&wait| {
                let mut w = world();
                w.balls[0] = Ball::new(vec2(x, 180.0), STILL);
                while !reaching(&w) {
                    w.frame(&mut Vec::new());
                }
                for _ in 0..wait {
                    w.frame(&mut Vec::new());
                }
                w.flippers[2].held = true;
                (0..60).any(|_| {
                    w.frame(&mut Vec::new());
                    w.balls[0].pos.x < 150.0
                })
            }));
        }
        assert!(crossed >= 4, "{crossed}");
    }

    #[test]
    fn two_balls_do_not_pass_through_each_other() {
        let mut w = world();
        w.balls = vec![Ball::new(vec2(100.0, 300.0), vec2(300.0, 0.0)), Ball::new(vec2(130.0, 300.0), vec2(-300.0, 0.0))];
        for _ in 0..20 {
            w.frame(&mut Vec::new());
            assert!(w.balls[0].pos.x < w.balls[1].pos.x);
        }
    }

    /// Thousands of seconds of random play with three balls: they never leave the table by anywhere but the bottom.
    #[test]
    fn the_balls_never_go_through_the_walls() {
        let mut seed = 0x2545_f491u32;
        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed % 10_000) as f32 / 10_000.0
        };
        for id in TABLES {
            let mut w = World::new(Table::of(id));
            w.balls = vec![Ball::waiting(), w.ejected(1), w.ejected(2)];
            let mut events = Vec::new();
            let mut lost = 0;
            for frame in 0..300_000u32 {
                if frame % 7 == 0 {
                    for f in &mut w.flippers {
                        f.held = random() < 0.3;
                    }
                }
                if frame % 900 == 0 {
                    w.kickback = true;
                }
                for b in &mut w.balls {
                    if b.pos.x > LANE_X && b.pos.y > 560.0 && b.vel.len() < 20.0 {
                        b.vel = vec2(0.0, -(600.0 + 250.0 * random()));
                    } else if b.vel.len() < 4.0 && b.held == 0 && random() < 0.02 {
                        b.vel = vec2(random() * 200.0 - 100.0, -150.0);
                    }
                }
                w.frame(&mut events);
                events.clear();
                if frame % 1800 == 0 {
                    (w.ships_down, w.shields_down) = ([false; SHIPS], [false; SHIELDS]);
                }
                for i in 0..w.balls.len() {
                    let again = w.ejected(lost + 1);
                    let b = &mut w.balls[i];
                    let p = b.pos;
                    assert!(p.x > 8.0 && p.x < 312.0 && p.y > 15.0, "frame {frame}: {p:?} {:?}", b.vel);
                    if p.y > DRAIN_Y {
                        lost += 1;
                        *b = again;
                        w.targets_down = [false; TARGETS];
                    }
                }
            }
            assert!(lost > 100, "{id:?} {lost}");
        }
    }

    #[test]
    fn the_hyperspace_throws_the_ball_out_elsewhere() {
        let mut w = World::new(Table::of(TableId::Odyssey));
        let h = w.table.warps[0];
        w.balls[0] = Ball::new(vec2(h.mouth.x, h.mouth.y + 14.0), vec2(0.0, -300.0));
        let e = run(&mut w, 0.1);
        assert!(e.iter().any(|h| h.0 == Event::Jump), "{e:?}");
        assert!(w.balls[0].pos.y < 150.0 && w.balls[0].pos.x < h.exit.0, "{:?}", w.balls[0]);
    }

    #[test]
    fn the_beam_of_the_bay_draws_a_passing_ball_in() {
        let mut w = World::new(Table::of(TableId::Odyssey));
        let bay = w.table.saucer;
        w.balls[0] = Ball::new(vec2(bay.x - 20.0, bay.y - 6.0), vec2(0.0, 0.0));
        let e = run(&mut w, 0.6);
        assert!(e.iter().any(|h| h.0 == Event::Saucer), "{e:?} {:?}", w.balls[0]);
        // thrown out, it gets away
        run(&mut w, 1.4);
        assert!(w.balls[0].held == 0 && (w.balls[0].pos - vec2(bay.x, bay.y)).len() > 36.0, "{:?}", w.balls[0]);
    }

    #[test]
    fn the_weakest_launch_and_all_others_leave_the_lane_of_every_table() {
        for (id, i) in TABLES.into_iter().flat_map(|id| (0..40).map(move |i| (id, i))) {
            let mut w = World::new(Table::of(id));
            w.secs = i as f32 * 0.37;
            let low = crate::game::LAUNCH_MIN;
            w.balls[0].vel = vec2(0.0, -(low + (MAX_SPEED - low) * i as f32 / 39.0));
            let out = (0..300).any(|_| {
                w.frame(&mut Vec::new());
                w.balls[0].pos.x < LANE_X - 12.0
            });
            assert!(out, "{i}: {:?}", w.balls[0]);
        }
    }

    #[test]
    fn the_record_drags_a_ball_round_and_never_holds_it() {
        let mut w = World::new(Table::of(TableId::Club));
        let r = w.table.record.unwrap();
        // let go above the middle, it is carried to the left of a record turning that way
        w.balls[0] = Ball::new(vec2(r.x, r.y - 40.0), STILL);
        run(&mut w, 0.15);
        assert!(w.balls[0].vel.x > 15.0, "{:?}", w.balls[0]);
        w.record_way = -1.0;
        w.balls[0] = Ball::new(vec2(r.x, r.y - 40.0), STILL);
        run(&mut w, 0.15);
        assert!(w.balls[0].vel.x < -15.0, "{:?}", w.balls[0]);
        // let go anywhere on it, it leaves in the end
        for way in [-1.0, 1.0] {
            for (x, y) in [(-48.0, 0.0), (48.0, 0.0), (-30.0, 20.0), (30.0, 20.0), (0.0, 40.0), (-10.0, -20.0)] {
                let mut w = World::new(Table::of(TableId::Club));
                w.record_way = way;
                w.balls[0] = Ball::new(vec2(r.x + x, r.y + y), STILL);
                run(&mut w, 6.0);
                assert!((w.balls[0].pos - vec2(r.x, r.y)).len() > r.r, "{way} {x} {y}: {:?}", w.balls[0]);
            }
        }
    }

    #[test]
    fn a_ball_rolling_over_a_key_plays_it_once() {
        let mut w = World::new(Table::of(TableId::Club));
        let (x, y) = key(5);
        w.balls[0] = Ball::new(vec2(x, y - 14.0), vec2(0.0, 60.0));
        let played = run(&mut w, 0.25).iter().filter(|h| h.0 == Event::Key(5)).count();
        assert_eq!(played, 1);
    }

    #[test]
    fn the_dragon_is_only_there_awake_and_its_fire_pushes_down() {
        let mut w = World::new(Table::of(TableId::Legends));
        let ((x, y), _) = dragon(0.0);
        w.balls[0] = Ball::new(vec2(x, y - 22.0), vec2(0.0, 200.0));
        assert!(!run(&mut w, 0.1).iter().any(|h| h.0 == Event::Dragon));
        w.awake = Some(0.0);
        w.balls[0] = Ball::new(vec2(x, y - 22.0), vec2(0.0, 200.0));
        assert!(run(&mut w, 0.1).iter().any(|h| h.0 == Event::Dragon));
        // two balls fall under it, one before a breath and one during it
        let fall = |from: f32| {
            let mut w = World::new(Table::of(TableId::Legends));
            w.awake = Some(from);
            let ((x, y), _) = dragon(from);
            w.balls[0] = Ball::new(vec2(x, y + 25.0), STILL);
            run(&mut w, 0.15);
            w.balls[0].vel.y
        };
        assert!(fall(BREATH_FIRST + 0.4) > fall(0.1) + 40.0, "{} {}", fall(BREATH_FIRST + 0.4), fall(0.1));
        w.awake = Some(BREATH_FIRST - 0.05);
        w.balls[0] = Ball::new(vec2(40.0, 400.0), STILL);
        assert_eq!(run(&mut w, 0.2).iter().filter(|h| h.0 == Event::Breath).count(), 1);
    }

    #[test]
    fn the_loudspeakers_thump_on_the_beat_and_the_spot_is_seen_once() {
        let mut w = World::new(Table::of(TableId::Stage));
        let s = SPEAKERS[0];
        w.secs = BEAT - 0.01;
        w.balls[0] = Ball::new(vec2(s.x + 30.0, s.y), STILL);
        let heard = run(&mut w, 0.03);
        assert_eq!(heard.iter().filter(|h| h.0 == Event::Thump).count(), 1);
        assert!(w.balls[0].vel.x > 120.0, "{:?}", w.balls[0]);
        let mut w = World::new(Table::of(TableId::Stage));
        let (x, y) = spot(0.0);
        w.balls[0] = Ball::new(vec2(x, y), STILL);
        assert_eq!(run(&mut w, 0.05).iter().filter(|h| h.0 == Event::Spot).count(), 1);
    }

    #[test]
    fn a_ball_breaks_a_brick_and_never_rests_on_the_wall() {
        let mut w = World::new(Table::of(TableId::Arcade));
        for i in [0, 3, 7] {
            let (x, y) = brick(i);
            w.balls[0] = Ball::new(vec2(x + BRICK_W / 2.0, y - 6.0), STILL);
            let e = run(&mut w, 1.5);
            assert!(e.iter().any(|h| h.0 == Event::Brick(i, true)), "{i}: {e:?}");
        }
        assert!(w.bricks.iter().filter(|b| **b == 0).count() >= 3);
    }

    #[test]
    fn the_pipes_take_only_a_rising_ball_to_the_other_side() {
        let mut w = World::new(Table::of(TableId::Arcade));
        let pipe = w.table.warps[0];
        w.balls[0] = Ball::new(vec2(pipe.mouth.x, pipe.mouth.y - 14.0), vec2(0.0, 100.0));
        assert!(!run(&mut w, 0.1).iter().any(|h| h.0 == Event::Jump));
        w.balls[0] = Ball::new(vec2(pipe.mouth.x, pipe.mouth.y + 14.0), vec2(0.0, -300.0));
        assert!(run(&mut w, 0.1).iter().any(|h| h.0 == Event::Jump));
        assert!(w.balls[0].pos.x > 180.0 && w.balls[0].pos.y < 150.0, "{:?}", w.balls[0]);
    }

    #[test]
    fn every_warp_lets_out_into_the_clear() {
        for id in TABLES {
            let t = Table::of(id);
            for h in t.warps {
                let p = vec2(h.exit.0, h.exit.1);
                for s in &t.segments {
                    let (q, _) = nearest(vec2(s.a.0, s.a.1), vec2(s.b.0, s.b.1), p);
                    assert!((p - q).len() > BALL_R + 1.0, "{id:?} {s:?}");
                }
                for r in t.posts.iter().chain(&t.bumpers).chain([&t.saucer]) {
                    assert!((p - vec2(r.x, r.y)).len() > BALL_R + r.r, "{id:?} {r:?}");
                }
                for i in (0..BRICKS).filter(|_| t.wall) {
                    let (x, y) = brick(i);
                    assert!((p - vec2(p.x.clamp(x, x + BRICK_W), p.y.clamp(y, y + BRICK_H))).len() > BALL_R, "{id:?} brick {i}");
                }
            }
        }
    }

    #[test]
    fn a_hard_ball_breaks_a_shield_and_a_ship() {
        let mut w = World::new(Table::of(TableId::Odyssey));
        // from under the fortress, straight up through the squadron
        let ((x, y), _) = ship(1, 0.0);
        w.balls[0] = Ball::new(vec2(x, y + 16.0), vec2(0.0, -500.0));
        let mut e = run(&mut w, 0.05);
        assert!(e.iter().any(|h| h.0 == Event::Ship(1)) && w.ships_down[1], "{e:?}");
        for k in 0..12 {
            let mut w = World::new(Table::of(TableId::Odyssey));
            w.secs = k as f32 * 0.5;
            w.ships_down = [true; SHIPS];
            w.balls[0] = Ball::new(vec2(151.0, 240.0), vec2(0.0, -600.0));
            e.extend(run(&mut w, 0.15));
        }
        assert!(e.iter().any(|h| matches!(h.0, Event::Shield(_))) && e.iter().any(|h| h.0 == Event::Core), "{e:?}");
    }
}
