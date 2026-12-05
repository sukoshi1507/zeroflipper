// SPDX-License-Identifier: MIT
//! The keyboard, read through the `evdev` crate without blocking: presses and releases of the flipper and plunger keys,
//! and one-shot actions. The device is the launcher's (`LV_LINUX_KEYBOARD_DEVICE`), else the internal keyboard under its
//! stable names, else any keyboard found. It is never grabbed: Gh0st OS must keep seeing Esc, Tab and Fn+K.

use evdev::{Device, EventSummary, KeyCode};
use std::os::fd::{AsRawFd, RawFd};
use std::path::PathBuf;

/// On the CardputerZero the arrows need Fn, so the bottom row works too: Z on the left, C, N or M on the right.
pub const LEFT: [KeyCode; 3] = [KeyCode::KEY_Z, KeyCode::KEY_LEFT, KeyCode::KEY_LEFTCTRL];
pub const RIGHT: [KeyCode; 4] = [KeyCode::KEY_M, KeyCode::KEY_N, KeyCode::KEY_C, KeyCode::KEY_RIGHT];
pub const NUDGE: [KeyCode; 3] = [KeyCode::KEY_B, KeyCode::KEY_V, KeyCode::KEY_UP];
pub const PLUNGER: [KeyCode; 3] = [KeyCode::KEY_SPACE, KeyCode::KEY_ENTER, KeyCode::KEY_KPENTER];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Space or Enter went down.
    Go,
    Back,
    Help,
    Pause,
    Sound,
    Flashes,
    /// Another piece of music.
    NewTune,
    /// The next kind of music.
    Genre,
    /// The next sensitivity of the shake sensor, if there is one.
    Sensor,
    Language,
    Screenshot,
}

fn action(code: KeyCode) -> Option<Action> {
    Some(match code {
        KeyCode::KEY_SPACE | KeyCode::KEY_ENTER | KeyCode::KEY_KPENTER => Action::Go,
        KeyCode::KEY_ESC => Action::Back,
        KeyCode::KEY_H | KeyCode::KEY_HELP => Action::Help,
        KeyCode::KEY_P => Action::Pause,
        KeyCode::KEY_S => Action::Sound,
        KeyCode::KEY_F => Action::Flashes,
        KeyCode::KEY_T => Action::NewTune,
        KeyCode::KEY_G => Action::Genre,
        KeyCode::KEY_I => Action::Sensor,
        KeyCode::KEY_F2 => Action::Language,
        KeyCode::KEY_SYSRQ => Action::Screenshot,
        _ => return None,
    })
}

/// Which keys are down, and what happened since the last frame.
#[derive(Debug, Default)]
pub struct Keys {
    held: Vec<KeyCode>,
    /// Went down since the last frame: a tap shorter than a frame still counts for one.
    tapped: Vec<KeyCode>,
    pub actions: Vec<Action>,
    /// When a key last went down or up.
    pub moved: Option<std::time::Instant>,
}

impl Keys {
    /// One key event: `value` 1 for a press, 0 for a release, 2 for the keyboard's auto-repeat (ignored).
    pub fn event(&mut self, code: KeyCode, value: i32) {
        if value != 2 {
            self.moved = Some(std::time::Instant::now());
        }
        match value {
            1 => {
                if !self.held.contains(&code) {
                    self.held.push(code);
                    self.tapped.push(code);
                    self.actions.extend(action(code));
                }
            }
            0 => {
                if self.held.contains(&code) {
                    self.held.retain(|k| *k != code);
                } else {
                    // a release without its press (the Fn layer changed under the finger): let the whole group go,
                    // rather than leave a flipper stuck up
                    for group in [&LEFT[..], &RIGHT[..], &PLUNGER[..], &NUDGE[..]] {
                        if group.contains(&code) {
                            self.held.retain(|k| !group.contains(k));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn down(&self, group: &[KeyCode]) -> bool {
        self.held.iter().chain(&self.tapped).any(|k| group.contains(k))
    }

    pub fn pressed(&self, group: &[KeyCode]) -> bool {
        self.tapped.iter().any(|k| group.contains(k))
    }

    /// The frame has seen the presses.
    pub fn seen(&mut self) {
        self.tapped.clear();
    }
}

fn open(path: PathBuf) -> Option<Device> {
    let d = Device::open(path).ok()?;
    d.set_nonblocking(true).ok()?;
    Some(d)
}

pub fn discover() -> Vec<Device> {
    let env = std::env::var_os("LV_LINUX_KEYBOARD_DEVICE").filter(|p| !p.is_empty()).map(PathBuf::from);
    let stable = ["/dev/input/cardputer-zero-internal", "/dev/input/by-path/platform-3f804000.i2c-event"];
    if let Some(d) = env.into_iter().chain(stable.map(PathBuf::from)).find_map(open) {
        return vec![d];
    }
    evdev::enumerate()
        .map(|(path, _)| path)
        .filter_map(open)
        .filter(|d| d.supported_keys().is_some_and(|k| k.contains(KeyCode::KEY_Z) && k.contains(KeyCode::KEY_SPACE)))
        .collect()
}

pub fn descriptors(devices: &[Device]) -> impl Iterator<Item = RawFd> + '_ {
    devices.iter().map(AsRawFd::as_raw_fd)
}

/// Reads all that is waiting; true if anything was a key.
pub fn read(devices: &mut Vec<Device>, keys: &mut Keys) -> bool {
    let mut any = false;
    devices.retain_mut(|d| loop {
        match d.fetch_events() {
            Ok(events) => {
                for e in events {
                    if let EventSummary::Key(_, code, value) = e.destructure() {
                        keys.event(code, value);
                        any = true;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return true,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return false, // the device went away
        }
    });
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_holds_until_the_release_and_repeats_change_nothing() {
        let mut k = Keys::default();
        k.event(KeyCode::KEY_Z, 1);
        k.event(KeyCode::KEY_Z, 2);
        assert!(k.down(&LEFT) && k.pressed(&LEFT) && !k.down(&RIGHT));
        k.seen();
        assert!(k.down(&LEFT) && !k.pressed(&LEFT));
        k.event(KeyCode::KEY_M, 1);
        k.event(KeyCode::KEY_Z, 0);
        assert!(!k.down(&LEFT) && k.down(&RIGHT), "both flippers are independent");
    }

    #[test]
    fn a_tap_shorter_than_a_frame_is_not_lost() {
        let mut k = Keys::default();
        k.event(KeyCode::KEY_SPACE, 1);
        k.event(KeyCode::KEY_SPACE, 0);
        assert!(k.down(&PLUNGER) && k.pressed(&PLUNGER));
        assert_eq!(k.actions, [Action::Go]);
        k.seen();
        assert!(!k.down(&PLUNGER));
    }

    #[test]
    fn a_release_under_another_name_does_not_leave_a_flipper_up() {
        let mut k = Keys::default();
        k.event(KeyCode::KEY_LEFT, 1);
        k.seen();
        k.event(KeyCode::KEY_Z, 0);
        assert!(!k.down(&LEFT));
    }
}
