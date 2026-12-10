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

An optional time-loop game on top of the site. Click **THE LOOP** panel (or press **L**) to start
a day: masks, clocks and gold blots crawl over the page, and you strike them for ink. When the
clock runs out the day rewinds, you get a rank, and the ink buys skills (**T** opens the tree):
sharper strikes, crits, chains, longer days, Fowlr birds that fight for you, and echoes of past
days that replay your old clicks. Echoes work because Fowlr replays the day deterministically.

- **L** starts the next day, **Q** fires the all-out attack when its meter is full, **T** opens the tree.
- **R** still rewinds mid-day; with PARADOX the ink you earned survives it.
- Buy **BREAK THE LOOP** to end it. Progress is saved in your browser; hold the reset button in the tree to wipe it.
- `?bot` adds a test autoplayer that strikes for you.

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
- `web/index.html`: the page host: asset loading, sound (WebAudio), links, fallback.

Fonts are under the SIL Open Font License and Apache 2.0; see `assets/fonts/licenses`.
