// SPDX-License-Identifier: MIT
//! The table: 320x600 table units (one unit is one pixel), y down. Edit this file to change the playfield; the
//! physics and the drawing both read it.

pub const HEIGHT: f32 = 600.0;
pub const BALL_R: f32 = 5.0;
/// Below this the ball is lost.
pub const DRAIN_Y: f32 = 612.0;
/// The wall between the playfield and the launch lane.
pub const LANE_X: f32 = 294.0;
/// Where a new ball waits, on the plunger.
pub const PLUNGER_Y: f32 = 582.0;
pub const START: (f32, f32) = (303.0, PLUNGER_Y - BALL_R - 1.0);
/// The playfield without the lane is symmetric about this line.
pub const MIDDLE: f32 = 151.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wall,
    /// A rubber that kicks the ball away.
    Sling(usize),
    /// A drop target: gone once hit, until its six are all down.
    Target(usize),
    /// Lets the ball through from below, holds it from above: it cannot fall back into the lane.
    Gate,
}

#[derive(Clone, Copy, Debug)]
pub struct Segment {
    pub a: (f32, f32),
    pub b: (f32, f32),
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

pub const BUMPERS: [Round; 3] = [Round { x: 102.0, y: 164.0, r: 13.0 }, Round { x: 196.0, y: 152.0, r: 13.0 }, Round { x: 146.0, y: 222.0, r: 13.0 }];
pub const POSTS: [Round; 5] = [
    Round { x: MIDDLE, y: 332.0, r: 5.0 },
    Round { x: 92.0, y: 396.0, r: 4.0 },
    Round { x: 210.0, y: 396.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];
/// The four lamps Z E R O at the top.
pub const ROLLOVERS: [(f32, f32); 4] = [(100.0, 98.0), (134.0, 98.0), (168.0, 98.0), (202.0, 98.0)];
pub const TARGETS: usize = 6;
/// The hole on the left that catches the ball, holds it and throws it back: three catches start the multiball.
pub const SAUCER: Round = Round { x: 34.0, y: 208.0, r: 8.0 };
/// The spinner across the left orbit: it spins as the ball goes through, either way.
pub const SPINNER_Y: f32 = 308.0;
pub const SPINNER_X: (f32, f32) = (9.0, 39.0);
/// The middle of the left outlane, where the kickback waits.
pub const OUTLANE_X: f32 = 19.0;
/// Pivot, side (1 points right, -1 left) and length of each flipper: the two at the bottom, then the one up on the
/// right, worked by the right key too.
pub const FLIPPERS: [((f32, f32), f32, f32); 3] = [((95.0, 548.0), 1.0, 50.0), ((207.0, 548.0), -1.0, 50.0), ((289.0, 298.0), -1.0, 40.0)];

pub struct Table {
    pub segments: Vec<Segment>,
}

fn mirrored(x: f32) -> f32 {
    2.0 * MIDDLE - x
}

impl Table {
    pub fn test() -> Table {
        let mut s = Vec::new();
        let mut add = |a: (f32, f32), b: (f32, f32), kind| s.push(Segment { a, b, kind });
        // the arch over the whole width, lane included
        const STEPS: usize = 40;
        let arch = |i: usize| {
            let angle = std::f32::consts::PI * (1.0 - i as f32 / STEPS as f32);
            (160.0 + 152.0 * angle.cos(), 156.0 - 140.0 * angle.sin())
        };
        for i in 0..STEPS {
            add(arch(i), arch(i + 1), Kind::Wall);
        }
        add((8.0, 156.0), (8.0, DRAIN_Y + 20.0), Kind::Wall);
        add((312.0, 156.0), (312.0, DRAIN_Y + 20.0), Kind::Wall);
        add((LANE_X, 165.0), (LANE_X, DRAIN_Y + 20.0), Kind::Wall);
        add((LANE_X, PLUNGER_Y), (312.0, PLUNGER_Y), Kind::Wall);
        add((LANE_X, 165.0), (312.0, 147.0), Kind::Gate);
        // the walls between the Z E R O lanes
        // the inner ones reach higher, to stop a ball running round the arch and drop it into a lane
        for (x, top) in [(83.0, 62.0), (117.0, 46.0), (151.0, 42.0), (185.0, 46.0), (219.0, 62.0)] {
            add((x, top), (x, 112.0), Kind::Wall);
        }
        // a tooth under the arch does the same to a ball that hugs it
        add((100.0, 27.4), (105.0, 38.4), Kind::Wall);
        // bulges on the sides
        add((8.0, 236.0), (24.0, 262.0), Kind::Wall);
        add((24.0, 262.0), (8.0, 288.0), Kind::Wall);
        // the funnel and the rail that lead whatever falls down the right side onto the upper flipper
        add((244.0, 196.0), (268.0, 232.0), Kind::Wall);
        add((268.0, 232.0), (270.0, 270.0), Kind::Wall);
        // the inner wall of the left orbit, where the spinner hangs
        add((40.0, 292.0), (40.0, 322.0), Kind::Wall);
        // two banks of three drop targets
        for i in 0..3 {
            let y = 330.0 + i as f32 * 22.0;
            add((15.0, y), (15.0, y + 17.0), Kind::Target(i));
            add((LANE_X - 7.0, y), (LANE_X - 7.0, y + 17.0), Kind::Target(3 + i));
        }
        // inlane guides down to the flippers, then the slingshots, mirrored
        for (side, m) in [false, true].into_iter().enumerate() {
            let p = |x: f32, y: f32| (if m { mirrored(x) } else { x }, y);
            add(p(30.0, 468.0), p(30.0, 512.0), Kind::Wall);
            // it ends level with the top of the flipper pivot, so that the ball does not stop against a bump
            add(p(30.0, 512.0), p(96.0, 544.0), Kind::Wall);
            add(p(56.0, 450.0), p(56.0, 500.0), Kind::Wall);
            add(p(56.0, 500.0), p(82.0, 514.0), Kind::Wall);
            add(p(56.0, 450.0), p(82.0, 514.0), Kind::Sling(side));
        }
        Table { segments: s }
    }
}
