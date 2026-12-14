# Changelog

## 0.10.1 (2026-12-15)

- Changing the style of music (G) lets the old piece play until the new one is ready, instead of falling back to the
  tune of the table. Quick presses no longer have every piece composed.
- A fault in the music engine no longer closes the game; a sound player that fails is started again.
- A power cut while saving can no longer lose a best score.
- The table shake no longer leaves a stale column at the edge of the screen; the sparks of a brick take its colour.
- Less memory: the tunes of the tables are kept once.
- The command line refuses unknown options and missing values (`--help` lists them).

## 0.10.0 (2026-12-05)

- A sixth table, **Zero Stage**, a concert: two loudspeakers that thump on the beat and throw a near ball off, a follow
  spot that roams the boards, a gauge of the crowd's hype that calls for an encore (a three ball multiball) when full,
  drums for bumpers, a dressing room, an upper flipper on each side. Its own effects and its own theme, "Soundcheck";
  its games play the Rock style at first.
- **Japanese and Simplified Chinese** (F2, or the language of the system), drawn with the Noto Sans CJK of the system
  (`fonts-noto-cjk`); without it the game stays in French and English. Names of tables and styles stay as they are.

## 0.9.0 (2026-12-05, released within 0.10.0)

- A fifth table, **Zero Legends**, a forest at night: five standing stones to light, which wakes a dragon that sways
  over them and breathes fire down on the ball; three blows (one more each time) win its hoard, a three ball
  multiball. A well that lights a rune, toadstools for bumpers, an upper flipper on the right. Its own effects (the
  stones ring) and its own theme, "The Old Stones"; its games play the Celtic style at first, Folk turns to Celtic
  and Celtic to Rock during a multiball.

## 0.8.1 (2026-12-05, released within 0.10.0)

- Zero Club gets an upper flipper, up on the left, with its guide; the bar moves to the right, across from it.

## 0.8.0 (2026-12-05, released within 0.10.0)

- A fourth table, **Zero Club**, an Art Deco jazz room: a great record that turns and drags the ball (staying on it
  pays a solo), a keyboard of seven keys to light then a jam session to start at the bar (a three ball multiball),
  the bar turning the record the other way, cymbals for bumpers. Its own effects (the keys play a
  blues scale) and its own theme, "Last Call"; its games play the Jazz style at first, and a quiet style turns to
  Funk during a multiball.

## 0.7.0 (2026-12-05, released within 0.10.0)

- A third table, **Zero Arcade**, in big pixels, all of it drawn for this game: a wall of 24 bricks (tougher level
  after level, a three ball bonus stage when it falls), two pipes that cross, a mystery slot with its reel, arcade
  buttons for bumpers, an upper flipper on each side, a countdown at the end. Its own effects and its own theme,
  "Insert Coin"; its games play the Chiptune style at first.

## 0.6.0 (2026-12-05, released within 0.10.0)

- A second table, **Zero Odyssey**, a space opera in a picture house, all of it original: moons for bumpers, a
  fortress behind turning shields, a squadron of ships, a docking bay with a tractor beam, a hyperspace mouth, an upper
  flipper on the left. Three acts, then a multiball finale against the fortress; the credits roll at the end. Its own
  effects and its own theme, "Opening Night"; its games play the Classical style at first.
- The flipper keys on the title choose the table, shown whole and small. Each table keeps its best score and its music.
- The very weakest tap of the plunger could still fall back: it now leaves the lane.

## 0.5.0 (2026-12-05)

- On the Cardputers that have an accelerometer, a knock on the device nudges the table, with the same rules and tilt
  as the nudge keys. I sets how hard it must be, or turns it off. Without the sensor nothing changes.

## 0.4.0 (2026-12-05)

First release.

- The music of the games is now written on the device by the engine of ZeroAIComposer (its release 0.6.1): a new
  synthwave piece from game to game, a techno one for the multiball. G picks one of its 16 styles or ZeroFlipper's own
  "Neon Drain", T asks for another piece. The title keeps "Neon Drain".

## 0.3.1 (not released)

- The upper flipper was seldom reached: a funnel and a rail now lead to it whatever falls down the right side, it is a
  little longer, and it lights up while a ball comes.
- The Z-E-R-O letters were too hard to reach: wider and lower lanes with taller walls, a tooth under the arch, a wider
  lamp; the saucer and each pass of the spinner light a letter too.
- The weakest launch now leaves the lane.

## 0.3.0 (not released)

- A richer table: a third flipper up on the right, a saucer, a spinner in a left orbit, a kickback in the left outlane.
- Rules: two catches in the saucer start a three ball multiball with super jackpots; skill shot on a blinking lamp;
  flippers move the lit lamps; combos; end of ball bonus; nudge (B) and tilt.
- Sound effects, mixed into the tune; S now goes from all sound, to effects alone, to silence.
- Collision effects: shock waves, lightning between bumpers, coloured flashes and side glows, great chrome
  announcements, torn picture on the tilt, red tide at the drain, rays around the sun during the multiball. F turns
  the full screen flashes and the torn picture off; they are never more than three a second.
- The title speaks of the game alone; its tune is now named "Neon Drain".

## 0.2.0 (not released)

- Synthwave pictures. Table: striped setting sun, wire mountains, a floor grid in perspective moving on the beat, neon
  tubes with real halos, chrome lettering, a ball that mirrors the sunset, sparks, shock waves, floating points, a
  flash on the jackpot, a new score bar.
- Title: sunset, palms, shooting stars, moving grid, chrome logo with glints and tracking faults. The demo spirit stays
  (checkered ball, now magenta; sine scroller; copper bar).
- Rules, physics and tune unchanged.

## 0.1.0 (not released)

- First playable version: test table, two flippers, plunger, camera, demo title with its own tune.
