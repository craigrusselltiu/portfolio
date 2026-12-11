# portfolio

Craig Russell Tiu's portfolio: https://craigrusselltiu.github.io/portfolio/

The page is a game. Every pixel is drawn by [Fowlr](https://github.com/craigrusselltiu), a Rust game
engine I am building, compiled to WebAssembly and drawn through WebGPU. There is no HTML on the
page apart from the canvas, a loader and a plain fallback for browsers without WebGPU.

## Things to try

- **Hover and click** the menu words, or use the arrow keys and Enter.
- **X** toggles the x-ray: every entity and component in the live world. Select one and drag its numbers.
- **Hold R** to rewind. Fowlr snapshots the whole world every frame and plays it backwards.
- **Engine > Live shader** rewrites the backdrop's WGSL and the runtime hot-reloads it.
- **Esc**, Backspace or right-click go back.

## The Loop

An optional time-loop game on top of the site. Click **PLAY** by the clock emblem (or press **L**)
to start a fifteen-second day. Your cursor charges and strikes on its own, about once a second,
at every mark in reach: just point. The marks are cel-shaded 3D solids, and each day brings new ones: darts, splitters,
bombs, phantoms that phase out, a boss called the Warden, treasure chests and jackpots. When the
clock runs out the day rewinds, you get a rank from C up to SSS (the S ranks want nearly every
mark and a combo that hardly breaks), and the ink buys skills on a 3D board of
forty-eight skills in four branches (Strike, Time, Fowl, Fortune), each ending in a capstone on the
rim. Drag the board to turn and tilt it; the wheel zooms.

- **L** starts the next day and **Q** fires the all-out attack when its meter is full.
- **Hold R** (or the tape under the day's panel) to rewind mid-day. Each day has a few seconds of tape; TAPE, RECALL and HOURGLASS give more.
- Ghosts of past days replay your strikes, because Fowlr replays the day deterministically. Fowlr birds, crows, a red moon and stopped time join in as you learn more.
- Learn the four capstones, then break the loop at the core. Progress is saved in your browser; hold the reset button on the board to wipe it.
- Background music starts on the first click or key, with one track each for the site, a day, the
  skill board and the finale. With `site.mp3`, `day.mp3`, `board.mp3` and `finale.mp3` in
  `web/music` it plays those: preloaded, looping, crossfaded and resuming where each left off.
  Without them it streams the Persona 5 soundtrack from its official YouTube uploads through a
  hidden player, which can play ads first. SOUND OFF silences it with the effects.
- `?bot` adds a test autoplayer and `?rich` fills the bank, for trying the board.

## Building

Fowlr is not public yet, so this repository holds the site's source and the built page in `docs/`
(served by GitHub Pages), but not the engine. `Cargo.toml` points at a local checkout of Fowlr's
`web` branch.

```sh
./build.sh release docs   # optimised build into docs/
./build.sh fast dist      # quicker build for testing
```

Needs the nightly toolchain from `rust-toolchain.toml` and `wasm-bindgen-cli` 0.2.130.

## Layout

- `src/lib.rs`: the game: state, page transitions (the shatter), rewind, x-ray, effects.
- `src/pages.rs`: the menu and the five pages, in landscape and portrait layouts.
- `src/game.rs`: The Loop: days, marks, combat, familiars, echoes, the skill tree and its saves.
- `src/gfx.rs`: polygon batches drawn as meshes, text helpers, easing.
- `src/content.rs`: projects, archive, bio.
- `assets/shaders`: the WGSL materials (backdrop, portrait, shards, post).
- `web/index.html`: the page host: asset loading, sound effects (WebAudio), the music player, links, fallback.
- `web/sfx`: the sound effects.

Fonts are under the SIL Open Font License and Apache 2.0; see `assets/fonts/licenses`. Sound effects
are CC0, from Kenney and OpenGameArt; see `web/sfx/CREDITS.txt`.
