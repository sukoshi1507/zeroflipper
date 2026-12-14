// SPDX-License-Identifier: MIT
//! The tables: 320x600 table units (one unit is one pixel), y down. Edit this file to change a playfield; the physics,
//! the rules and the drawing read it. All tables share the bottom (flippers, slingshots, lanes, kickback, drop targets,
//! plunger) and the Z E R O lanes at the top; what lies between is each table's own.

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

/// Which table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TableId {
    /// The synthwave table.
    #[default]
    Neon,
    /// The space opera of the picture house.
    Odyssey,
    /// Big pixels: a wall of bricks, warp pipes, a mystery slot.
    Arcade,
    /// A late night room: a turning record, a keyboard, the bar.
    Club,
    /// A forest at night: standing stones, a dragon, a well.
    Legends,
    /// A concert: loudspeakers that thump, a follow spot, the hype of the crowd.
    Stage,
}

pub const TABLES: [TableId; 6] = [TableId::Neon, TableId::Odyssey, TableId::Arcade, TableId::Club, TableId::Legends, TableId::Stage];

impl TableId {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn code(self) -> &'static str {
        ["neon", "odyssey", "arcade", "club", "legends", "stage"][self.index()]
    }

    pub fn from_code(c: &str) -> TableId {
        TABLES.into_iter().find(|t| t.code() == c).unwrap_or_default()
    }

    /// Painted and announced as it is in every language, the French "NÉON" included: it is a name.
    pub fn name(self) -> &'static str {
        ["NÉON", "ZERO ODYSSEY", "ZERO ARCADE", "ZERO CLUB", "ZERO LEGENDS", "ZERO STAGE"][self.index()]
    }

    /// The table `way` places further, round and round.
    pub fn turned(self, way: i32) -> TableId {
        TABLES[(self.index() as i32 + way).rem_euclid(TABLES.len() as i32) as usize]
    }
}

/// A hole that swallows the ball and throws it out elsewhere.
#[derive(Clone, Copy, Debug)]
pub struct Hyper {
    pub mouth: Round,
    pub exit: (f32, f32),
    pub velocity: (f32, f32),
    /// Swallows only a ball on its way up: it has to be shot at.
    pub rising: bool,
}

/// A turning record: whatever lies on it is dragged round.
#[derive(Clone, Copy, Debug)]
pub struct Record {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    /// Radians per second.
    pub turn: f32,
}

/// The two loudspeakers.
pub const SPEAKERS: [Round; 2] = [Round { x: 96.0, y: 246.0, r: 13.0 }, Round { x: 206.0, y: 246.0, r: 13.0 }];
/// Seconds between two thumps, how close a ball must be to feel one, and the push it gets.
pub const BEAT: f32 = 2.0;
pub const THUMP_REACH: f32 = 46.0;
pub const SPOT_R: f32 = 21.0;

/// Where the follow spot is `secs` into the game.
pub fn spot(secs: f32) -> (f32, f32) {
    (MIDDLE + 72.0 * (0.55 * secs).sin(), 322.0 + 82.0 * (0.37 * secs + 1.0).sin())
}

/// The standing stones, in a half ring.
pub const STONES: [Round; 5] = [
    Round { x: 84.0, y: 308.0, r: 6.0 },
    Round { x: 112.0, y: 280.0, r: 6.0 },
    Round { x: MIDDLE, y: 270.0, r: 6.0 },
    Round { x: 190.0, y: 280.0, r: 6.0 },
    Round { x: 218.0, y: 308.0, r: 6.0 },
];
pub const DRAGON_R: f32 = 13.0;
/// How far down its fire reaches.
pub const BREATH_REACH: f32 = 110.0;

/// Where the dragon's head is `secs` after it woke (at 0 it lies in the middle of its lair), and its speed across.
pub fn dragon(secs: f32) -> ((f32, f32), f32) {
    const SWAY: f32 = 52.0;
    const TURN: f32 = 0.9;
    ((MIDDLE + SWAY * (TURN * secs).sin(), 208.0), SWAY * TURN * (TURN * secs).cos())
}

/// The keys of the piano.
pub const KEYS: usize = 7;

