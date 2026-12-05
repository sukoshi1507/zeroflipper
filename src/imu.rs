// SPDX-License-Identifier: MIT
//! Shaking the table for real, on the Cardputers that have an accelerometer (a BMI270): a knock on the device nudges
//! the table, like the nudge keys. **Some Cardputers have none**: then nothing here shows or complains, and the keys
//! remain. The sensor is read from its sysfs files, which need no right, by a thread that lives only while a game is
//! played. Only sudden changes count: how the device is held does not matter.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const DEVICES: &str = "/sys/bus/iio/devices";
const NAME: &str = "bmi270";
/// Pause between two readings (a reading itself takes a couple of milliseconds).
const PERIOD: Duration = Duration::from_millis(10);
/// Readings taken to learn how the device is held before any knock counts.
const WARMUP: u32 = 20;
/// A knock rings: nothing else counts for so long after one.
const REST: Duration = Duration::from_millis(400);
/// Failed readings in a row after which the sensor is given up.
const PATIENCE: u32 = 20;
/// Pressing a key shakes the device too: a knock this long after a key went down or up, or this short before, is the
/// key's.
const KEY_AFTER: Duration = Duration::from_millis(120);
const KEY_BEFORE: Duration = Duration::from_millis(60);

/// How hard a knock must be. Off is the last one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Sense {
    #[default]
    Medium,
    High,
    Off,
    Low,
}

impl Sense {
    /// The sudden change of acceleration that counts, in m/s².
    pub fn threshold(self) -> Option<f32> {
        match self {
            Sense::Low => Some(9.0),
            Sense::Medium => Some(6.0),
            Sense::High => Some(4.0),
            Sense::Off => None,
        }
    }

    pub fn next(self) -> Sense {
        match self {
            Sense::Low => Sense::Medium,
            Sense::Medium => Sense::High,
            Sense::High => Sense::Off,
            Sense::Off => Sense::Low,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Sense::Low => "low",
            Sense::Medium => "medium",
            Sense::High => "high",
            Sense::Off => "off",
        }
    }

    pub fn from_code(c: &str) -> Sense {
        [Sense::Low, Sense::Medium, Sense::High, Sense::Off].into_iter().find(|s| s.code() == c).unwrap_or_default()
    }
}

/// Where the accelerometer is, if there is one.
#[derive(Clone, Debug)]
pub struct Sensor {
    dir: PathBuf,
    /// m/s² for one unit of the raw values.
    scale: f32,
}

fn number(path: &Path) -> Option<f32> {
    fs::read_to_string(path).ok()?.trim().parse().ok()
}

impl Sensor {
    /// Looks for the accelerometer by its name: its number among the devices is not always the same.
    pub fn find(devices: &Path) -> Option<Sensor> {
        fs::read_dir(devices).ok()?.flatten().map(|e| e.path()).find_map(|dir| {
            if fs::read_to_string(dir.join("name")).ok()?.trim() != NAME {
                return None;
            }
            let sensor = Sensor { scale: number(&dir.join("in_accel_scale"))?, dir };
            sensor.read().map(|_| sensor)
        })
    }

    pub fn read(&self) -> Option<[f32; 3]> {
        let axis = |a: &str| number(&self.dir.join(format!("in_accel_{a}_raw"))).map(|v| v * self.scale);
        Some([axis("x")?, axis("y")?, axis("z")?])
    }
}

/// Finds the knocks in the readings: what moves away at once from what was just felt.
#[derive(Debug)]
pub struct Detector {
    threshold: f32,
    usual: [f32; 3],
    seen: u32,
    last: Option<Instant>,
}

impl Detector {
    pub fn new(threshold: f32) -> Detector {
        Detector { threshold, usual: [0.0; 3], seen: 0, last: None }
    }

    /// One reading: the sudden change on each axis if it is a knock.
    pub fn feed(&mut self, a: [f32; 3], at: Instant) -> Option<[f32; 3]> {
        if self.seen == 0 {
            self.usual = a;
        }
        self.seen = self.seen.saturating_add(1);
        let jolt = [a[0] - self.usual[0], a[1] - self.usual[1], a[2] - self.usual[2]];
        // follows the way the device is held within a few tenths of a second
        for (u, j) in self.usual.iter_mut().zip(jolt) {
            *u += j * 0.15;
        }
        let strong = jolt.iter().map(|j| j * j).sum::<f32>().sqrt() >= self.threshold;
        if !strong || self.seen <= WARMUP || self.last.is_some_and(|l| at.duration_since(l) < REST) {
            return None;
        }
        self.last = Some(at);
        Some(jolt)
    }
}

/// Whether a knock felt at `knock` is only the key that moved at `key`.
pub fn of_a_key(knock: Instant, key: Option<Instant>) -> bool {
    key.is_some_and(|k| if k <= knock { knock - k < KEY_AFTER } else { k - knock < KEY_BEFORE })
}

fn watch(sensor: &Sensor, threshold: f32, stop: &AtomicBool, lost: &AtomicBool, knocks: &Sender<Instant>) {
    let mut detector = Detector::new(threshold);
    let mut failed = 0;
    while !stop.load(Ordering::Relaxed) {
        match sensor.read() {
            Some(a) => {
                failed = 0;
                let at = Instant::now();
                if detector.feed(a, at).is_some() && knocks.send(at).is_err() {
                    return;
                }
            }
            None => {
                failed += 1;
                if failed >= PATIENCE {
                    return lost.store(true, Ordering::Relaxed);
                }
            }
        }
        std::thread::sleep(PERIOD);
    }
}

