# Third parties

ab_glyph (Apache-2.0), embedded-graphics, evdev, libc, memmap2, png (MIT or Apache-2.0);
[zerostack-cardputer3d](https://github.com/sukoshi1507/zerostack-cardputer3d) (MIT). Fonts: the monospaced fonts of
embedded-graphics, and for Japanese and Chinese the Noto Sans CJK installed on the system (SIL Open Font License),
which is read from there and not shipped. Pictures and music are made by this project's code. The checkered bouncing ball is a nod to the
Amiga "Boing" demo; no code or data from it is used.

## The music engine

`zeroaicomposer-core` (MIT), from [ZeroAIComposer](https://github.com/sukoshi1507/zeroaicomposer) 0.6.1, is a git
dependency; it brings its melody network, `network.bin`, into the binary. What that project says of the network
applies here too (copied from its THIRD_PARTY.md):

### The network

`network.bin` was trained by `training/train.py` on pieces written by `training/teacher.py`, both part of this project
(MIT), then fine-tuned by `training/finetune.py` on what 1,968 of these files had to give:

- 1,409 MIDI transcriptions of Game Boy and NES game music gathered by the author, and
- 2,932 scores of **PDMX** (P. Long, Z. Novack, T. Berg-Kirkpatrick, J. McAuley, *PDMX: A Large-Scale Public Domain
  MusicXML Dataset for Symbolic Music Processing*, [arXiv:2409.10831](https://arxiv.org/abs/2409.10831);
  [Zenodo](https://zenodo.org/records/15571083), dataset under CC BY 4.0), picked by genre and tag labels from the
  subset without licence conflict.

The scores of PDMX carry "public domain" or "CC0" labels given by those who uploaded them. **Many of them, in the recent
styles above all, are covers of songs that are protected.** The game music belongs to its composers and publishers
(Nintendo and others), and the transcriptions to whoever made them. No file of any of these is in this repository or in
the package; the project claims no right over that music, and the MIT licence does not cover it. A check for runs of
notes copied from the files found none longer than 12 notes over 1,600 pieces, about what chance gives (see its README).
Names of games, consoles, songs and artists are trademarks or property of their owners; this project is not affiliated
with them. The training uses PyTorch, NumPy and mido, which are not shipped.

The teacher's rules were also guided by counts measured on other collections, listed in that project's file.
