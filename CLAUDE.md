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
- Tables (0.6.0): table.rs holds them as data (`Table::of`); the bottom and the Z E R O lanes are shared and tuned,
  do not change them for one table. A new table: `TableId`, its `Table`, its pictures (space.rs for Odyssey, render.rs
  for Neon), its rules in `Game::handle`, its tune in tune.rs, a case in chooser.rs. The owner wants tables that differ
  really, pictures first and elements too; agreed plan: one family of styles per later table (Arcade, Club, Légendes,
  Scène).
- Zero Odyssey evokes space opera and the picture house; **nothing from Star Wars** or any film (names, shapes, yellow
  crawl, laser swords, tunes). Keep it that way.
- Zero Arcade (0.7.0): same rule, nothing from any game (no known characters, no green pipes, own sprites). A brick
  struck pops the ball off, or it would rest on the wall. Measured by random play per ball: bricks 14, pipes 1.6, slot
  0.8; a wall cleared 0.8 times a game; no resting place.
- Zero Club (0.8.0): the record drags by `GRIP`; keep it weak enough that no ball hangs on it against the slope
  (tested from several places, both ways). The keyboard only arms the jam and the bar starts it: with the keys alone it
  came 0.54 times a ball; now, by random play per ball: keys 17, solo 0.4, bar 0.3, jam 0.14; no resting place.
- 0.8.1: the owner missed an upper flipper on the Club. Up on the left with the guide of Odyssey, the bar moved to the
  right. Measured per ball: upper visits 4.8, keys 19, solo 0.5, bar 0.54, jam 0.2; no resting place.
- Zero Legends (0.9.0): stones and dragon (`Table::lair`, `STONES`, `dragon()`; the dragon is solid only while
  `World::awake`). Measured per ball: stones 9.4, wakes 0.36, blows 0.72, dragons beaten 0.17, well 0.54, upper visits
  7.2; no resting place. The next table of the plan is Scène (Rock, Funk, Hip-Hop, Reggae), the last.
- Zero Stage (0.10.0): `Table::gig`. Measured per ball: speakers 5.5, spot 4.2, dressing room 0.5, encore 0.27; no
  resting place. With the spinner giving 4 hype the encore came too often; it gives 2. All the planned tables are done.
- Languages (0.10.0): code carries French and English (`Lang::pick`); Japanese and Chinese are looked up from the
  English in i18n.rs (a test reads every file of src/ and refuses a `pick` that is not two
  literals). cjk.rs draws them from the system's Noto Sans CJK (family convention), never required. The
  translations are Claude's; the owner reported on 2026-12-05 that their proofreading is OK. 0.10.0 is considered
  final for the time being. Letter widths differ: use `Font::width`/`advance`.
- A flipper obeys the key of the side it hangs on (its `side`); `Table::funnels` lists the areas of the upper ones.
- Measured by random play on Odyssey, per ball: ships 2.6, shields 2.9, jumps 1.2, dock 0.8, core 1.0, acts 0.54;
  17% of games reach a finale; no resting place. The beam must stay on its side of the lane wall.
- 0.10.0 released on 2026-12-05 (it carries 0.6.0 to 0.9.0, never released on their own).
- Since 0.10.1: a table's pictures and colours are one `Dress` in render.rs and its hole one `SaucerRule` in table.rs;
  shared painting is in table_paint.rs. CI runs fmt, clippy (`-D warnings`), tests and the arm64 build.
- To check a change of the drawing: `--png` of every scene before and after, the pictures are deterministic.
- M5 Store: 0.10.0 is listed (CardputerZero/packages#1399); an update is `~/AppBuilder/czdev publish --deb` from the
  root, with the `GIT_CONFIG_*` HTTPS rewrite (see ../zerotag/CLAUDE.md), and merges by itself.