/// The middle of key `i`.
pub fn key(i: usize) -> (f32, f32) {
    (MIDDLE + (i as f32 - 3.0) * 22.0, 348.0)
}

pub const BRICK_COLS: usize = 8;
pub const BRICK_ROWS: usize = 3;
pub const BRICKS: usize = BRICK_COLS * BRICK_ROWS;
pub const BRICK_W: f32 = 18.0;
pub const BRICK_H: f32 = 10.0;

/// The upper left corner of brick `i`, counted row by row from the top. The wall is higher in the middle, so that a
/// ball runs off it.
pub fn brick(i: usize) -> (f32, f32) {
    let (col, row) = ((i % BRICK_COLS) as f32, (i / BRICK_COLS) as f32);
    let left = MIDDLE - BRICK_W * BRICK_COLS as f32 / 2.0;
    (left + col * BRICK_W, 168.0 + row * BRICK_H + ((col - 3.5).abs() - 0.5) * 3.0)
}

/// A reactor behind turning shield plates.
#[derive(Clone, Copy, Debug)]
pub struct Fortress {
    pub core: Round,
    /// Distance of the plates from the centre of the core.
    pub ring: f32,
    /// Radians per second.
    pub turn: f32,
}

pub const SHIELDS: usize = 3;
/// Radians each shield plate covers.
const PLATE: f32 = 1.4;
pub const SHIPS: usize = 3;
pub const SHIP_R: f32 = 7.0;
const SHIP_Y: f32 = 258.0;
const SHIP_SWING: f32 = 34.0;
const SHIP_RATE: f32 = 1.1;

impl Fortress {
    /// The corners of plate `i` after `secs` of turning.
    pub fn plate(&self, i: usize, secs: f32) -> [(f32, f32); 4] {
        let from = secs * self.turn + i as f32 * std::f32::consts::TAU / SHIELDS as f32;
        std::array::from_fn(|k| {
            let a = from + PLATE * k as f32 / 3.0;
            (self.core.x + self.ring * a.cos(), self.core.y + self.ring * a.sin())
        })
    }
}

/// Where ship `i` of the squadron is after `secs`, and its speed.
pub fn ship(i: usize, secs: f32) -> ((f32, f32), f32) {
    let (sin, cos) = (secs * SHIP_RATE).sin_cos();
    ((MIDDLE + (i as f32 - 1.0) * 46.0 + SHIP_SWING * sin, SHIP_Y), SHIP_SWING * SHIP_RATE * cos)
}

/// What the hole does on a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaucerRule {
    /// Locks the ball: the third starts the multiball.
    Lock,
    /// Arms the kickback again.
    Dock,
    /// The mystery slot.
    Slot,
    /// Turns the record back, or starts the jam once the keyboard is lit.
    Bar,
    /// Lights a rune.
    Well,
    /// Cheers the crowd.
    Backstage,
}

pub struct Table {
    pub id: TableId,
    /// What a ball caught by the saucer does.
    pub rule: SaucerRule,
    pub segments: Vec<Segment>,
    pub bumpers: [Round; 3],
    pub posts: &'static [Round],
    /// The hole that catches the ball and throws it back.
    pub saucer: Round,
    /// The three ways it throws it.
    pub throws: [(f32, f32); 3],
    /// How far the saucer draws the balls to it; 0 for not at all.
    pub pull: f32,
    pub spinner_y: f32,
    pub spinner_x: (f32, f32),
    /// The two at the bottom, then those higher up. One that points right (side 1) obeys the left key.
    pub flippers: &'static [((f32, f32), f32, f32)],
    /// For each upper flipper, the area (x from, x to, y from, y to) from which a ball falls to it.
    pub funnels: &'static [(f32, f32, f32, f32)],
    pub warps: &'static [Hyper],
    pub fortress: Option<Fortress>,
    /// A squadron flies across the middle.
    pub squadron: bool,
    /// A wall of bricks stands across the middle.
    pub wall: bool,
    pub record: Option<Record>,
    /// A row of piano keys to roll over.
    pub keyboard: bool,
    /// The standing stones and the dragon.
    pub lair: bool,
    /// The loudspeakers and the follow spot.
    pub gig: bool,
}