/// The sensor being listened to; dropping it ends the listening.
pub struct Listening {
    pub sense: Sense,
    stop: Arc<AtomicBool>,
    lost: Arc<AtomicBool>,
    knocks: Receiver<Instant>,
    /// A knock waiting to be told apart from a key.
    waiting: Option<Instant>,
}

impl Listening {
    /// None if `sense` is off.
    pub fn start(sensor: &Sensor, sense: Sense) -> Option<Listening> {
        let threshold = sense.threshold()?;
        let (stop, lost) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
        let (send, knocks) = channel();
        let (sensor, s, l) = (sensor.clone(), stop.clone(), lost.clone());
        std::thread::spawn(move || watch(&sensor, threshold, &s, &l, &send));
        Some(Listening { sense, stop, lost, knocks, waiting: None })
    }

    /// The sensor stopped answering.
    pub fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Whether a knock of the player has come; `key` is when a key last moved.
    pub fn knocked(&mut self, now: Instant, key: Option<Instant>) -> bool {
        if let Some(at) = self.knocks.try_iter().last() {
            self.waiting = Some(at);
        }
        match self.waiting {
            // the event of the key may come a little after its shock: wait for it
            Some(at) if of_a_key(at, key) => {
                self.waiting = None;
                false
            }
            Some(at) if now.duration_since(at) >= KEY_BEFORE => {
                self.waiting = None;
                true
            }
            _ => false,
        }
    }
}

impl Drop for Listening {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree like that of sysfs, holding another sensor and, if asked, the accelerometer.
    fn tree(tag: &str, accelerometer: bool) -> PathBuf {
        let root = std::env::temp_dir().join(format!("zeroflipper-imu-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let put = |dir: &str, file: &str, text: &str| {
            fs::create_dir_all(root.join(dir)).unwrap();
            fs::write(root.join(dir).join(file), text).unwrap();
        };
        put("iio:device0", "name", "m5ioe1\n");
        if accelerometer {
            put("iio:device3", "name", "bmi270\n");
            put("iio:device3", "in_accel_scale", "0.002394\n");
            for (a, v) in [("x", "-3920"), ("y", "934"), ("z", "-215")] {
                put("iio:device3", &format!("in_accel_{a}_raw"), v);
            }
        }
        root
    }

    #[test]
    fn a_cardputer_without_the_sensor_has_none_and_nothing_fails() {
        let root = tree("without", false);
        assert!(Sensor::find(&root).is_none());
        assert!(Sensor::find(&root.join("not-there")).is_none());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_sensor_is_found_by_its_name_and_given_up_when_it_stops_answering() {
        let root = tree("with", true);
        let sensor = Sensor::find(&root).unwrap();
        assert!((sensor.read().unwrap()[0] + 9.38).abs() < 0.01);
        assert!(Listening::start(&sensor, Sense::Off).is_none());
        let listening = Listening::start(&sensor, Sense::Medium).unwrap();
        assert!(!listening.lost());
        fs::remove_dir_all(root).unwrap();
        let start = Instant::now();
        while !listening.lost() {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(PERIOD);
        }
    }

    #[test]
    fn a_knock_counts_once_and_a_slow_move_never() {
        let mut d = Detector::new(6.0);
        let start = Instant::now();
        let at = |n: u32| start + PERIOD * n;
        // turned slowly from flat to upright: never a knock
        for n in 0..300 {
            let angle = n as f32 / 300.0 * std::f32::consts::FRAC_PI_2;
            assert!(d.feed([9.81 * angle.sin(), 0.0, 9.81 * angle.cos()], at(n)).is_none(), "{n}");
        }
        let jolt = d.feed([9.81, 11.0, 0.0], at(300)).unwrap();
        assert!(jolt[1] > 10.0 && jolt[0].abs() < 1.0);
        assert!(d.feed([9.81, -11.0, 0.0], at(302)).is_none(), "it rings");
        for n in 303..400 {
            d.feed([9.81, 0.0, 0.0], at(n));
        }
        assert!(d.feed([9.81, 0.0, 8.0], at(400)).is_some());
        // right at the start, while the way it is held is not known
        assert!(Detector::new(6.0).feed([0.0, 20.0, 0.0], start).is_none());
    }

    #[test]
    fn the_shock_of_a_key_is_not_a_knock() {
        let t = Instant::now() + Duration::from_secs(1);
        let ms = Duration::from_millis;
        assert!(of_a_key(t, Some(t - ms(80))) && of_a_key(t, Some(t + ms(30))));
        assert!(!of_a_key(t, Some(t - ms(300))) && !of_a_key(t, Some(t + ms(200))) && !of_a_key(t, None));
        let (send, knocks) = channel();
        let mut l = Listening { sense: Sense::Medium, stop: Arc::default(), lost: Arc::default(), knocks, waiting: None };
        send.send(t).unwrap();
        assert!(!l.knocked(t + ms(10), None), "not yet");
        assert!(l.knocked(t + ms(70), None) && !l.knocked(t + ms(80), None));
        send.send(t).unwrap();
        assert!(!l.knocked(t + ms(10), None));
        assert!(!l.knocked(t + ms(70), Some(t + ms(40))) && !l.knocked(t + ms(90), None));
    }

    #[test]
    fn the_levels_go_round_and_are_kept_by_name() {
        let mut s = Sense::default();
        for _ in 0..4 {
            assert_eq!(Sense::from_code(s.code()), s);
            s = s.next();
        }
        assert_eq!(s, Sense::Medium);
        assert!(Sense::Low.threshold() > Sense::High.threshold() && Sense::Off.threshold().is_none());
    }
}
