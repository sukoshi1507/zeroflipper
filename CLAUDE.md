# ZeroFlipper - working notes (created 2026-12-04)

Pinball asked by the owner with: mmap framebuffer, embedded-graphics Rgb565, evdev crate, 320x600 table with a vertical
camera, 60 FPS with 4 sub-steps, demoscene / Amiga mood, later synthwave (the owner does not want the title to call itself
by the name of the demo genre it borrows from: it speaks of the game). One Cargo package (not the family workspace).

- gh0st.rs is the family copy (screen search adapted: fb.rs maps instead of writing).
- Physics is headless and tested, including a long random run for wall tunnelling. After changing table.rs, measure
  again that every element is reached and that the ball does not stop anywhere.
- The speed cap (850), substep (1/240 s), ball radius (5) and flipper swing go together: raising one can let the ball
  cross a flipper or a wall.
- Pictures: backdrop (with halos) + sun and moving grid per frame + front layer; key colour of the front is 0 (never
  paint pure black there). Moving scenery is stepped at 20 Hz to spare the SPI panel. The ball must stay the brightest
  thing on the table.
- game.rs tells what happened as `Signal`s; render.rs (effects) and audio.rs (sounds) both read them. A new event
  goes: physics `Event` -> game `Cue` -> `react` and `sfx::index`.
- Flashes of the whole screen keep `FLASH_GAP` (photosensitivity) and obey the F key; keep both.
- audio.rs replaces the family's looping player: it must stay short of buffering (latency) and die with the `Mixer`.
- Measured on 2026-12-05 by random play, per ball (before -> after the 0.3.1 geometry): upper flipper visits 1.5 -> 5,
  lamps crossed 1.4 -> 2.3, launches crossing a lamp 12% -> 44%. Small teeth under the arch easily make a pocket where
  the ball sleeps: measure after moving them.
- jukebox.rs: music engine = git dependency on ZeroAIComposer's release 0.6.1 (rev pinned); ZeroAIComposer itself is
  not touched from here. Its cardputer3d rev must stay the same as ours (the test compares the sample rates). If GitHub
  cannot be reached, cargo can read the commit from the sibling clone with `url.<file>.insteadOf` in `GIT_CONFIG_*` and
  `CARGO_NET_GIT_FETCH_WITH_CLI=true`; never write a local path in Cargo.toml.
- The tune's bars and the title's scenes must agree (tested).
- 0.4.0 released on 2026-12-05 after the owner tried it on the device ("parfait"). Publishing: version in Cargo.toml,
  Cargo.lock, app-builder.json and CHANGELOG, `packaging/build-deb.sh`, commit and push on main, tag `vX.Y.Z`, GitHub
  release with the `.deb`.
- imu.rs: **some Cardputers have no IMU** (owner, 2026-12-05): everything must work and look right without it. The
  BMI270 is found by name and read from sysfs (no root; 2.3 ms for three axes on the owner's device). Thresholds
  (4/6/9 m/s²) and the key guard: the owner tried 0.5.0 on the device and found it fine. The direction of a knock is not used: the
  axes are not calibrated (`--imu-log` records them); a knock pushes like the key, one way then the other.
- Not done: M5 Store (share code ZFLP unchecked, it asks for a video).
