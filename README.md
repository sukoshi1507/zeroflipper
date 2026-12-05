# ZeroFlipper

A neon synthwave pinball for the M5Stack CardputerZero, Rust (std), no display server: the picture is built in memory
with `embedded-graphics` (RGB565, 320x170) and copied to the memory-mapped framebuffer; keys come from `evdev`. Striped
sunset, neon table over a floor in perspective, chrome lettering, synthesised effects, and music written on the device
by the engine of [ZeroAIComposer](https://github.com/sukoshi1507/zeroaicomposer).

*En français :* un flipper pour le Cardputer Zero. **Z** et **M** pour les raquettes, **Espace** maintenu puis lâché
pour lancer, **B** pour secouer le plateau (ou un coup sur l’appareil, s’il a un capteur de mouvement), **H** pour l'aide, **P** pour la pause, **S** pour le son, **F** pour
les flashs, **F2** pour la langue.

![title](screenshot/title.png) ![multiball](screenshot/multiball.png)
![saucer](screenshot/top.png) ![jackpot](screenshot/jackpot.png)

## Keys

| Key | What it does |
|---|---|
| Z, Left (Fn+Z), Ctrl | left flipper |
| M, N, C, Right | the two right flippers |
| Space, Enter | start; hold to draw the plunger, release to launch |
| B, V, Up | nudge the table; three in a row tilt it |
| knock on the device | the same, on the Cardputers that have a motion sensor (some have none) |
| I | how hard the knock must be: firm, normal, light, off |
| P | pause |
| H (or Fn+H) | help (the title), and back |
| S | all sound / effects only / silence |
| G | kind of music of the games: "Neon Drain" or one of 16 styles (synthwave at first) |
| T | another piece of music |
| F | full screen flashes on / off |
| F2 | French / English |
| Esc | back to the title, then quit |
| Print screen | saves `~/Pictures/Screenshots` |

## Rules

3 balls, 8 second ball saver. The values below are multiplied by the multiplier.

| | |
|---|---|
| Bumpers / slingshots | 100 / 50 |
| Drop targets | 500; all six down: jackpot 10 000. The left three also arm the kickback again |
| Z-E-R-O letters | 250 through a top lane; the saucer and each pass of the spinner light one too. All four: multiplier up (to x5, until the ball is lost). Each flipper stroke moves them |
| Skill shot | the lamp that blinks at the launch, if it is the first one crossed: 5 000 |
| Spinner (left orbit) | 30 a half turn |
| Saucer (left hole) | 1 000 and a lock; the second lock starts the multiball |
| Multiball | three balls, 12 second saver; the saucer pays the super jackpot, 25 000 |
| Combos | spinner, saucer, lamps chained within 5 seconds |
| Kickback | throws a ball back out of the left outlane, once until armed again |
| End of ball | bonus for what was hit |

## Music

The title plays "Neon Drain", ZeroFlipper's own tune. The games play pieces written on the device by
`zeroaicomposer-core`: its network writes the melody, its band and synthesiser play it. They are composed aside, at low
priority; "Neon Drain" serves until the first one is ready. A new piece from game to game, and a techno one (phonk if
the games already play techno) while the multiball lasts. The network and what it was trained on: see
[THIRD_PARTY.md](THIRD_PARTY.md).

## Inside

| File | |
|---|---|
| `src/table.rs` | the table, 320x600: walls, rubbers, targets, bumpers, lamps, saucer, spinner, flippers |
| `src/physics.rs` | 60 frames a second, 4 sub-steps each: gravity, walls, balls together, bumpers, flippers, saucer |
| `src/game.rs` | rules, plunger, multiball, tilt, vertical camera clamped to the table; tells what happened |
| `src/input.rs` | `evdev`, non-blocking, presses and releases, no grab |
| `src/fb.rs` | memory-mapped framebuffer; only changed rows are copied |
| `src/synthwave.rs` | the shared scenery: palette, sun, mountains, grid, neon, palms, chrome |
| `src/render.rs`, `src/title.rs` | table and its effects, title |
| `src/tune.rs`, `src/jukebox.rs` | the own tune; the pieces composed by the engine |
| `src/sfx.rs`, `src/audio.rs` | effects, the mixer that plays music and effects |
| `src/main.rs` | the loop |

## Build and try

    mise x rust@stable -- cargo test --release
    mise x rust@stable -- packaging/build-deb.sh     # dist/ZeroFlipper_<version>_rev1_arm64.deb

On the device: `sudo apt install ./ZeroFlipper_0.5.0_rev1_arm64.deb`. To see what a picture costs there, run
`/usr/bin/zeroflipper --stats` from a shell (with the launcher stopped or not drawing).

Without a device:

    target/release/zeroflipper --png out.png --scene play --at 8     # an automatic player, then the picture
    target/release/zeroflipper --demo-wav tune.wav
    target/release/zeroflipper --sfx-wav effects.wav
    target/release/zeroflipper --imu-log 20          # on the device: readings of the accelerometer, knocks marked
    target/release/zeroflipper --music-wav piece.wav --genre 9 --seed 3
    target/release/zeroflipper --bench

## On Gh0st OS and stock firmware

The screen is `$LV_LINUX_FBDEV_DEVICE`, else `/dev/fb_lcd`, else a 320x170 framebuffer, else `/dev/fb0`: the number of
the panel's framebuffer changes between setups. The keyboard is `$LV_LINUX_KEYBOARD_DEVICE`, else the internal one, and
is never grabbed. SIGTERM saves the best score and leaves; another app in front pauses the game. Without a key for two
minutes the title freezes and a waiting ball pauses the game. Files written: `~/.config/zeroflipper/` (language, sound, flashes, genre, sensor),
`~/.local/share/zeroflipper/highscore`. No network, no root.

## Not there yet

Japanese and Chinese, ramps, missions, a second table.

## Licence

MIT.
