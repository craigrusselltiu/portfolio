# Changelog

## v1.5.4 - 2026-12-11

### Added

- Music from files: with `site.mp3`, `day.mp3`, `board.mp3` and `finale.mp3` in `web/music`, the background music plays from those instead of YouTube, preloaded, looping, crossfaded and resuming where each left off, with no ads.

## v1.5.3 - 2026-12-11

### Changed

- Music is background only: the NOW PLAYING card, HIDE and the MUSIC button are gone, and phones play it too. SOUND OFF silences it.

### Fixed

- Music starting muted. The player is made on the first click or key instead of with the page, which had left the browser allowing it only silent playback.

## v1.5.2 - 2026-12-11

### Fixed

- Music no longer starts muted. When YouTube falls back to muted playback, the page unmutes it as the track starts and again on every click or key.

## v1.5.1 - 2026-12-11

### Changed

- A new portrait, cut out from its background and shown whole: inked and halftoned as before, now ringed in paper and ink, chased by swaying red and cyan echoes, crossed by a sweep of light, with a glint off the glasses. The link preview shows it too.
- The music player loads with the page and cues its track, so the music starts the moment the first click or key allows it.
- Sound effects play at half their previous volume.

## v1.5.0 - 2026-12-11

### Added

- Music: the Persona 5 soundtrack from its official YouTube uploads, in a NOW PLAYING card. Each part of the site has its track (Wake Up, Get Up, Get Out There; Last Surprise; Beneath the Mask; Life Will Change), crossfaded, and each resumes where it left off. HIDE stops it; phones start with it folded into a MUSIC button.
- A strike you can see coming: a reticle whose ring fills and whose three fangs close in as the strike charges, then an impact star, speed lines, crossed cuts and bolts to every mark hit.
- Streaking spark particles on every strike, kill and high rank, with more shake, flash and hit-stop.
- Ranks S+, SS and SSS, with bigger stamps, sparks and a gong.

### Changed

- Sound effects are recorded CC0 samples from Kenney and OpenGameArt instead of synthesised tones, layered and pitched at play time, through a compressor and a short room. Hits climb in pitch as a combo grows.
- A day lasts 15 seconds (5 more per LONGER DAY level), with spawns, bosses, chests, crows, Freeze Frame and Golden Hour retimed to fit, and marks paying double ink.
- The cursor strikes about once a second for 2 damage instead of 2.6 times a second for 1. EDGE adds 2 damage per level.
- S rank now needs 85% of the marks and a combo about as long as the day's marks; it used to need only the marks.

## v1.4.0 - 2026-12-11

### Added

- The Loop's marks are cel-shaded 3D solids with ink outlines, drop shadows, coloured halos and eyes that follow the cursor.
- New marks, arriving day by day: darts, splitters that burst into three, bombs that blow up their neighbours, phantoms that phase out, the Warden (a boss with a health bar), treasure chests and shimmering jackpots.
- Rewind works during a day, on a few seconds of tape per day shown under the day's panel. Hold R or hold the tape.
- A skill board of forty-eight skills in four branches, drawn as a 3D clock-face disc that turns, tilts and zooms, with gems floating over it and capstones on the rim. New skills include Crimson Moon, Freeze Frame, Overtime, Murder (a sweep of crows), Roc, Phoenix, Detonate, Shrapnel, Overkill, Execute, Showtime, Bullet Time, Deja Vu, Treasure, Interest, Midas and Alchemy.
- The clock emblem: a 3D coin whose hands run backwards, with THE LOOP orbiting it on a tilted ring.
- `?rich` fills the bank, for trying the board.

### Changed

- The cursor strikes by itself at every mark in reach; no clicking.
- The menu words fan out radially from the portrait, each tilted along its line from it.
- The launcher reads PLAY (or the next day) instead of THE LOOP's old tagline.
- Saves from v1.3.0 carry over onto the new board.

### Removed

- PARADOX, now that rewinding keeps your ink by default.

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
