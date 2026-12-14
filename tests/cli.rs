// SPDX-License-Identifier: MIT
//! The program from outside, without a screen or a keyboard.

use std::path::PathBuf;
use std::process::Command;

fn run(args: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_zeroflipper")).args(args).env_remove("LANG").output().unwrap().status.success()
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("zeroflipper-cli-{}-{name}", std::process::id()))
}

#[test]
fn a_picture_and_the_effects_are_written_and_mistakes_are_refused() {
    let (png, wav) = (scratch("a.png"), scratch("a.wav"));
    assert!(run(&["--png", png.to_str().unwrap(), "--scene", "play", "--at", "1", "--lang", "en"]));
    let picture = std::fs::read(&png).unwrap();
    assert!(picture.starts_with(b"\x89PNG\r\n\x1a\n") && picture.len() > 1000);
    assert!(run(&["--sfx-wav", wav.to_str().unwrap()]));
    let sound = std::fs::read(&wav).unwrap();
    assert!(sound.starts_with(b"RIFF") && sound.len() > 100_000);
    for mistake in [&["--png"][..], &["--unknown"], &["--png", "a.png", "--scene", "typo"]] {
        assert!(!run(mistake), "{mistake:?}");
    }
    let _ = (std::fs::remove_file(png), std::fs::remove_file(wav));
}
