# Changelog

## v1.3.0 - 2026-12-11

### Added

- Real perspective for type: words sit on planes turned in 3D, drawn a letter at a time through a pinhole camera, with extruded block depth.
- The menu words lean into the page, flip in edge-on, swing round to face you when chosen, and the stack tilts toward the pointer.
- Page titles, the contact headline, the works list and the project name, the status plates and buttons all live on tilted planes; buttons and engine cards turn toward the pointer.
- Ransom-note letters are cutout cards that flutter and flip as they land.
- The Loop's combo count, banners, callouts, DAY OVER, results, rank stamp, all-out and finale are drawn in perspective.
- `?bot` fires the all-out when its meter fills.

### Fixed

- The Loop's panel no longer covers the name on the profile page or the titles on phones.

## v1.2.0 - 2026-12-11

### Added

- The Loop: an optional time-loop game over the site, with days, ranks, combos, crits and an all-out attack.
- A skill tree of sixteen skills bought with ink, ending in BREAK THE LOOP.
- Fowlr birds as familiars and echoes that replay your clicks from past days.
- Progress saved in the browser, and a `?bot` autoplayer for testing.

### Changed

- The rewind label moves below the game's day panel while a day is running.

## v1.1.0 - 2026-12-11

### Added

- WebGL2 fallback, so browsers without WebGPU run the full page.
- Cursor ink trail, sparks on clicks into empty space, and idle sway on the menu words.
- The x-ray opens on a live entity and follows the hovered menu word.
- Favicon and social preview image.

### Fixed

- Text with spaces or hyphens measured as wrapped, which misplaced centred labels.
- Phone pages scroll their headers away, and a tapped project scrolls to its card.
- Quick taps on links open them on touch screens.

## v1.0.0 - 2026-12-11

### Added

- The portfolio as a Fowlr game in the browser: menu, works, engine, profile, archive and contact pages.
- Shattering page transitions, rewind, x-ray inspector and live shader presets.
- Portrait layouts for phones, touch scrolling and a plain fallback without WebGPU.