const LEFT_FUNNEL: (f32, f32, f32, f32) = (8.0, 2.0 * MIDDLE - 246.0, 188.0, 306.0);
const RIGHT_FUNNEL: (f32, f32, f32, f32) = (246.0, LANE_X, 188.0, 306.0);
const UPPER_LEFT: ((f32, f32), f32, f32) = ((2.0 * MIDDLE - 289.0, 298.0), 1.0, 40.0);
const ODYSSEY_FLIPPERS: [((f32, f32), f32, f32); 3] = [FLIPPERS[0], FLIPPERS[1], UPPER_LEFT];
const ARCADE_FLIPPERS: [((f32, f32), f32, f32); 4] = [FLIPPERS[0], FLIPPERS[1], FLIPPERS[2], UPPER_LEFT];
const ODYSSEY_WARPS: [Hyper; 1] = [Hyper { mouth: Round { x: 278.0, y: 307.0, r: 10.0 }, exit: (250.0, 120.0), velocity: (-150.0, 30.0), rising: false }];
/// Two pipes that cross: in on one side, out at the top of the other.
const ARCADE_WARPS: [Hyper; 2] = [
    Hyper { mouth: Round { x: 62.0, y: 356.0, r: 10.0 }, exit: (238.0, 128.0), velocity: (-110.0, 30.0), rising: true },
    Hyper { mouth: Round { x: 240.0, y: 356.0, r: 10.0 }, exit: (64.0, 128.0), velocity: (110.0, 30.0), rising: true },
];
const ARCADE_BUMPERS: [Round; 3] = [Round { x: 108.0, y: 138.0, r: 11.0 }, Round { x: 194.0, y: 138.0, r: 11.0 }, Round { x: MIDDLE, y: 244.0, r: 12.0 }];
const ARCADE_POSTS: [Round; 6] = [
    Round { x: 136.0, y: 332.0, r: 3.0 },
    Round { x: 166.0, y: 332.0, r: 3.0 },
    Round { x: 92.0, y: 396.0, r: 4.0 },
    Round { x: 210.0, y: 396.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];

const CLUB_BUMPERS: [Round; 3] = [Round { x: 82.0, y: 146.0, r: 13.0 }, Round { x: 220.0, y: 146.0, r: 13.0 }, Round { x: MIDDLE, y: 134.0, r: 11.0 }];
const CLUB_RECORD: Record = Record { x: MIDDLE, y: 236.0, r: 54.0, turn: 3.2 };
const CLUB_POSTS: [Round; 5] = [
    // the spindle
    Round { x: MIDDLE, y: 236.0, r: 5.0 },
    Round { x: 92.0, y: 406.0, r: 4.0 },
    Round { x: 210.0, y: 406.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];

const LEGEND_BUMPERS: [Round; 3] = [Round { x: 96.0, y: 148.0, r: 12.0 }, Round { x: 206.0, y: 148.0, r: 12.0 }, Round { x: MIDDLE, y: 136.0, r: 11.0 }];
const LEGEND_POSTS: [Round; 6] = [
    // the two that hold the spinner
    Round { x: 136.0, y: 344.0, r: 3.0 },
    Round { x: 166.0, y: 344.0, r: 3.0 },
    Round { x: 92.0, y: 402.0, r: 4.0 },
    Round { x: 210.0, y: 402.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];

const STAGE_BUMPERS: [Round; 3] = [Round { x: 104.0, y: 150.0, r: 12.0 }, Round { x: 198.0, y: 150.0, r: 12.0 }, Round { x: MIDDLE, y: 186.0, r: 12.0 }];
const STAGE_POSTS: [Round; 6] = [
    // the two that hold the spinner
    Round { x: 136.0, y: 372.0, r: 3.0 },
    Round { x: 166.0, y: 372.0, r: 3.0 },
    Round { x: 90.0, y: 404.0, r: 4.0 },
    Round { x: 212.0, y: 404.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];

const ODYSSEY_BUMPERS: [Round; 3] = [Round { x: 88.0, y: 148.0, r: 12.0 }, Round { x: 214.0, y: 148.0, r: 12.0 }, Round { x: MIDDLE, y: 136.0, r: 10.0 }];
const ODYSSEY_POSTS: [Round; 6] = [
    Round { x: 136.0, y: 322.0, r: 3.0 },
    Round { x: 166.0, y: 322.0, r: 3.0 },
    Round { x: 92.0, y: 396.0, r: 4.0 },
    Round { x: 210.0, y: 396.0, r: 4.0 },
    Round { x: 30.0, y: 468.0, r: 3.0 },
    Round { x: 272.0, y: 468.0, r: 3.0 },
];

fn mirrored(x: f32) -> f32 {
    2.0 * MIDDLE - x
}

impl Table {
    pub fn of(id: TableId) -> Table {
        match id {
            TableId::Neon => Table::neon(),
            TableId::Odyssey => Table::odyssey(),
            TableId::Arcade => Table::arcade(),
            TableId::Club => Table::club(),
            TableId::Legends => Table::legends(),
            TableId::Stage => Table::stage(),
        }
    }

    pub fn neon() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        // bulges on the sides
        add((8.0, 236.0), (24.0, 262.0));
        add((24.0, 262.0), (8.0, 288.0));
        // the funnel and the rail that lead whatever falls down the right side onto the upper flipper
        add((244.0, 196.0), (268.0, 232.0));
        add((268.0, 232.0), (270.0, 270.0));
        // the inner wall of the left orbit, where the spinner hangs
        add((40.0, 292.0), (40.0, 322.0));
        Table {
            id: TableId::Neon,
            rule: SaucerRule::Lock,
            segments,
            bumpers: BUMPERS,
            posts: &POSTS,
            saucer: SAUCER,
            throws: [(250.0, -90.0), (190.0, 40.0), (230.0, -210.0)],
            pull: 0.0,
            spinner_y: SPINNER_Y,
            spinner_x: SPINNER_X,
            flippers: &FLIPPERS,
            funnels: &[RIGHT_FUNNEL],
            warps: &[],
            fortress: None,
            squadron: false,
            wall: false,
            record: None,
            keyboard: false,
            lair: false,
            gig: false,
        }
    }

    /// The same funnel as Neon's, mirrored to the left; the bay that draws the balls on the right, over the mouth of
    /// the hyperspace; the fortress in the middle and the squadron under it.
    pub fn odyssey() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        add((mirrored(244.0), 196.0), (mirrored(268.0), 232.0));
        add((mirrored(268.0), 232.0), (mirrored(270.0), 270.0));
        add((LANE_X, 236.0), (278.0, 262.0));
        add((278.0, 262.0), (LANE_X, 282.0));
        add((262.0, 292.0), (262.0, 322.0));
        Table {
            id: TableId::Odyssey,
            rule: SaucerRule::Dock,
            segments,
            bumpers: ODYSSEY_BUMPERS,
            posts: &ODYSSEY_POSTS,
            saucer: Round { x: 268.0, y: 208.0, r: 8.0 },
            throws: [(-250.0, -90.0), (-190.0, 40.0), (-230.0, -210.0)],
            pull: 34.0,
            spinner_y: 322.0,
            spinner_x: (139.0, 163.0),
            flippers: &ODYSSEY_FLIPPERS,
            funnels: &[LEFT_FUNNEL],
            warps: &ODYSSEY_WARPS,
            fortress: Some(Fortress { core: Round { x: MIDDLE, y: 196.0, r: 11.0 }, ring: 28.0, turn: 1.1 }),
            squadron: true,
            wall: false,
            record: None,
            keyboard: false,
            lair: false,
            gig: false,
        }
    }

    /// A funnel and an upper flipper on each side, the wall of bricks between them, the slot under it and two pipes
    /// that cross.
    pub fn arcade() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        for m in [false, true] {
            let x = |x: f32| if m { mirrored(x) } else { x };
            add((x(244.0), 196.0), (x(268.0), 232.0));
            add((x(268.0), 232.0), (x(270.0), 270.0));
        }
        Table {
            id: TableId::Arcade,
            rule: SaucerRule::Slot,
            segments,
            bumpers: ARCADE_BUMPERS,
            posts: &ARCADE_POSTS,
            saucer: Round { x: MIDDLE, y: 286.0, r: 8.0 },
            throws: [(210.0, -170.0), (-210.0, -170.0), (90.0, -330.0)],
            pull: 0.0,
            spinner_y: 332.0,
            spinner_x: (139.0, 163.0),
            flippers: &ARCADE_FLIPPERS,
            funnels: &[RIGHT_FUNNEL, LEFT_FUNNEL],
            warps: &ARCADE_WARPS,
            fortress: None,
            squadron: false,
            wall: true,
            record: None,
            keyboard: false,
            lair: false,
            gig: false,
        }
    }

    /// The great record turns in the middle with the keyboard under it; the upper flipper is up on the left, the bar
    /// across from it on the right, and the spinner in an orbit under the bar.
    pub fn club() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        // the guide that feeds the upper flipper, up on the left
        add((mirrored(244.0), 196.0), (mirrored(268.0), 232.0));
        add((mirrored(268.0), 232.0), (mirrored(270.0), 270.0));
        add((LANE_X, 236.0), (278.0, 262.0));
        add((278.0, 262.0), (LANE_X, 282.0));
        add((262.0, 292.0), (262.0, 322.0));
        Table {
            id: TableId::Club,
            rule: SaucerRule::Bar,
            segments,
            bumpers: CLUB_BUMPERS,
            posts: &CLUB_POSTS,
            saucer: Round { x: 268.0, y: 208.0, r: 8.0 },
            throws: [(-250.0, -90.0), (-190.0, 40.0), (-230.0, -210.0)],
            pull: 0.0,
            spinner_y: 308.0,
            spinner_x: (263.0, 293.0),
            flippers: &ODYSSEY_FLIPPERS,
            funnels: &[LEFT_FUNNEL],
            warps: &[],
            fortress: None,
            squadron: false,
            wall: false,
            record: Some(CLUB_RECORD),
            keyboard: true,
            lair: false,
            gig: false,
        }
    }
}

