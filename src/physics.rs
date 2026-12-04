// SPDX-License-Identifier: MIT
//! The balls, gravity, walls, bumpers, the three flippers, the saucer, the spinner and the kickback. The game runs at 60 frames a second and each frame is cut
//! into [`SUBSTEPS`] steps: at the top speed the ball then moves less than its radius per step, so it cannot cross a
//! wall, and a flipper cannot jump over it.

use crate::table::{Kind, Table, BALL_R, BUMPERS, FLIPPERS, OUTLANE_X, POSTS, ROLLOVERS, SAUCER, SPINNER_X, SPINNER_Y, START, TARGETS};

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
}

impl Ball {
    pub fn new(pos: Vec2, vel: Vec2) -> Ball {
        Ball { pos, vel, held: 0, cool: 0, still: 0, over_lamp: None }
    }

    pub fn waiting() -> Ball {
        Ball::new(vec2(START.0, START.1), STILL)
    }

    /// A ball coming out of the saucer; `way` 0, 1 or 2 changes its direction.
    pub fn ejected(way: u32) -> Ball {
        let vel = [vec2(250.0, -90.0), vec2(190.0, 40.0), vec2(230.0, -210.0)][way as usize % 3];
        let mut b = Ball::new(vec2(SAUCER.x, SAUCER.y), vel);
        b.cool = FPS * SUBSTEPS * 3 / 4;
        b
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
}

/// What happened, and where.
pub type Happened = (Event, Vec2);

pub struct World {
    pub table: Table,
    pub balls: Vec<Ball>,
    pub flippers: [Flipper; 3],
    pub targets_down: [bool; TARGETS],
    /// The kickback in the left outlane is armed.
    pub kickback: bool,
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
        World { table, balls: vec![Ball::waiting()], flippers: FLIPPERS.map(Flipper::new), targets_down: [false; TARGETS], kickback: true }
    }

    /// The ball to watch: the lowest of the free ones.
    pub fn focus(&self) -> Ball {
        let free = self.balls.iter().filter(|b| b.held == 0).max_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
        free.or(self.balls.first()).copied().unwrap_or_else(|| Ball::new(vec2(SAUCER.x, SAUCER.y), STILL))
    }

    pub fn place_ball(&mut self) {
        self.balls = vec![Ball::waiting()];
    }

    /// One frame of 1/60 s.
    pub fn frame(&mut self, events: &mut Vec<Happened>) {
        for _ in 0..SUBSTEPS {
            self.step(DT, events);
        }
    }

    fn step(&mut self, dt: f32, events: &mut Vec<Happened>) {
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
            (ball.pos, ball.vel) = (vec2(SAUCER.x, SAUCER.y), STILL);
            if ball.held == 0 {
                *ball = Ball::ejected(0);
                events.push((Event::Eject, ball.pos));
            }
            return;
        }
        ball.cool = ball.cool.saturating_sub(1);
        let before = ball.pos;
        ball.vel.y += GRAVITY * dt;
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
        for p in POSTS {
            if let Some((_, hit)) = collide(ball, vec2(p.x, p.y), p.r, Surface { bounce: 0.6, moving: STILL }) {
                if hit > KNOCK / 2.0 {
                    events.push((Event::Knock(hit), vec2(p.x, p.y)));
                }
            }
        }
        for (i, b) in BUMPERS.iter().enumerate() {
            if let Some((n, _)) = collide(ball, vec2(b.x, b.y), b.r, Surface { bounce: 0.6, moving: STILL }) {
                // a pop bumper throws the ball out, whatever its speed was
                let out = ball.vel.dot(n);
                ball.vel = ball.vel + n * (330.0 - out).max(0.0);
                events.push((Event::Bumper(i), vec2(b.x, b.y)));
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
        if (before.y - SPINNER_Y) * (ball.pos.y - SPINNER_Y) < 0.0 && ball.pos.x > SPINNER_X.0 && ball.pos.x < SPINNER_X.1 {
            events.push((Event::Spinner(ball.vel.y.abs()), ball.pos));
        }
        let hole = vec2(SAUCER.x, SAUCER.y);
        if ball.cool == 0 && (ball.pos - hole).len() < SAUCER.r && ball.vel.len() < SAUCER_CATCH {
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
    use crate::table::{DRAIN_Y, LANE_X, OUTLANE_X, SAUCER, SPINNER_Y};

    fn world() -> World {
        World::new(Table::test())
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
        let mut w = world();
        w.balls = vec![Ball::waiting(), Ball::ejected(1), Ball::ejected(2)];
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
            for b in &mut w.balls {
                let p = b.pos;
                assert!(p.x > 8.0 && p.x < 312.0 && p.y > 15.0, "frame {frame}: {p:?} {:?}", b.vel);
                if p.y > DRAIN_Y {
                    lost += 1;
                    w.targets_down = [false; TARGETS];
                    *b = Ball::ejected(lost);
                }
            }
        }
        assert!(lost > 100, "{lost}");
    }
}
