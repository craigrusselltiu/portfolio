//! What the site says. Only public work appears here.

pub const NAME: &str = "CRAIG RUSSELL TIU";
pub const TITLE: &str = "AI-MANCER";
pub const PLACE: &str = "SYDNEY, AU";
pub const GITHUB: &str = "https://github.com/craigrusselltiu";

#[derive(Clone, Copy, PartialEq)]
pub enum Art {
    Panda,
    Shot(&'static str),
    Logo(&'static str),
    Glyph(&'static str),
}

pub struct Project {
    pub name: &'static str,
    pub tag: &'static str,
    pub blurb: &'static str,
    pub stack: &'static [&'static str],
    pub kind: &'static str,
    pub year: &'static str,
    pub repo: &'static str,
    pub live: Option<&'static str>,
    pub art: Art,
}

pub const PROJECTS: &[Project] = &[
    Project {
        name: "PSEUDO-PIXEL",
        tag: "One drawing in. Animated pixel-art spritesheets out.",
        blurb: "A coding agent takes a reference image, generates a 3D model of it, rigs and paints it, crushes it into a PS1-style low-poly model, animates it and renders the motion small from eight directions in Blender. The panda running here came out of it.",
        stack: &["PYTHON", "BLENDER", "TRIPOSG", "AGENT SKILL"],
        kind: "AGENT TOOL",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/pseudo-pixel",
        live: None,
        art: Art::Panda,
    },
    Project {
        name: "MULTIPAPR",
        tag: "One wallpaper. Every monitor. Lined up.",
        blurb: "Windows spans wallpapers by pixels, which breaks across mixed monitors and bezels. Multipapr maps by physical size instead, so a still or a live MP4 continues cleanly from one screen to the next.",
        stack: &["RUST", "WINDOWS", "VIDEO"],
        kind: "DESKTOP APP",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/multipapr",
        live: None,
        art: Art::Logo("images/multipapr_logo.png"),
    },
    Project {
        name: "DISPATCH",
        tag: "A push-to-talk radio that dispatches AI coding agents.",
        blurb: "Hold a volume key on an Android phone and speak. An orchestrator on the PC hears the transcript, launches agents into their own git worktrees and branches, and shows them working in a four-pane terminal console with an LED ticker.",
        stack: &["RUST", "KOTLIN", "ANDROID", "WEBSOCKET TLS"],
        kind: "AGENT CONSOLE",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/dispatch",
        live: None,
        art: Art::Shot("images/dispatch.png"),
    },
    Project {
        name: "GOD-STACK",
        tag: "Skills that make coding agents do better work.",
        blurb: "Reusable agent skills with concrete rules for code comments, interface design, READMEs, silent off-desktop testing and writing skills. They work across projects, with any model, provider or harness.",
        stack: &["AGENT SKILLS", "POWERSHELL", "SH"],
        kind: "AGENT SKILLS",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/god-stack",
        live: None,
        art: Art::Glyph("GOD"),
    },
    Project {
        name: "KERB ATLAS",
        tag: "Every parking rule in Greater Sydney, with its source.",
        blurb: "A source-attributed map of kerbside rules, driveways and public car parks. OpenStreetMap road sides, council kerb surveys and Park&Ride feeds are merged, and every line says where its rule came from.",
        stack: &["PYTHON", "OPENSTREETMAP", "OPEN DATA"],
        kind: "MAP",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/sydney-parking-map",
        live: Some("https://craigrusselltiu.github.io/sydney-parking-map/"),
        art: Art::Glyph("P"),
    },
    Project {
        name: "ONE MORE IN THE CHAMBER",
        tag: "A roguelike match-3 shootout in a spaghetti western.",
        blurb: "A run-based puzzle battler where every match is a choice between survival, damage, setup and greed. Three acts of outlaws, monsters, merchants and bosses; new tiles and artifacts change the board you have to play.",
        stack: &["TYPESCRIPT", "PHASER", "REACT", "ZUSTAND"],
        kind: "GAME",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/one-more-in-the-chamber",
        live: Some("https://craigrusselltiu.github.io/one-more-in-the-chamber/"),
        art: Art::Logo("images/omitc_title.png"),
    },
    Project {
        name: "TESTAMENT",
        tag: "A terminal home for .NET tests.",
        blurb: "Discover, run and watch .NET tests in a four-pane terminal UI: live output, classes grouped by parsing the C# source with tree-sitter, watch mode, and a runner for only the tests a pull request touched.",
        stack: &["RUST", "RATATUI", "TOKIO", "TREE-SITTER"],
        kind: "TUI",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/testament",
        live: None,
        art: Art::Shot("images/testament.png"),
    },
    Project {
        name: "IRONFLOW",
        tag: "Plan the week's training. See every muscle it hits.",
        blurb: "A gym routine builder with drag-and-drop days, an SVG muscle coverage heatmap and workout tracking, over a bundled library of 1,500 exercises. No account needed; routines save in the browser.",
        stack: &["REACT", "TAILWIND", "DND-KIT", "PRISMA"],
        kind: "WEB APP",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/ironflow",
        live: Some("https://craigrusselltiu.github.io/ironflow/"),
        art: Art::Shot("images/ironflow.png"),
    },
    Project {
        name: "LAYER",
        tag: "A warmth-first travel wardrobe.",
        blurb: "Plan multi-city trips around the weather: a destination temperature map, a rotating PS1-style mannequin that wears the layers, and one packing checklist.",
        stack: &["JAVASCRIPT", "THREE.JS", "LEAFLET", "VITE"],
        kind: "WEB APP",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/layer",
        live: Some("https://craigrusselltiu.github.io/layer/"),
        art: Art::Glyph("L"),
    },
    Project {
        name: "HERMES",
        tag: "Open a Word document. Instantly.",
        blurb: "A lightweight, read-only .docx viewer. It renders documents with their formatting intact without the weight of launching a full editor.",
        stack: &["RUST", "TAURI"],
        kind: "DESKTOP APP",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/hermes",
        live: None,
        art: Art::Glyph("H"),
    },
    Project {
        name: "WINDOWFULL",
        tag: "All page. Still a window.",
        blurb: "One shortcut turns a Chrome tab into a frameless window with three quiet controls floating over the page: the fullscreen feeling without giving up the Windows desktop.",
        stack: &["C#", "WINDOWS"],
        kind: "UTILITY",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/windowfull",
        live: None,
        art: Art::Glyph("W"),
    },
    Project {
        name: "EMPTY THE CHAMBER",
        tag: "Horde survival in a PS1-era western town.",
        blurb: "A survivors-like set in the world of One More In The Chamber: a fixed isometric camera, a low-poly town at full resolution, and pixel-art characters.",
        stack: &["TYPESCRIPT", "THREE.JS"],
        kind: "GAME",
        year: "2026",
        repo: "https://github.com/craigrusselltiu/empty-the-chamber",
        live: Some("https://craigrusselltiu.github.io/empty-the-chamber/"),
        art: Art::Glyph("E"),
    },
];

pub struct Old {
    pub name: &'static str,
    pub year: &'static str,
    pub what: &'static str,
    pub repo: &'static str,
}

pub const ARCHIVE: &[Old] = &[
    Old { name: "SUMIE", year: "2026", what: "Images to ASCII and Unicode art, from the command line.", repo: "https://github.com/craigrusselltiu/sumie" },
    Old { name: "ZOMBOID SKILL GUIDE", year: "2026", what: "A level-by-level Project Zomboid skill guide.", repo: "https://craigrusselltiu.github.io/zomboid-skill-guide/" },
    Old { name: "RUST SNAKE", year: "2026", what: "Snake with no dependencies, a menu and named high scores.", repo: "https://github.com/craigrusselltiu/rust-snake-game" },
    Old { name: "PROSTATE CANCER CNN", year: "2021", what: "Thesis: 3D convolutional networks with AutoAugment to grade cancer aggressiveness.", repo: "https://github.com/craigrusselltiu/pca-deep-learning" },
    Old { name: "FILE SYSTEM", year: "2021", what: "A file system from scratch in C, with hash trees and synchronisation.", repo: "https://github.com/craigrusselltiu/file-system" },
    Old { name: "QUARANTINDER", year: "2021", what: "A university team's virtual dating app for the pandemic.", repo: "https://github.com/craigrusselltiu/quarantinder" },
    Old { name: "PALE ALE", year: "2021", what: "Log, track and manage a beer collection across containers.", repo: "https://github.com/craigrusselltiu/paleale" },
    Old { name: "YOSHI'S ISLAND", year: "2021", what: "Platforming, rebuilt in C++ and Qt as a learning project.", repo: "https://github.com/craigrusselltiu/yoshis-island" },
    Old { name: "PvZ TYCOON", year: "AGE 12", what: "The first game. Lua. Where it started.", repo: "https://github.com/craigrusselltiu/plants-vs-zombies-tycoon" },
];

pub const BIO: &str = "I build tools and toys, and lately the engines and agents that build them. I started at twelve, scripting a tycoon game in Lua. Since then: a thesis on 3D CNNs, a file system in C, and now Rust desktop apps, map pipelines, games, a game engine, and skills that make coding agents do better work.";

/// The five stats on the profile pentagon, 0..1, with their rank names.
pub const STATS: [(&str, f32, &str); 5] = [
    ("ENGINES", 0.94, "OBSESSED"),
    ("AGENTS", 0.99, "AI-MANCER"),
    ("GRAPHICS", 0.68, "INKED"),
    ("TOOLING", 0.84, "RELENTLESS"),
    ("TASTE", 0.74, "PICKY"),
];

pub const TIMELINE: [(&str, &str); 4] = [
    ("AGE 12", "First game, in Lua: a Plants vs Zombies tycoon."),
    ("UNI", "Thesis: 3D CNNs that grade prostate cancer."),
    ("2026", "Rust tools, maps, games, and agent skills."),
    ("NOW", "FOWLR, a Rust game engine. You're inside it."),
];