/// What every table has.
impl Table {
    /// The well on the left, the upper flipper on the right with its guide, and in the middle the dragon over its
    /// half ring of stones.
    pub fn legends() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        add((8.0, 236.0), (24.0, 262.0));
        add((24.0, 262.0), (8.0, 288.0));
        add((244.0, 196.0), (268.0, 232.0));
        add((268.0, 232.0), (270.0, 270.0));
        Table {
            id: TableId::Legends,
            rule: SaucerRule::Well,
            segments,
            bumpers: LEGEND_BUMPERS,
            posts: &LEGEND_POSTS,
            saucer: SAUCER,
            throws: [(250.0, -90.0), (190.0, 40.0), (230.0, -210.0)],
            pull: 0.0,
            spinner_y: 344.0,
            spinner_x: (139.0, 163.0),
            flippers: &FLIPPERS,
            funnels: &[RIGHT_FUNNEL],
            warps: &[],
            fortress: None,
            squadron: false,
            wall: false,
            record: None,
            keyboard: false,
            lair: true,
            gig: false,
        }
    }
}

impl Table {
    /// An upper flipper on each side, the two loudspeakers between them, the dressing room under the drums.
    pub fn stage() -> Table {
        let mut segments = shared();
        let mut add = |a: (f32, f32), b: (f32, f32)| segments.push(Segment { a, b, kind: Kind::Wall });
        for m in [false, true] {
            let x = |x: f32| if m { mirrored(x) } else { x };
            add((x(244.0), 196.0), (x(268.0), 232.0));
            add((x(268.0), 232.0), (x(270.0), 270.0));
        }
        Table {
            id: TableId::Stage,
            rule: SaucerRule::Backstage,
            segments,
            bumpers: STAGE_BUMPERS,
            posts: &STAGE_POSTS,
            saucer: Round { x: MIDDLE, y: 292.0, r: 8.0 },
            throws: [(210.0, -170.0), (-210.0, -170.0), (90.0, -330.0)],
            pull: 0.0,
            spinner_y: 372.0,
            spinner_x: (139.0, 163.0),
            flippers: &ARCADE_FLIPPERS,
            funnels: &[RIGHT_FUNNEL, LEFT_FUNNEL],
            warps: &[],
            fortress: None,
            squadron: false,
            wall: false,
            record: None,
            keyboard: false,
            lair: false,
            gig: true,
        }
    }
}

fn shared() -> Vec<Segment> {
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
    s
}
