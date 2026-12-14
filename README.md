# ZeroFlipper

A pinball with six tables for the M5Stack CardputerZero, born synthwave, Rust (std), no display server: the picture is built in memory
with `embedded-graphics` (RGB565, 320x170) and copied to the memory-mapped framebuffer; keys come from `evdev`. Striped
sunset, neon table over a floor in perspective, chrome lettering, synthesised effects, and music written on the device
by the engine of [ZeroAIComposer](https://github.com/sukoshi1507/zeroaicomposer).

*En français :* un flipper pour le Cardputer Zero. **Z** et **M** pour les raquettes, **Espace** maintenu puis lâché
pour lancer, **B** pour secouer le plateau (ou un coup sur l’appareil, s’il a un capteur de mouvement), **H** pour l'aide, **P** pour la pause, **S** pour le son, **F** pour
les flashs, **F2** pour la langue (français,
anglais, japonais, chinois simplifié).

![title](screenshot/title.png) ![multiball](screenshot/multiball.png)
![saucer](screenshot/top.png) ![jackpot](screenshot/jackpot.png)

## Keys

| Key | What it does |
|---|---|
| Z, Left (Fn+Z), Ctrl | left flipper |
| M, N, C, Right | right flipper(s) |
| Space, Enter | start; hold to draw the plunger, release to launch |
| B, V, Up | nudge the table; three in a row tilt it |
| knock on the device | the same, on the Cardputers that have a motion sensor (some have none) |
| I | how hard the knock must be: firm, normal, light, off |
| P | pause |
| H (or Fn+H) | help (the title), and back |
| S | all sound / effects only / silence |
| Z / M on the title | choose the table |
| G | kind of music of the games: "Neon Drain" or one of 16 styles (synthwave at first) |
| T | another piece of music |
| F | full screen flashes on / off |
| F2 | French, English, Japanese, Simplified Chinese |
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

## Tables

**Neon**: synthwave, a saucer on the left whose second catch starts a three ball multiball, an upper flipper on the
right.

**Zero Odyssey**: a space opera in three acts. Act I, shoot down the three ships of the squadron. Act II, two jumps
through the hyperspace mouth on the right. Act III, break the three shields turning round the fortress, then hit its
core: the finale, a three ball multiball where the core pays 25000. Then the next episode. The docking bay draws the
ball in, pays, lights a letter and arms the kickback. The upper flipper is up on the left, worked by the left key.

**Zero Arcade**: big pixels. Break the wall of 24 bricks: it opens a three ball bonus stage where bricks pay double,
then comes back tougher at the next level. The two pipes take a rising ball and let it out at the top of the other side.
The slot under the wall gives a surprise: points, the multiplier, the kickback or a bomb that fells a row. An upper
flipper on each side, each worked by the key of its side.

**Zero Club**: an Art Deco jazz room. The record in the middle turns and takes the ball with it; stay on it long enough
for a solo. Roll over the seven piano keys to light them all, then send the ball to the bar: the jam session starts, a
three ball multiball where every key pays. Otherwise a round at the bar turns the record the other way. The upper
flipper is up on the left, worked by the left key, across from the bar.

**Zero Legends**: a forest at night. Strike the five standing stones to light their runes (the well on the left lights
one too): the dragon wakes and sways above them, and every few seconds breathes fire that drives the ball down. Strike
it three times, one more for each dragon already beaten, to win its hoard: a three ball multiball where the stones pay.
The upper flipper is on the right.

**Zero Stage**: a concert. Everything pleases the crowd a little, and the follow spot, the loudspeakers and the
dressing room a lot: fill the gauge on the left and it calls for an encore, a three ball multiball. The loudspeakers
thump every two seconds and throw off a ball that sits near them. An upper flipper on each side.

![choose](screenshot/choose.png) ![odyssey](screenshot/odyssey.png) ![arcade](screenshot/arcade.png) ![club](screenshot/club.png)
![legends](screenshot/legends.png) ![stage](screenshot/stage.png)
![japanese](screenshot/japanese.png) ![chinese](screenshot/chinese.png)

Everything on these tables is drawn and composed for this game: they borrow genres, nothing from any film or game.

## Languages

French, English, Japanese and Simplified Chinese. The last two are drawn with `fonts-noto-cjk`
(`sudo apt install fonts-noto-cjk` if the system does not have it). Their texts are all in `src/i18n.rs`; corrections
from native speakers are welcome.

## Music

The title plays "Neon Drain", ZeroFlipper's own tune; Zero Odyssey has its own, "Opening Night", and plays the
Classical style of the engine at first; Zero Arcade has "Insert Coin" and plays Chiptune; Zero Club has "Last Call"
and plays Jazz; Zero Legends has "The Old Stones" and plays Celtic; Zero Stage has "Soundcheck" and plays Rock. The games play pieces written on the device by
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
| `src/space.rs`, `src/arcade.rs`, `src/club.rs`, `src/legends.rs`, `src/stage.rs`, `src/chooser.rs` | the pictures of Zero Odyssey, Arcade, Club, Legends and Stage; the choice of the table |
| `src/tune.rs`, `src/jukebox.rs` | the own tune; the pieces composed by the engine |
| `src/sfx.rs`, `src/audio.rs` | effects, the mixer that plays music and effects |
| `src/table_paint.rs` | what every table paints the same way |
| `src/main.rs` | the loop |
| `src/cli.rs`, `src/capture.rs`, `src/bench.rs` | the command line, screenshots and sound files, measurements |

## Build and try

    mise x rust@stable -- cargo test --release
    mise x rust@stable -- packaging/build-deb.sh     # dist/ZeroFlipper_<version>_rev1_arm64.deb

On the device: `sudo apt install ./ZeroFlipper_0.10.1_rev1_arm64.deb`. To see what a picture costs there, run
`/usr/bin/zeroflipper --stats` from a shell (with the launcher stopped or not drawing).

Without a device:

    target/release/zeroflipper --png out.png --scene play --at 8     # an automatic player, then the picture
    target/release/zeroflipper --demo-wav tune.wav
    target/release/zeroflipper --sfx-wav effects.wav
    target/release/zeroflipper --imu-log 20          # on the device: readings of the accelerometer, knocks marked
    target/release/zeroflipper --music-wav piece.wav --genre 9 --seed 3
    target/release/zeroflipper --bench
    target/release/zeroflipper --help

`tools/make_icon.py` renders the icons from `assets/logo/zeroflipper.svg` (it needs `rsvg-convert`).

## On Gh0st OS and stock firmware

The screen is `$LV_LINUX_FBDEV_DEVICE`, else `/dev/fb_lcd`, else a 320x170 framebuffer, else `/dev/fb0`: the number of
the panel's framebuffer changes between setups. The keyboard is `$LV_LINUX_KEYBOARD_DEVICE`, else the internal one, and
is never grabbed. SIGTERM saves the best score and leaves; another app in front pauses the game. Without a key for two
minutes the title freezes and a waiting ball pauses the game. Files written: `~/.config/zeroflipper/` (language, sound, flashes, genre, sensor, table),
`~/.local/share/zeroflipper/highscore`. No network, no root.

## Not there yet

Ramps and missions.

## Licence

MIT.
