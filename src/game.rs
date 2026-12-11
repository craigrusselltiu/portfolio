//! The loop: a time-loop game over the site, for visitors who start it. A day lasts under a
//! minute and replays: the same marks rise at the same moments every time, and each new day
//! brings stranger ones. The cursor strikes by itself; shatter marks for ink and spend it on a
//! board of forty-eight skills that outlives the day. A few seconds of every day can be
//! rewound. Past days come back as ghosts that strike what you struck, and Fowlr birds hunt
//! beside you.
//!
//! The day lives in the world (the `Loop` resource and the `Mark` and `Familiar` entities),
//! so the x-ray reads it and rewinding winds it back. What outlives the day, the bank and the
//! skills, lives outside the world and is saved in the browser.

use crate::gfx::*;
use crate::pages::{button, header, ransom};
use crate::*;
use std::cell::{Cell, RefCell};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const IDLE: u32 = 0;
pub const RUNNING: u32 = 1;
pub const TIMEUP: u32 = 2;
pub const RESULTS: u32 = 3;
pub const ALLOUT: u32 = 4;
pub const FINALE: u32 = 5;

const M_SHADE: u32 = 0;
const M_BRUTE: u32 = 1;
const M_CLOCK: u32 = 2;
const M_GILT: u32 = 3;
const M_DART: u32 = 4;
const M_SPLITTER: u32 = 5;
const M_MINI: u32 = 6;
const M_PHANTOM: u32 = 7;
const M_BOMB: u32 = 8;
const M_BOSS: u32 = 9;
const M_CHEST: u32 = 10;
const M_JACK: u32 = 11;

struct Kind {
    r: f32,
    hp: f32,
    life: f32,
    ink: f32,
    color: Color,
    shape: usize,
}

const KINDS: [Kind; 12] = [
    Kind { r: 58.0, hp: 1.0, life: 7.0, ink: 10.0, color: RED, shape: ICO },
    Kind { r: 78.0, hp: 4.0, life: 9.0, ink: 36.0, color: PAPER, shape: CUBE },
    Kind { r: 56.0, hp: 1.0, life: 5.5, ink: 10.0, color: CYAN, shape: COIN },
    Kind { r: 50.0, hp: 2.0, life: 4.5, ink: 120.0, color: GOLD, shape: OCTA },
    Kind { r: 42.0, hp: 1.0, life: 3.4, ink: 24.0, color: ORANGE, shape: TETRA },
    Kind { r: 70.0, hp: 2.0, life: 8.0, ink: 20.0, color: VIOLET, shape: CRYSTAL },
    Kind { r: 34.0, hp: 1.0, life: 5.0, ink: 6.0, color: VIOLET, shape: OCTA },
    Kind { r: 58.0, hp: 2.0, life: 8.0, ink: 32.0, color: CYAN, shape: OCTA },
    Kind { r: 54.0, hp: 2.0, life: 8.0, ink: 20.0, color: STEEL, shape: ICO },
    Kind { r: 118.0, hp: 30.0, life: 28.0, ink: 600.0, color: RED, shape: SPIKY },
    Kind { r: 72.0, hp: 24.0, life: 11.0, ink: 1200.0, color: GOLD, shape: CHEST },
    Kind { r: 52.0, hp: 3.0, life: 5.0, ink: 300.0, color: PAPER, shape: OCTA },
];

const SRC_PLAYER: u32 = 0;
const SRC_GHOST: u32 = 1;
const SRC_BIRD: u32 = 2;
const SRC_ARC: u32 = 3;
const SRC_ALLOUT: u32 = 4;
const SRC_BLAST: u32 = 5;
const SRC_SHARD: u32 = 6;
const SRC_MOON: u32 = 7;
const SRC_CROW: u32 = 8;

const TIMEUP_LEN: f32 = 1.9;
const ALLOUT_LEN: f32 = 2.9;
const FINALE_LEN: f32 = 9.0;

/// The day in progress.
#[derive(Component, Clone)]
#[fowlr(default)]
pub struct Loop {
    pub phase: u32,
    pub phase_t: f32,
    pub day: u32,
    /// Seconds into the day, and how long it lasts.
    pub t: f32,
    pub length: f32,
    /// Ink gathered today; it reaches the bank when the day ends.
    pub ink: f32,
    pub spawned: u32,
    pub kills: u32,
    pub crits: u32,
    pub assists: u32,
    pub combo: u32,
    pub best_combo: u32,
    pub combo_left: f32,
    /// The day's schedule: when the next mark of each stream rises, and its index.
    pub base_at: f32,
    pub base_i: u32,
    pub lure_at: f32,
    pub lure_i: u32,
    pub boss_at: f32,
    pub chests: u32,
    pub meter: f32,
    pub hitstop: f32,
    pub burst_ink: f32,
    pub rank: u32,
    pub banked: f32,
    pub next_id: u32,
    /// Seconds until the cursor strikes again, and strikes so far.
    pub atk: f32,
    pub strikes: u32,
    /// Stopped time left, and until it stops again; slowed time left.
    pub freeze: f32,
    pub freeze_cd: f32,
    pub slowmo: f32,
    pub crow_cd: f32,
    pub overtime: bool,
}

impl Default for Loop {
    fn default() -> Self {
        Loop {
            phase: IDLE,
            phase_t: 0.0,
            day: 0,
            t: 0.0,
            length: 40.0,
            ink: 0.0,
            spawned: 0,
            kills: 0,
            crits: 0,
            assists: 0,
            combo: 0,
            best_combo: 0,
            combo_left: 0.0,
            base_at: 0.6,
            base_i: 0,
            lure_at: 1.1,
            lure_i: 0,
            boss_at: 6.0,
            chests: 0,
            meter: 0.0,
            hitstop: 0.0,
            burst_ink: 0.0,
            rank: 0,
            banked: 0.0,
            next_id: 1,
            atk: 0.0,
            strikes: 0,
            freeze: 0.0,
            freeze_cd: 5.0,
            slowmo: 0.0,
            crow_cd: 4.0,
            overtime: false,
        }
    }
}

/// A mark: a solid with eyes, risen to be shattered. It sits at `u, v` of the visible area
/// and moves on a path fixed by its kind and seed, so every day it moves the same way.
#[derive(Component, Default, Clone, Copy)]
#[fowlr(default)]
pub struct Mark {
    pub id: u32,
    pub kind: u32,
    pub hp: f32,
    pub max_hp: f32,
    pub u: f32,
    pub v: f32,
    pub born: f32,
    pub life: f32,
    pub seed: f32,
    pub flash: f32,
    /// When the all-out attack reaches it, in seconds into the attack; 0 when it is not queued.
    pub struck: f32,
    /// Times it has come back after escaping.
    pub again: u32,
}

/// A Fowlr bird that hunts marks.
#[derive(Component, Default, Clone, Copy)]
#[fowlr(default)]
pub struct Familiar {
    pub index: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub rest: f32,
    pub big: bool,
}

// ---------------------------------------------------------------- skills

pub const K_CORE: usize = 0;
const K_EDGE: usize = 1;
const K_FURY: usize = 2;
const K_SPLASH: usize = 3;
const K_CRIT: usize = 4;
const K_EXEC: usize = 5;
const K_CHAIN: usize = 6;
const K_SHRAP: usize = 7;
const K_ALLOUT: usize = 8;
const K_SHOW: usize = 9;
const K_OVERKILL: usize = 10;
const K_DETONATE: usize = 11;
const K_MOON: usize = 12;
const K_LONGER: usize = 13;
const K_MOMENTUM: usize = 14;
const K_TAPE: usize = 15;
const K_CLOCKWORK: usize = 16;
const K_BULLET: usize = 17;
const K_ECHO: usize = 18;
const K_DEJAVU: usize = 19;
const K_HOURGLASS: usize = 20;
const K_FREEZE: usize = 21;
const K_CHAMBER: usize = 22;
const K_RECALL: usize = 23;
const K_OVERTIME: usize = 24;
const K_FAMILIAR: usize = 25;
const K_FLOCK: usize = 26;
const K_TALONS: usize = 27;
const K_SWIFT: usize = 28;
const K_HAWK: usize = 29;
const K_RAZOR: usize = 30;
const K_DIVE: usize = 31;
const K_MURDER: usize = 32;
const K_NEST: usize = 33;
const K_PHOENIX: usize = 34;
const K_ROC: usize = 35;
const K_WINGS: usize = 36;
const K_GREED: usize = 37;
const K_LURE: usize = 38;
const K_GOLD: usize = 39;
const K_KING: usize = 40;
const K_SCAV: usize = 41;
const K_JACK: usize = 42;
const K_INTEREST: usize = 43;
const K_GOLDEN: usize = 44;
const K_TREASURE: usize = 45;
const K_MIDAS: usize = 46;
const K_ROLLER: usize = 47;
const K_ALCHEMY: usize = 48;
const N: usize = 49;
const GATES: [usize; 4] = [K_MOON, K_OVERTIME, K_WINGS, K_ALCHEMY];
const BREAK_COST: f64 = 2_000_000.0;

pub struct Skill {
    pub name: &'static str,
    pub code: &'static str,
    /// 0 the core, 1 strike, 2 time, 3 fowl, 4 fortune.
    pub branch: u8,
    /// Ring of the board, 0 at the core and 5 at the rim, and place within the branch.
    pub tier: u8,
    pub slot: f32,
    pub costs: &'static [f64],
    pub parent: usize,
    pub desc: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn sk(name: &'static str, code: &'static str, branch: u8, tier: u8, slot: f32, costs: &'static [f64], parent: usize, desc: &'static str) -> Skill {
    Skill { name, code, branch, tier, slot, costs, parent, desc }
}

pub const SKILLS: [Skill; N] = [
    sk("THE LOOP", "", 0, 0, 0.0, &[], K_CORE, "The day you keep living. Learn the four skills on the rim of the board, then break it."),
    sk("EDGE", "Ed", 1, 1, 0.0, &[40.0, 140.0, 450.0, 1400.0, 4200.0], K_CORE, "Every strike deals 2 more damage."),
    sk("FURY", "Fu", 1, 2, -0.5, &[220.0, 800.0, 2600.0, 8000.0], K_EDGE, "Your cursor strikes 35% faster."),
    sk("SPLASH", "Sp", 1, 2, 0.5, &[300.0, 1200.0, 4500.0], K_EDGE, "Strikes burst wider and hit everything inside."),
    sk("ONE MORE", "1M", 1, 3, -1.5, &[1200.0, 4500.0, 15000.0], K_FURY, "10% chance per level to find a weak point: triple damage, double ink."),
    sk("EXECUTE", "Ex", 1, 3, -0.5, &[3000.0], K_FURY, "Marks left with a third of their health shatter on the spot."),
    sk("CHAIN", "Ch", 1, 3, 0.5, &[1800.0, 7000.0, 24000.0], K_SPLASH, "A shattered mark arcs into the nearest one. One more arc per level."),
    sk("SHRAPNEL", "Sh", 1, 3, 1.5, &[2400.0, 9000.0], K_SPLASH, "Shattered marks throw shards into the marks around them."),
    sk("ALL-OUT", "AO", 1, 4, -1.5, &[12000.0, 40000.0, 120000.0], K_CRIT, "Strikes fill a meter. Press Q to hit every mark at once for double ink. Then a faster meter, then triple ink."),
    sk("SHOWTIME", "St", 1, 4, -0.5, &[30000.0], K_EXEC, "Every weak point you find cuts three more marks."),
    sk("OVERKILL", "Ok", 1, 4, 0.5, &[20000.0, 70000.0], K_CHAIN, "Damage past a kill leaps to the next mark: half of it, then all of it."),
    sk("DETONATE", "Dt", 1, 4, 1.5, &[25000.0, 80000.0], K_SHRAP, "Marks you shatter explode and hurt everything near them."),
    sk("CRIMSON MOON", "CM", 1, 5, 0.0, &[300000.0], K_ALLOUT, "Every 20th strike, a red moon cuts across the screen and hits every mark three times as hard."),
    sk("LONGER DAY", "Ld", 2, 1, 0.0, &[30.0, 120.0, 420.0, 1500.0], K_CORE, "The day lasts 5 seconds longer."),
    sk("MOMENTUM", "Mo", 2, 2, -0.5, &[260.0, 1100.0, 4000.0], K_LONGER, "Combos last 50% longer before they break."),
    sk("TAPE", "Tp", 2, 2, 0.5, &[200.0, 750.0, 2800.0, 9000.0], K_LONGER, "Two more seconds of rewind every day."),
    sk("CLOCKWORK", "Cw", 2, 3, -1.5, &[1500.0, 9000.0], K_MOMENTUM, "Clock marks rise. Each adds 3 seconds to the day, then 5."),
    sk("BULLET TIME", "Bt", 2, 3, -0.5, &[3500.0, 14000.0], K_MOMENTUM, "Weak points slow the world to a crawl, half a second per level."),
    sk("ECHO", "Ec", 2, 3, 0.5, &[1000.0, 5000.0, 20000.0], K_TAPE, "Yesterday replays beside you: a ghost strikes where you struck. One more day per level."),
    sk("DEJA VU", "Dv", 2, 3, 1.5, &[2800.0], K_TAPE, "Marks that escape come back once."),
    sk("HOURGLASS", "Hg", 2, 4, -1.5, &[18000.0, 60000.0], K_CLOCKWORK, "Each clock mark you shatter winds a second back onto the rewind tape, then two."),
    sk("FREEZE FRAME", "Ff", 2, 4, -0.5, &[45000.0, 140000.0], K_BULLET, "Every 8 seconds time stops, and the marks hang still while you work."),
    sk("ECHO CHAMBER", "EC", 2, 4, 0.5, &[25000.0, 90000.0], K_ECHO, "Ghosts strike twice as hard, then three times."),
    sk("RECALL", "Rc", 2, 4, 1.5, &[30000.0], K_DEJAVU, "Rewinding uses half the tape."),
    sk("OVERTIME", "OT", 2, 5, 0.0, &[320000.0], K_FREEZE, "When time runs out on a combo of 25 or more, the day goes on until the combo breaks."),
    sk("FAMILIAR", "Fm", 3, 1, 0.0, &[90.0], K_CORE, "A Fowlr bird hunts marks beside you."),
    sk("FLOCK", "Fl", 3, 2, -0.5, &[600.0, 2400.0, 9000.0, 30000.0], K_FAMILIAR, "One more bird."),
    sk("TALONS", "Ta", 3, 2, 0.5, &[400.0, 1600.0, 6000.0], K_FAMILIAR, "Birds strike for 1 more damage."),
    sk("SWIFT", "Sw", 3, 3, -1.5, &[2000.0, 8000.0, 26000.0], K_FLOCK, "Birds fly faster and rest less between dives."),
    sk("HAWKEYE", "He", 3, 3, -0.5, &[3000.0], K_FLOCK, "Birds go for the richest mark on screen first."),
    sk("RAZOR", "Rz", 3, 3, 0.5, &[2500.0, 10000.0], K_TALONS, "Birds find weak points too, and more often than you."),
    sk("DIVE BOMB", "Db", 3, 3, 1.5, &[3200.0, 12000.0], K_TALONS, "Bird strikes splash onto every mark nearby."),
    sk("MURDER", "Mu", 3, 4, -1.5, &[40000.0], K_SWIFT, "Every 7 seconds a murder of crows sweeps the screen and strikes everything."),
    sk("NEST", "Ne", 3, 4, -0.5, &[15000.0, 50000.0, 150000.0], K_HAWK, "Marks your birds shatter spill 40% more ink."),
    sk("PHOENIX", "Ph", 3, 4, 0.5, &[35000.0], K_RAZOR, "Marks your birds shatter burst into flame."),
    sk("ROC", "Ro", 3, 4, 1.5, &[50000.0], K_DIVE, "A giant bird joins the hunt: slow, and three times as strong."),
    sk("WINGSTORM", "Ws", 3, 5, 0.0, &[280000.0], K_MURDER, "The flock doubles, and every bird strikes twice as hard."),
    sk("GREED", "Gr", 4, 1, 0.0, &[25.0, 100.0, 360.0, 1200.0, 3800.0], K_CORE, "Marks spill 40% more ink."),
    sk("LURE", "Lu", 4, 2, -0.5, &[240.0, 900.0, 3200.0, 10000.0], K_GREED, "More marks rise every day."),
    sk("GOLD RUSH", "Au", 4, 2, 0.5, &[500.0, 2000.0, 7000.0], K_GREED, "Gilded marks rise: fast, rare and worth sixty ink."),
    sk("COMBO KING", "CK", 4, 3, -1.5, &[2200.0, 8000.0, 25000.0], K_LURE, "The combo bonus keeps growing for 30 more hits."),
    sk("SCAVENGER", "Sc", 4, 3, -0.5, &[1500.0, 6000.0], K_LURE, "Marks that escape still leave a third of their ink, then two thirds."),
    sk("JACKPOT", "Jp", 4, 3, 0.5, &[3000.0, 12000.0], K_GOLD, "Now and then a shimmering jackpot rises, worth a hundred and fifty ink."),
    sk("INTEREST", "In", 4, 3, 1.5, &[4000.0, 15000.0, 50000.0], K_GOLD, "Each day starts with 2% of your bank per level, as ink to keep."),
    sk("GOLDEN HOUR", "GH", 4, 4, -1.5, &[30000.0], K_KING, "The last 5 seconds of the day spill double ink."),
    sk("TREASURE", "Tr", 4, 4, -0.5, &[20000.0, 70000.0], K_SCAV, "A treasure chest rises once a day, then twice. Crack it open."),
    sk("MIDAS", "Md", 4, 4, 0.5, &[40000.0], K_JACK, "Weak points spill five times the ink instead of twice."),
    sk("HIGH ROLLER", "HR", 4, 4, 1.5, &[25000.0, 90000.0], K_INTEREST, "Rank bonuses are twice as big, then three times."),
    sk("ALCHEMY", "Al", 4, 5, 0.0, &[350000.0], K_MIDAS, "All ink is doubled."),
];

/// Skill names in the first save format, in its order, so old saves keep what they learned.
const OLD_NAMES: [&str; 16] = [
    "THE LOOP", "EDGE", "SPLASH", "ONE MORE", "CHAIN", "ALL-OUT", "LONGER DAY", "MOMENTUM", "CLOCKWORK", "ECHO", "PARADOX", "FAMILIAR", "FLOCK", "GREED", "LURE", "GOLD RUSH",
];

/// What outlives the day.
#[derive(Clone)]
pub struct Save {
    pub bank: f64,
    pub levels: [u8; N],
    pub days: u32,
    pub best: u32,
    pub broken: bool,
    pub spilled: f64,
}

impl Default for Save {
    fn default() -> Self {
        let mut levels = [0; N];
        levels[K_CORE] = 1;
        Save { bank: 0.0, levels, days: 0, best: 0, broken: false, spilled: 0.0 }
    }
}

impl Save {
    fn encode(&self) -> String {
        let levels: Vec<String> = self.levels.iter().map(|l| l.to_string()).collect();
        format!("2;{};{};{};{};{};{}", self.bank.floor(), self.days, self.best, self.broken as u8, self.spilled.floor(), levels.join(","))
    }

    fn decode(s: &str) -> Option<Save> {
        let p: Vec<&str> = s.split(';').collect();
        if p.len() != 7 || !(p[0] == "1" || p[0] == "2") {
            return None;
        }
        let mut save = Save {
            bank: p[1].parse().ok()?,
            days: p[2].parse().ok()?,
            best: p[3].parse().ok()?,
            broken: p[4] == "1",
            spilled: p[5].parse().ok()?,
            ..Default::default()
        };
        for (i, l) in p[6].split(',').enumerate() {
            let l = l.parse::<u8>().ok()?;
            let slot = if p[0] == "1" { OLD_NAMES.get(i).and_then(|n| SKILLS.iter().position(|s| s.name == *n)) } else { (i < N).then_some(i) };
            if let Some(j) = slot {
                save.levels[j] = l.min(SKILLS[j].costs.len() as u8);
            }
        }
        save.levels[K_CORE] = 1;
        Some(save)
    }
}

// ---------------------------------------------------------------- effects

struct Pop {
    text: String,
    at: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
    plate: Option<Color>,
    rot: f32,
    fall: bool,
}

struct InkDrop {
    from: Vec2,
    bend: Vec2,
    age: f32,
    life: f32,
    value: f32,
    color: Color,
}

struct Debris {
    pos: Vec2,
    vel: Vec2,
    rot: f32,
    spin: f32,
    age: f32,
    life: f32,
    size: f32,
    color: Color,
}

struct Splat {
    pos: Vec2,
    r: f32,
    rot: f32,
    seed: f32,
    color: Color,
    age: f32,
}

struct Shock {
    pos: Vec2,
    r: f32,
    age: f32,
    life: f32,
    color: Color,
    layer: Layer,
}

struct Slash {
    a: Vec2,
    b: Vec2,
    age: f32,
    life: f32,
    width: f32,
    color: Color,
    jag: bool,
}

/// A strike on its way to a mark: an arc, a cut or a shard.
struct Chain {
    target: Entity,
    due: f32,
    from: Vec2,
    dmg: f32,
    style: u32,
}

struct Blast {
    pos: Vec2,
    r: f32,
    dmg: f32,
    due: f32,
    color: Color,
}

/// The cursor's strike: an impact star, speed lines and bolts to everything it hit.
struct Cut {
    pos: Vec2,
    age: f32,
    rot: f32,
    hits: Vec<Vec2>,
}

/// A spark that streaks and falls.
struct Streak {
    pos: Vec2,
    vel: Vec2,
    age: f32,
    life: f32,
    w: f32,
    color: Color,
}

/// The crows' pass across the screen.
struct Sweep {
    x: f32,
    hit: Vec<u32>,
}

#[derive(Default)]
struct Fx {
    pops: Vec<Pop>,
    drops: Vec<InkDrop>,
    debris: Vec<Debris>,
    splats: Vec<Splat>,
    shocks: Vec<Shock>,
    slashes: Vec<Slash>,
    chains: Vec<Chain>,
    blasts: Vec<Blast>,
    cuts: Vec<Cut>,
    streaks: Vec<Streak>,
    sweep: Option<Sweep>,
    moon: Option<f32>,
    inflight: f32,
    bump: f32,
    seed: u32,
}

/// One past day: where the pointer went and where it struck, in 0..1 of the visible area.
#[derive(Clone, Default)]
struct Rec {
    day: u32,
    samples: Vec<(f32, Vec2)>,
    clicks: Vec<(f32, Vec2)>,
}

/// The skill board's state: what is chosen, and how the board is turned.
#[derive(Clone)]
struct TreeUi {
    sel: i32,
    bought: Vec<(usize, f32)>,
    denied: (i32, f32),
    shown: f64,
    hold: f32,
    spin: f32,
    tilt: f32,
    zoom: f32,
    aim: Option<f32>,
    /// Where a press began, the node under it, and the turn and tilt then.
    press: Option<(Vec2, i32, f32, f32)>,
    dragged: bool,
}

impl Default for TreeUi {
    fn default() -> Self {
        TreeUi { sel: -1, bought: Vec::new(), denied: (-1, -10.0), shown: 0.0, hold: 0.0, spin: 0.0, tilt: 0.0, zoom: 1.0, aim: None, press: None, dragged: false }
    }
}

thread_local! {
    static SAVE: RefCell<Save> = RefCell::new(Save::default());
    static FX: RefCell<Fx> = RefCell::new(Fx::default());
    static RECS: RefCell<Vec<Rec>> = const { RefCell::new(Vec::new()) };
    static CUR: RefCell<Rec> = RefCell::new(Rec::default());
    static GHOST_T: Cell<f32> = const { Cell::new(0.0) };
    static TAPE_LEFT: Cell<f32> = const { Cell::new(0.0) };
    static TREE: RefCell<TreeUi> = RefCell::new(TreeUi::default());
    static STAGE: Cell<u32> = const { Cell::new(0) };
    static BEAT: Cell<i32> = const { Cell::new(-1) };
    static REWIND_FX: Cell<f32> = const { Cell::new(0.0) };
    static FINALE_AT: Cell<Vec2> = const { Cell::new(Vec2::ZERO) };
    static SPARK_AT: Cell<f32> = const { Cell::new(0.0) };
    static STRUCK_AT: Cell<f32> = const { Cell::new(-10.0) };
}

fn rnd() -> f32 {
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.seed = fx.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (fx.seed >> 8) as f32 / (1u32 << 24) as f32
    })
}

#[allow(clippy::too_many_arguments)]
fn pop(text: &str, at: Vec2, size: f32, color: Color, plate: Option<Color>, rot: f32, vel: Vec2, life: f32, fall: bool) {
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        if fx.pops.len() > 60 {
            fx.pops.remove(0);
        }
        fx.pops.push(Pop { text: text.to_string(), at, vel, age: 0.0, life, size, color, plate, rot, fall });
    });
}

fn shock(pos: Vec2, r: f32, life: f32, color: Color, layer: Layer) {
    FX.with(|fx| fx.borrow_mut().shocks.push(Shock { pos, r, age: 0.0, life, color, layer }));
}

fn slash(a: Vec2, b: Vec2, width: f32, life: f32, color: Color, jag: bool) {
    FX.with(|fx| fx.borrow_mut().slashes.push(Slash { a, b, age: 0.0, life, width, color, jag }));
}

/// Throws `n` streaking sparks out of `at`.
fn spray(at: Vec2, n: usize, speed: f32, color: Color) {
    let r: Vec<f32> = (0..n * 3).map(|_| rnd()).collect();
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        for i in 0..n {
            let a = r[i * 3] * TAU;
            let sp = speed * (0.3 + 0.9 * r[i * 3 + 1]);
            fx.streaks.push(Streak {
                pos: at,
                vel: vec2(a.cos(), a.sin()) * sp,
                age: 0.0,
                life: 0.22 + 0.35 * r[i * 3 + 2],
                w: 3.0 + 6.0 * r[i * 3 + 2],
                color: if i % 3 == 0 { PAPER } else { color },
            });
        }
        if fx.streaks.len() > 500 {
            let k = fx.streaks.len() - 500;
            fx.streaks.drain(..k);
        }
    });
}

fn blast(pos: Vec2, r: f32, dmg: f32, delay: f32, color: Color, clock: f32) {
    FX.with(|fx| fx.borrow_mut().blasts.push(Blast { pos, r, dmg, due: clock + delay, color }));
}

// ---------------------------------------------------------------- state

pub fn save() -> Save {
    SAVE.with(|s| s.borrow().clone())
}

fn lvl(i: usize) -> u32 {
    SAVE.with(|s| s.borrow().levels[i] as u32)
}

fn lvf(i: usize) -> f32 {
    lvl(i) as f32
}

fn persist() {
    let s = SAVE.with(|s| s.borrow().encode());
    web_save(&s);
}

/// Reads the save the browser kept. `?rich` fills the bank, for trying the board.
pub fn load() {
    if let Some(s) = Save::decode(&web_load()) {
        SAVE.with(|x| *x.borrow_mut() = s);
    }
    if web_flag("rich") {
        SAVE.with(|s| {
            let mut s = s.borrow_mut();
            s.bank = s.bank.max(5_000_000.0);
        });
    }
    let bank = save().bank;
    TREE.with(|t| t.borrow_mut().shown = bank);
}

fn lp(ctx: &Ctx) -> Loop {
    ctx.world.res::<Loop>().clone()
}

fn damage() -> f32 {
    2.0 + 2.0 * lvf(K_EDGE)
}

fn reach() -> f32 {
    16.0 + 45.0 * lvf(K_SPLASH)
}

/// Strikes per second.
fn rate() -> f32 {
    1.15 * (1.0 + 0.35 * lvf(K_FURY))
}

fn crit_chance() -> f32 {
    0.1 * lvf(K_CRIT)
}

fn window() -> f32 {
    1.6 * (1.0 + 0.5 * lvf(K_MOMENTUM))
}

fn day_length() -> f32 {
    15.0 + 5.0 * lvf(K_LONGER)
}

fn greed() -> f32 {
    1.0 + 0.4 * lvf(K_GREED)
}

fn birds() -> u32 {
    if lvl(K_FAMILIAR) > 0 { (1 + lvl(K_FLOCK)) * (1 + lvl(K_WINGS)) } else { 0 }
}

fn tape_max() -> f32 {
    4.0 + 2.0 * lvf(K_TAPE)
}

fn combo_mult(c: u32) -> f32 {
    1.0 + 0.05 * c.min(40 + 30 * lvl(K_KING)) as f32
}

fn mark_r(kind: u32) -> f32 {
    KINDS[kind as usize].r
}

fn kind_color(kind: u32, clock: f32, seed: f32) -> Color {
    if kind == M_JACK { hue(clock * 0.7 + seed) } else { KINDS[kind as usize].color }
}

fn branch_color(b: u8) -> Color {
    match b {
        1 => RED,
        2 => CYAN,
        3 => GOLD,
        4 => VIOLET,
        _ => PAPER,
    }
}

fn branch_name(b: u8) -> &'static str {
    ["", "STRIKE", "TIME", "FOWL", "FORTUNE"][b as usize]
}

/// A phantom is out of phase for part of every few seconds; strikes pass through it then.
fn phased(m: &Mark, t: f32) -> bool {
    m.kind == M_PHANTOM && ((t - m.born) * 2.2 + m.seed * 9.0).sin() < -0.25
}

fn mark_pos(m: &Mark, vis: Rect, t: f32) -> Vec2 {
    let age = t - m.born;
    let base = vec2(vis.x + m.u * vis.w, vis.y + m.v * vis.h);
    let s = m.seed * 20.0;
    match m.kind {
        M_GILT => base + vec2((age * 2.3 + s).sin() * 260.0, (age * 3.1 + s * 1.3).sin() * 140.0),
        M_DART => {
            let dir = if m.seed < 0.5 { 1.0 } else { -1.0 };
            let span = vis.w + 300.0;
            let x = if dir > 0.0 { vis.x - 150.0 + age / m.life * span } else { vis.x + vis.w + 150.0 - age / m.life * span };
            vec2(x, base.y + (age * 4.0 + s).sin() * 40.0)
        }
        M_MINI => {
            let a = m.seed * TAU;
            base + vec2(a.cos(), a.sin()) * 170.0 * ease_out_expo(age / 0.5) + vec2((age * 1.7 + s).sin() * 30.0, (age * 1.3 + s).cos() * 24.0)
        }
        M_PHANTOM => base + vec2((age * 0.9 + s).sin() * 170.0, (age * 1.8 + s).sin() * 70.0),
        M_BOSS => base + vec2((age * 0.35 + s).sin() * 420.0, (age * 0.5 + s).cos() * 110.0),
        M_CHEST => base + vec2(0.0, (age * 2.0).sin() * 14.0),
        M_BRUTE => base + vec2((age * 0.4 + s).sin() * 30.0, (age * 0.3 + s * 0.7).cos() * 20.0),
        _ => base + vec2((age * 0.8 + s).sin() * 44.0, (age * 0.6 + s * 0.7).cos() * 30.0),
    }
}

fn marks(ctx: &Ctx) -> Vec<(Entity, Mark)> {
    let mut all: Vec<(Entity, Mark)> = ctx.world.query::<&Mark>().iter().map(|(e, m)| (e, *m)).collect();
    all.sort_by_key(|(_, m)| m.id);
    all
}

/// The day's phase: IDLE, RUNNING and so on.
pub fn phase(ctx: &Ctx) -> u32 {
    ctx.world.res::<Loop>().phase
}

/// True while the game owns the screen and the page should not answer the pointer.
pub fn modal(ctx: &Ctx) -> bool {
    matches!(ctx.world.res::<Loop>().phase, TIMEUP | RESULTS | ALLOUT | FINALE)
}

/// How much of the tape-rewind look the end of a day adds.
pub fn rewind_fx() -> f32 {
    REWIND_FX.with(|r| r.get())
}

/// Whether rewinding may go on: during a day it runs on the day's tape.
pub fn rewind_ok(ctx: &Ctx) -> bool {
    ctx.world.res::<Loop>().phase != RUNNING || TAPE_LEFT.with(|t| t.get()) > 0.0
}

/// Called after each rewound frame. The marks come back; the ink stays where it was, and the
/// seconds wound back come off the day's tape.
pub fn on_rewind(ctx: &Ctx, ink_before: f32, t_before: f32) {
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.drops.clear();
        fx.chains.clear();
        fx.blasts.clear();
        fx.inflight = 0.0;
    });
    let mut l = ctx.world.res_mut::<Loop>();
    if l.phase == RUNNING {
        l.ink = l.ink.max(ink_before);
        let used = (t_before - l.t).max(0.0) * if lvl(K_RECALL) > 0 { 0.5 } else { 1.0 };
        TAPE_LEFT.with(|x| x.set((x.get() - used).max(0.0)));
    }
    let t = l.t;
    GHOST_T.with(|g| g.set(t));
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        c.samples.retain(|s| s.0 <= t);
        c.clicks.retain(|s| s.0 <= t);
    });
}

pub fn ink_now(ctx: &Ctx) -> f32 {
    ctx.world.res::<Loop>().ink
}

pub fn day_now(ctx: &Ctx) -> f32 {
    ctx.world.res::<Loop>().t
}

fn clear<T: Component>(ctx: &Ctx) {
    let all: Vec<Entity> = ctx.world.query::<&T>().iter().map(|(e, _)| e).collect();
    for e in all {
        ctx.world.despawn(e);
    }
}

fn spawn_birds(ctx: &mut Ctx) {
    clear::<Familiar>(ctx);
    let vis = View::of(ctx).vis();
    for i in 0..birds() {
        let a = i as f32 * 2.1;
        ctx.world.spawn((Familiar { index: i, pos: vis.center() + vec2(a.cos(), a.sin()) * 200.0, vel: Vec2::ZERO, rest: 0.6 + i as f32 * 0.2, big: false },));
    }
    if lvl(K_ROC) > 0 {
        ctx.world.spawn((Familiar { index: 99, pos: vis.center() - vec2(0.0, 400.0), vel: Vec2::ZERO, rest: 1.5, big: true },));
    }
}

/// Starts a new day.
fn begin(ctx: &mut Ctx) {
    clear::<Mark>(ctx);
    let sv = save();
    let day = sv.days + 1;
    let interest = if lvl(K_INTEREST) > 0 { (sv.bank as f32 * 0.02 * lvf(K_INTEREST)).min(20000.0 * lvf(K_INTEREST)).floor() } else { 0.0 };
    *ctx.world.res_mut::<Loop>() = Loop { phase: RUNNING, day, length: day_length(), ink: interest, ..Default::default() };
    spawn_birds(ctx);
    CUR.with(|c| *c.borrow_mut() = Rec { day, ..Default::default() });
    GHOST_T.with(|g| g.set(0.0));
    TAPE_LEFT.with(|t| t.set(tape_max()));
    STAGE.with(|s| s.set(0));
    BEAT.with(|b| b.set(-1));
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.splats.clear();
        fx.chains.clear();
        fx.blasts.clear();
        fx.sweep = None;
        fx.moon = None;
    });
    clear_history();
    sfx("day");
    if interest > 0.0 {
        let v = View::of(ctx);
        pop(&format!("INTEREST +{}", fmt(interest as f64)), ink_anchor(&v) + vec2(-60.0, 130.0), 40.0, INK, Some(VIOLET), -0.05, vec2(0.0, 40.0), 2.2, false);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.flash = 0.35;
    s.shake = 0.7;
    s.aberration = 0.8;
}

/// What each day brings that the days before did not.
fn news(day: u32) -> Option<&'static str> {
    match day {
        2 => Some("NEW: DARTS. FAST, AND WORTH IT."),
        3 => Some("NEW: SPLITTERS, BOMBS, AND A BOSS."),
        4 => Some("NEW: PHANTOMS. STRIKE WHEN THEY ARE SOLID."),
        _ => None,
    }
}

fn new_mark(stream: u32, i: u32, born: f32, id: u32, day: u32) -> Mark {
    let h = |k: f32| hash(i as f32 * 7.31 + k + stream as f32 * 101.7);
    let r = h(0.5);
    let q = h(4.7);
    let jack = 0.012 * lvf(K_JACK);
    let gild = 0.04 * lvf(K_GOLD);
    let kind = if r < jack {
        M_JACK
    } else if r < jack + gild {
        M_GILT
    } else if lvl(K_CLOCKWORK) > 0 && r > 0.93 {
        M_CLOCK
    } else if day >= 2 && q < 0.12 {
        M_DART
    } else if day >= 3 && q < 0.21 {
        M_SPLITTER
    } else if day >= 3 && q < 0.29 {
        M_BOMB
    } else if day >= 4 && q < 0.37 {
        M_PHANTOM
    } else if r > 0.7 {
        M_BRUTE
    } else {
        M_SHADE
    };
    let k = &KINDS[kind as usize];
    Mark {
        id,
        kind,
        hp: k.hp,
        max_hp: k.hp,
        u: 0.06 + 0.78 * h(1.1),
        v: 0.24 + 0.64 * h(2.3),
        born,
        life: k.life,
        seed: h(3.9),
        flash: 0.0,
        struck: 0.0,
        again: 0,
    }
}

fn special(kind: u32, u: f32, v: f32, born: f32, id: u32, hp: f32, seed: f32) -> Mark {
    Mark { id, kind, hp, max_hp: hp, u, v, born, life: KINDS[kind as usize].life, seed, flash: 0.0, struck: 0.0, again: 0 }
}

fn spawn_due(ctx: &Ctx) {
    let cap = 9 + 3 * lvl(K_LURE) as usize;
    let mut alive = ctx.world.query::<&Mark>().iter().count();
    let mut l = ctx.world.res_mut::<Loop>();
    let mut fresh = Vec::new();
    let day = l.day;
    while l.t >= l.base_at {
        if alive < cap {
            fresh.push(new_mark(0, l.base_i, l.base_at, l.next_id, day));
            l.next_id += 1;
            l.spawned += 1;
            alive += 1;
        }
        l.base_i += 1;
        l.base_at += 0.8 - 0.35 * (l.base_at / 20.0).min(1.0);
    }
    let lure = lvl(K_LURE);
    if lure > 0 {
        while l.t >= l.lure_at {
            if alive < cap {
                fresh.push(new_mark(1, l.lure_i, l.lure_at, l.next_id, day));
                l.next_id += 1;
                l.spawned += 1;
                alive += 1;
            }
            l.lure_i += 1;
            l.lure_at += 1.6 / lure as f32;
        }
    }
    // A boss every fourteen seconds from the third day.
    if day >= 3 && l.t >= l.boss_at {
        let at = l.boss_at;
        fresh.push(special(M_BOSS, 0.5, 0.48, at, l.next_id, 12.0 + 6.0 * day as f32, hash(at)));
        l.next_id += 1;
        l.spawned += 1;
        l.boss_at += 14.0;
        sfx("boss");
    }
    // Treasure, once or twice a day.
    let chest_times = [3.5, 11.0];
    while (l.chests as usize) < (lvl(K_TREASURE) as usize).min(2) && l.t >= chest_times[l.chests as usize] {
        let at = chest_times[l.chests as usize];
        fresh.push(special(M_CHEST, 0.25 + 0.5 * hash(at * 3.0 + day as f32), 0.4 + 0.3 * hash(at), at, l.next_id, 8.0 + 2.0 * day as f32, hash(at * 7.0)));
        l.next_id += 1;
        l.chests += 1;
    }
    drop(l);
    for m in fresh {
        ctx.world.spawn((m,));
    }
}

// ---------------------------------------------------------------- strikes

fn strike(ctx: &mut Ctx, v: &View, e: Entity, dmg: f32, src: u32) {
    let Some(mut m) = ctx.world.get::<Mark>(e).map(|m| *m) else { return };
    let vis = v.vis();
    let t = ctx.world.res::<Loop>().t;
    if phased(&m, t) {
        return;
    }
    let clock = ctx.world.res::<Site>().clock;
    let pos = mark_pos(&m, vis, t);
    let r = mark_r(m.kind);
    let chance = match src {
        SRC_PLAYER | SRC_GHOST => crit_chance(),
        SRC_BIRD if lvl(K_RAZOR) > 0 => crit_chance() + 0.1 * lvf(K_RAZOR),
        _ => 0.0,
    };
    let crit = hash(clock * 91.7 + m.id as f32 * 3.3 + src as f32) < chance;
    let dmg = if crit { dmg * 3.0 } else { dmg };
    m.hp -= dmg;
    m.flash = 1.0;
    let mut executed = false;
    if m.hp > 0.0 && lvl(K_EXEC) > 0 && m.hp <= m.max_hp * if m.kind == M_BOSS { 0.15 } else { 0.34 } {
        m.hp = 0.0;
        executed = true;
    }
    let (combo, ready_now) = {
        let mut l = ctx.world.res_mut::<Loop>();
        l.combo += 1;
        l.best_combo = l.best_combo.max(l.combo);
        l.combo_left = window();
        let was = l.meter >= 1.0;
        if lvl(K_ALLOUT) > 0 && l.phase == RUNNING {
            l.meter = (l.meter + if lvl(K_ALLOUT) >= 2 { 1.0 / 26.0 } else { 1.0 / 40.0 }).min(1.0);
        }
        if crit {
            l.crits += 1;
            l.hitstop = 0.1;
            if lvl(K_BULLET) > 0 {
                l.slowmo = l.slowmo.max(0.5 * lvf(K_BULLET));
            }
        } else if src == SRC_PLAYER {
            l.hitstop = l.hitstop.max(0.06);
        }
        (l.combo, !was && l.meter >= 1.0)
    };
    let shown = (dmg * 97.0 + hash(clock * 3.1 + m.id as f32) * 30.0) as u32;
    let side = rnd() - 0.5;
    if matches!(src, SRC_PLAYER | SRC_GHOST | SRC_BIRD | SRC_MOON) || crit {
        pop(
            &shown.to_string(),
            pos + vec2(side * 40.0, -r * 0.5),
            if crit { 66.0 } else { 44.0 },
            if crit { GOLD } else { PAPER },
            None,
            side * 0.4,
            vec2(side * 320.0, -560.0),
            0.75,
            true,
        );
    }
    if crit {
        pop("ONE MORE!", pos + vec2(0.0, -r - 70.0), 64.0, PAPER, Some(RED), -0.12, vec2(0.0, -70.0), 0.95, false);
        sfx("crit");
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = (s.shake + 0.45).min(1.4);
        s.aberration = s.aberration.max(0.6);
    } else if src == SRC_PLAYER {
        sfx("hit");
    }
    if executed {
        pop("EXECUTED", pos + vec2(0.0, r + 40.0), 40.0, PAPER, Some(INK), 0.08, vec2(0.0, 60.0), 0.8, false);
    }
    throw_sparks(ctx, pos, if crit { 12 } else { 4 }, src != SRC_GHOST);
    if [10, 25, 50, 100, 200, 500, 1000].contains(&combo) {
        pop(&format!("{combo} HITS!"), pos + vec2(0.0, -r - 140.0), 90.0, INK, Some(GOLD), -0.1, vec2(0.0, -90.0), 1.2, false);
        sfx("combo");
    }
    if ready_now {
        pop("ALL-OUT READY", pos + vec2(0.0, r + 80.0), 56.0, PAPER, Some(INK), 0.06, vec2(0.0, -40.0), 1.3, false);
        sfx("ready");
    }
    if crit && lvl(K_SHOW) > 0 && matches!(src, SRC_PLAYER | SRC_GHOST) {
        let mut others: Vec<Entity> = marks(ctx).iter().map(|(oe, _)| *oe).filter(|oe| *oe != e).collect();
        let n = others.len();
        for i in 0..3.min(n) {
            let j = (rnd() * others.len() as f32) as usize % others.len();
            let target = others.swap_remove(j);
            FX.with(|fx| fx.borrow_mut().chains.push(Chain { target, due: clock + 0.1 + i as f32 * 0.08, from: pos, dmg: damage() * 2.0, style: 1 }));
        }
    }
    if m.hp <= 0.0 {
        kill(ctx, v, e, m, pos, crit, src, -m.hp);
    } else if let Some(mut mm) = ctx.world.get_mut::<Mark>(e) {
        mm.hp = m.hp;
        mm.flash = 1.0;
    }
}

#[allow(clippy::too_many_arguments)]
fn kill(ctx: &mut Ctx, v: &View, e: Entity, m: Mark, pos: Vec2, crit: bool, src: u32, over: f32) {
    let vis = v.vis();
    let clock = ctx.world.res::<Site>().clock;
    let gain = {
        let mut l = ctx.world.res_mut::<Loop>();
        let mut gain = KINDS[m.kind as usize].ink * greed() * combo_mult(l.combo);
        if crit {
            gain *= if lvl(K_MIDAS) > 0 { 5.0 } else { 2.0 };
        }
        if src == SRC_ALLOUT {
            gain *= if lvl(K_ALLOUT) >= 3 { 3.0 } else { 2.0 };
        }
        if src == SRC_BIRD {
            gain *= 1.0 + 0.4 * lvf(K_NEST);
        }
        if lvl(K_GOLDEN) > 0 && l.length - l.t < 5.0 {
            gain *= 2.0;
        }
        if lvl(K_ALCHEMY) > 0 {
            gain *= 2.0;
        }
        l.ink += gain;
        if m.kind != M_MINI {
            l.kills += 1;
        }
        if matches!(src, SRC_GHOST | SRC_BIRD | SRC_CROW) {
            l.assists += 1;
        }
        if src == SRC_ALLOUT {
            l.burst_ink += gain;
        }
        if m.kind == M_CLOCK {
            l.length += if lvl(K_CLOCKWORK) >= 2 { 5.0 } else { 3.0 };
        }
        gain
    };
    if m.kind == M_CLOCK && lvl(K_HOURGLASS) > 0 {
        TAPE_LEFT.with(|t| t.set(t.get() + lvf(K_HOURGLASS)));
    }
    ctx.world.despawn(e);
    let r = mark_r(m.kind);
    let color = kind_color(m.kind, clock, m.seed);
    let anchor = ink_anchor(v);
    let rand: Vec<f32> = (0..80).map(|_| rnd()).collect();
    let big = m.kind == M_BOSS || m.kind == M_CHEST;
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        for i in 0..if big { 22 } else { 10 } {
            let a = rand[i % 20] * TAU + i as f32;
            let s = 300.0 + 700.0 * rand[i % 10 + 10];
            fx.debris.push(Debris {
                pos,
                vel: vec2(a.cos(), a.sin()) * s * if big { 1.5 } else { 1.0 } - vec2(0.0, 300.0),
                rot: rand[i % 10 + 20] * TAU,
                spin: (rand[i % 10 + 30] - 0.5) * 20.0,
                age: 0.0,
                life: 0.6 + 0.4 * rand[i % 10 + 40],
                size: r * (0.25 + 0.35 * rand[i % 10 + 50]) * if big { 0.6 } else { 1.0 },
                color: if i % 3 == 0 { PAPER } else if i % 3 == 1 { INK } else { color },
            });
        }
        for i in 0..2 {
            let off = vec2(rand[60 + i] - 0.5, rand[62 + i] - 0.5) * r * 1.2;
            fx.splats.push(Splat {
                pos: pos + off,
                r: r * (1.1 + 0.8 * rand[64 + i]) * if i == 0 { 1.0 } else { 0.6 },
                rot: rand[66 + i] * TAU,
                seed: rand[68 + i] * 100.0,
                color: if i == 0 { color } else { INK },
                age: 0.0,
            });
        }
        if fx.splats.len() > 40 {
            let n = fx.splats.len() - 40;
            fx.splats.drain(..n);
        }
        let n = ((gain / 8.0).ceil() as usize).clamp(2, 16);
        for i in 0..n {
            let a = rand[(70 + i) % 80] * TAU;
            fx.drops.push(InkDrop {
                from: pos,
                bend: pos + vec2(a.cos(), a.sin()) * (120.0 + 160.0 * rand[(i * 7) % 80]) + (pos - anchor).normalize_or_zero() * 80.0,
                age: -(i as f32) * 0.025,
                life: 0.55 + 0.25 * rand[(i * 3 + 1) % 80],
                value: gain / n as f32,
                color: if matches!(m.kind, M_GILT | M_CHEST | M_JACK) { GOLD } else if i % 4 == 0 { PAPER } else { RED },
            });
        }
        fx.inflight += gain;
        fx.shocks.push(Shock { pos, r: r * 2.6, age: 0.0, life: 0.35, color: PAPER, layer: OVER });
        fx.shocks.push(Shock { pos, r: r * 4.2, age: 0.0, life: 0.5, color, layer: OVER });
    });
    spray(pos, if big { 60 } else { 22 }, if big { 2600.0 } else { 1900.0 }, color);
    match m.kind {
        M_CLOCK => pop(&format!("+{} SEC", if lvl(K_CLOCKWORK) >= 2 { 5 } else { 3 }), pos + vec2(0.0, -r - 30.0), 60.0, INK, Some(CYAN), -0.08, vec2(0.0, -120.0), 1.1, false),
        M_GILT | M_JACK | M_CHEST | M_BOSS => {
            let label = format!("+{}", fmt(gain as f64));
            pop(&label, pos + vec2(0.0, -r - 30.0), if big { 96.0 } else { 70.0 }, INK, Some(GOLD), -0.08, vec2(0.0, -120.0), 1.3, false);
            sfx("gold");
        }
        M_SPLITTER => {
            let t = ctx.world.res::<Loop>().t;
            let (u, vv) = ((pos.x - vis.x) / vis.w, (pos.y - vis.y) / vis.h);
            for i in 0..3 {
                let id = {
                    let mut l = ctx.world.res_mut::<Loop>();
                    l.next_id += 1;
                    l.next_id - 1
                };
                ctx.world.spawn((special(M_MINI, u, vv, t, id, 1.0, m.seed + i as f32 / 3.0),));
            }
        }
        _ => {}
    }
    if big {
        let mut s = ctx.world.res_mut::<Site>();
        s.flash = 0.5;
        s.shake = 1.3;
        s.aberration = 1.0;
        drop(s);
        throw_sparks(ctx, pos, 30, true);
    }
    sfx("kill");
    {
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = (s.shake + 0.16).min(1.2);
    }
    // What a death sets off.
    if m.kind == M_BOMB {
        blast(pos, 270.0, 2.0 + damage(), 0.1, ORANGE, clock);
    }
    if lvl(K_DETONATE) > 0 && !matches!(src, SRC_BLAST | SRC_SHARD) {
        blast(pos, 130.0 + 30.0 * lvf(K_DETONATE), 0.5 * damage() * lvf(K_DETONATE), 0.06, RED, clock);
    }
    if lvl(K_PHOENIX) > 0 && src == SRC_BIRD {
        blast(pos, 210.0, 1.0 + damage(), 0.08, ORANGE, clock);
    }
    let t = ctx.world.res::<Loop>().t;
    let mut near: Vec<(Entity, f32)> = marks(ctx).iter().filter(|(_, om)| !phased(om, t)).map(|(oe, om)| (*oe, mark_pos(om, vis, t).distance(pos))).filter(|(_, d)| *d < 700.0).collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        let arcs = lvl(K_CHAIN) as usize;
        if arcs > 0 && !matches!(src, SRC_ARC | SRC_ALLOUT | SRC_SHARD | SRC_BLAST) {
            for (i, (oe, _)) in near.iter().take(arcs).enumerate() {
                fx.chains.push(Chain { target: *oe, due: clock + 0.09 + i as f32 * 0.07, from: pos, dmg: damage(), style: 0 });
            }
        }
        let shards = if lvl(K_SHRAP) > 0 { 1 + 2 * lvl(K_SHRAP) as usize } else { 0 };
        if shards > 0 && !matches!(src, SRC_SHARD | SRC_BLAST) && !near.is_empty() {
            for i in 0..shards {
                let (oe, d) = near[i % near.len()];
                if d < 420.0 {
                    fx.chains.push(Chain { target: oe, due: clock + 0.05 + i as f32 * 0.03, from: pos, dmg: 1.0, style: 2 });
                }
            }
        }
        if lvl(K_OVERKILL) > 0 && over >= 0.5
            && let Some((oe, _)) = near.first()
        {
            fx.chains.push(Chain { target: *oe, due: clock + 0.07, from: pos, dmg: over * 0.5 * lvf(K_OVERKILL), style: 1 });
        }
    });
}

// ---------------------------------------------------------------- update

/// Where ink flies to: the counter in the day's panel.
fn ink_anchor(v: &View) -> Vec2 {
    let r = panel_rect(v);
    vec2(r.x + r.w - 90.0, r.y + 62.0)
}

fn panel_rect(v: &View) -> Rect {
    let vis = v.vis();
    if v.portrait { Rect::new(200.0, vis.y + 20.0, 600.0, 104.0) } else { Rect::new(700.0, 20.0, 520.0, 104.0) }
}

fn idle_rect(v: &View) -> Rect {
    let vis = v.vis();
    if v.portrait { Rect::new(190.0, vis.y + 26.0, 520.0, 130.0) } else { Rect::new(700.0, 22.0, 430.0, 110.0) }
}

/// The game's per-frame step, before the page draws: time, spawns, strikes, ghosts, birds,
/// and the marks themselves.
pub fn update(ctx: &mut Ctx) {
    let f = frame_raw(ctx);
    let v = f.view;
    let vis = v.vis();
    set_blocked(false);
    let (intro, page, clock) = {
        let s = ctx.world.res::<Site>();
        (s.intro, s.page, s.clock)
    };
    let rew = rewinding() > 0.5;
    let real = if rew { 0.0 } else { f.dt };
    let mut l = lp(ctx);

    // Keys.
    if intro >= 2.4 && !rew {
        if ctx.input.pressed(Key::L) && matches!(l.phase, IDLE | RESULTS) {
            begin(ctx);
            if page == LOOP {
                go(ctx, MENU, vis.center());
            }
            l = lp(ctx);
        }
        if l.phase == RUNNING && l.meter >= 1.0 && ctx.input.pressed(Key::Q) && !marks(ctx).is_empty() {
            start_allout(ctx);
            l = lp(ctx);
        }
    }

    // Effects that outlive frames.
    tick_fx(ctx, &v, real);
    REWIND_FX.with(|r| r.set(0.0));

    match l.phase {
        RUNNING => {
            let mut dt = real;
            let mut stopped = false;
            {
                let mut lm = ctx.world.res_mut::<Loop>();
                if lm.hitstop > 0.0 {
                    lm.hitstop -= real;
                    dt *= 0.08;
                }
                if lm.freeze > 0.0 {
                    lm.freeze -= real;
                    dt = 0.0;
                } else if lvl(K_FREEZE) > 0 {
                    lm.freeze_cd -= real;
                    if lm.freeze_cd <= 0.0 {
                        lm.freeze = 1.0 + 1.0 * lvf(K_FREEZE);
                        lm.freeze_cd = 8.0;
                        stopped = true;
                    }
                }
                if lm.slowmo > 0.0 {
                    lm.slowmo -= real;
                    dt *= 0.35;
                }
                lm.t += dt;
                lm.combo_left -= dt;
                if lm.combo_left <= 0.0 && lm.combo > 0 {
                    let c = lm.combo;
                    lm.combo = 0;
                    drop(lm);
                    if c >= 5 {
                        let at = combo_at(&v);
                        pop("BREAK", at + vec2(-120.0, 120.0), 54.0, PAPER, Some(INK), 0.1, vec2(0.0, 260.0), 0.8, false);
                    }
                }
            }
            if stopped {
                sfx("stop");
                pop("TIME STOP", vis.center() + vec2(0.0, -260.0), 110.0, INK, Some(CYAN), -0.06, vec2(0.0, -30.0), 1.4, false);
                ctx.world.res_mut::<Site>().aberration = 1.0;
            }
            if lvl(K_MURDER) > 0 {
                let go_now = {
                    let mut lm = ctx.world.res_mut::<Loop>();
                    lm.crow_cd -= real;
                    let due = lm.crow_cd <= 0.0;
                    if due {
                        lm.crow_cd = 7.0;
                    }
                    due
                };
                if go_now {
                    FX.with(|fx| fx.borrow_mut().sweep = Some(Sweep { x: vis.x - 300.0, hit: Vec::new() }));
                    sfx("crow");
                }
            }
            spawn_due(ctx);
            let t = ctx.world.res::<Loop>().t;
            // Marks that outstay their life slip away, unless they get a second go.
            for (e, m) in marks(ctx) {
                if t - m.born > m.life {
                    let p = mark_pos(&m, vis, t);
                    if lvl(K_DEJAVU) > 0 && m.again == 0 && m.kind != M_BOSS {
                        if let Some(mut mm) = ctx.world.get_mut::<Mark>(e) {
                            mm.born = t;
                            mm.again = 1;
                            mm.u = 1.0 - mm.u;
                        }
                        pop("AGAIN", p, 36.0, INK, Some(CYAN), 0.05, vec2(0.0, -80.0), 0.7, false);
                        continue;
                    }
                    ctx.world.despawn(e);
                    shock(p, mark_r(m.kind) * 1.4, 0.3, INK, OVER);
                    if lvl(K_SCAV) > 0 {
                        let gain = KINDS[m.kind as usize].ink * greed() * lvf(K_SCAV) / 3.0;
                        ctx.world.res_mut::<Loop>().ink += gain;
                        pop(&format!("+{}", fmt(gain as f64)), p, 34.0, VIOLET, None, 0.0, vec2(0.0, -80.0), 0.7, false);
                    } else {
                        pop("ESCAPED", p, 30.0, PAPER.alpha(0.7), None, 0.0, vec2(0.0, -80.0), 0.6, false);
                    }
                } else if m.flash > 0.0
                    && let Some(mut mm) = ctx.world.get_mut::<Mark>(e)
                {
                    mm.flash = (mm.flash - real * 6.0).max(0.0);
                }
            }
            player_input(ctx, &f, t, real);
            ghosts(ctx, &v, t);
            familiars(ctx, &f, t, real);
            chains(ctx, &v, clock);
            blasts(ctx, &v, clock);
            crows(ctx, &v, t, real);
            // The countdown's last ten seconds beat like a heart.
            let (length, combo, overtime) = {
                let lm = ctx.world.res::<Loop>();
                (lm.length, lm.combo, lm.overtime)
            };
            let left = length - t;
            let beat = left.ceil() as i32;
            if left < 10.0 && left > 0.0 && beat != BEAT.with(|b| b.get()) {
                BEAT.with(|b| b.set(beat));
                sfx("beat");
                ctx.world.res_mut::<Site>().aberration += 0.25;
            }
            if left <= 0.0 {
                if lvl(K_OVERTIME) > 0 && combo >= 25 {
                    if !overtime {
                        ctx.world.res_mut::<Loop>().overtime = true;
                        pop("OVERTIME!", vis.center() + vec2(0.0, -240.0), 120.0, INK, Some(GOLD), -0.08, vec2(0.0, -30.0), 1.5, false);
                        sfx("allout");
                    }
                } else {
                    let mut lm = ctx.world.res_mut::<Loop>();
                    lm.phase = TIMEUP;
                    lm.phase_t = 0.0;
                    lm.combo = 0;
                    drop(lm);
                    clear_history();
                    sfx("reset");
                }
            }
        }
        ALLOUT => {
            let pt = {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase_t += real;
                lm.phase_t
            };
            for (e, m) in marks(ctx) {
                if m.struck > 0.0 && pt >= m.struck {
                    let p = mark_pos(&m, vis, l.t);
                    let a = hash(m.seed * 9.0) * PI;
                    let d = vec2(a.cos(), a.sin()) * 900.0;
                    slash(p - d, p + d, 26.0, 0.3, PAPER, false);
                    slash(p - d * 0.8, p + d * 0.8, 9.0, 0.3, RED, false);
                    sfx("slash");
                    if let Some(mut mm) = ctx.world.get_mut::<Mark>(e) {
                        mm.struck = 0.0;
                        mm.again = 0;
                    }
                    let hp = m.hp;
                    strike(ctx, &v, e, if m.kind == M_BOSS { (damage() * 12.0).min(hp) } else { 999.0 }, SRC_ALLOUT);
                }
            }
            if pt >= ALLOUT_LEN {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase = RUNNING;
                lm.hitstop = 0.0;
            }
        }
        TIMEUP => {
            let pt = {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase_t += real;
                lm.phase_t
            };
            REWIND_FX.with(|r| r.set((PI * (pt / TIMEUP_LEN).min(1.0)).sin()));
            if pt > 1.0 {
                clear::<Mark>(ctx);
                clear::<Familiar>(ctx);
            }
            if pt >= TIMEUP_LEN {
                end_day(ctx);
            }
        }
        RESULTS => {
            ctx.world.res_mut::<Loop>().phase_t += real;
        }
        FINALE => {
            let pt = {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase_t += real;
                lm.phase_t
            };
            if pt > 1.15 && page != CONTACT {
                {
                    let mut s = ctx.world.res_mut::<Site>();
                    s.preset = 3;
                }
                shader_preset(3);
                go(ctx, CONTACT, FINALE_AT.with(|a| a.get()));
                ctx.world.res_mut::<Site>().flash = 1.0;
            }
            // Confetti.
            if pt > 1.3 && pt < 7.5 && clock - SPARK_AT.with(|s| s.get()) > 0.12 {
                SPARK_AT.with(|s| s.set(clock));
                let at = vec2(vis.x + rnd() * vis.w, vis.y + rnd() * vis.h);
                throw_sparks(ctx, at, 10, rnd() < 0.5);
                shock(at, 160.0, 0.5, if rnd() < 0.5 { GOLD } else { RED }, TOP);
            }
            if pt > 3.0 && f.pressed {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase_t = lm.phase_t.max(FINALE_LEN - 1.0);
            }
            if pt >= FINALE_LEN {
                ctx.world.res_mut::<Loop>().phase = IDLE;
            }
        }
        _ => {}
    }
    if modal(ctx) {
        set_blocked(true);
    }

    // Draw: splats behind the page, marks and debris over it.
    let l = lp(ctx);
    draw_splats(&v, &l);
    if l.freeze > 0.0 && l.phase == RUNNING {
        // Stopped time: the world washes cyan and a clock face hangs over it.
        let k = (l.freeze * 3.0).min(1.0);
        let r = v.visible;
        quad4(SHAPE, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], CYAN.alpha(0.12 * k));
        let c = v.p(vis.center());
        ring(SHAPE, c, 420.0 * v.scale, 6.0 * v.scale, CYAN.alpha(0.35 * k), 72);
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let d = vec2(a.cos(), a.sin());
            line(SHAPE, c + d * 380.0 * v.scale, c + d * 410.0 * v.scale, 6.0 * v.scale, CYAN.alpha(0.35 * k));
        }
    }
    let shrink = if l.phase == TIMEUP { 1.0 - ease_in_out(l.phase_t / 0.9) } else { 1.0 };
    let pointer = f.pointer;
    let mut nearest: Option<(Vec2, f32, f32)> = None;
    let mut all = marks(ctx);
    // Far ones first: big marks sit behind small ones.
    all.sort_by(|a, b| mark_r(b.1.kind).total_cmp(&mark_r(a.1.kind)));
    for (_, m) in all {
        let p = mark_pos(&m, vis, l.t);
        draw_mark(ctx, &v, &m, p, l.t, shrink, pointer, clock);
        let d = p.distance(pointer);
        let r = mark_r(m.kind);
        if l.phase == RUNNING && f.present && d < r + reach() && !phased(&m, l.t) && nearest.is_none_or(|(_, nd, _)| d < nd) {
            nearest = Some((p, d, r));
        }
    }
    if let Some((p, _, r)) = nearest
        && !web_touch()
    {
        lock_on(&v, p, r, clock);
    }
    draw_birds(ctx, &v, clock);
    draw_fx_over(ctx, &v, clock);
    if l.phase == RUNNING && f.present && !web_touch() {
        reticle(&v, pointer, &l, clock);
    }
}

/// The cursor strikes by itself, a few times a second, at every mark within reach.
fn player_input(ctx: &mut Ctx, f: &Frame, t: f32, real: f32) {
    let v = f.view;
    let vis = v.vis();
    // `?bot` plays by itself, for testing: it holds the pointer on the oldest solid mark, and
    // with the all-out meter full it fires it.
    let mut f = Frame { ..*f };
    if web_flag("bot") {
        let full = ctx.world.res::<Loop>().meter >= 1.0;
        if full && !marks(ctx).is_empty() && ctx.world.res::<Loop>().phase == RUNNING {
            start_allout(ctx);
            return;
        }
        if let Some((_, m)) = marks(ctx).iter().find(|(_, m)| !phased(m, t)) {
            f.pointer = mark_pos(m, vis, t);
            f.present = true;
        }
    }
    let f = &f;
    let reach = reach();
    let all = marks(ctx);
    let hits: Vec<(Entity, Vec2)> = all
        .iter()
        .filter(|(_, m)| !phased(m, t) && mark_pos(m, vis, t).distance(f.pointer) < mark_r(m.kind) + reach)
        .map(|(e, m)| (*e, mark_pos(m, vis, t)))
        .collect();
    let over = all.iter().any(|(_, m)| mark_pos(m, vis, t).distance(f.pointer) < mark_r(m.kind) + 10.0);
    if f.present && over {
        set_blocked(true);
    }
    let uv = (f.pointer - vis.pos()) / vis.size();
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        if c.samples.last().is_none_or(|s| t - s.0 >= 1.0 / 30.0) {
            c.samples.push((t, uv));
        }
    });
    let (fire, moon) = {
        let mut l = ctx.world.res_mut::<Loop>();
        l.atk = (l.atk - real).max(-1.0);
        let fire = f.present && l.atk <= 0.0 && !hits.is_empty();
        let mut moon = false;
        if fire {
            l.atk = 1.0 / rate();
            l.strikes += 1;
            moon = lvl(K_MOON) > 0 && l.strikes % 20 == 0;
        }
        (fire, moon)
    };
    if !fire {
        return;
    }
    CUR.with(|c| c.borrow_mut().clicks.push((t, uv)));
    set_blocked(true);
    let clock = ctx.world.res::<Site>().clock;
    STRUCK_AT.with(|s| s.set(clock));
    let rot = rnd() * TAU;
    let targets: Vec<Vec2> = hits.iter().map(|h| h.1).collect();
    FX.with(|fx| fx.borrow_mut().cuts.push(Cut { pos: f.pointer, age: 0.0, rot, hits: targets }));
    shock(f.pointer, reach + 150.0, 0.32, RED, OVER);
    shock(f.pointer, reach + 70.0, 0.2, PAPER, OVER);
    spray(f.pointer, 10, 1500.0, RED);
    {
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = (s.shake + 0.32).min(1.3);
        s.aberration = s.aberration.max(0.45);
        s.flash = s.flash.max(0.1);
    }
    sfx("strike");
    for (e, p) in hits {
        // Two cuts cross on every mark struck: ink under paper under a red edge.
        let a = rnd() * PI;
        let d = vec2(a.cos(), a.sin()) * (mark_r(0) * 2.6);
        let d2 = rotate(d, 1.75) * 0.75;
        slash(p - d, p + d, 30.0, 0.22, INK, false);
        slash(p - d * 0.96, p + d * 0.96, 20.0, 0.22, PAPER, false);
        slash(p - d * 0.8, p + d * 0.8, 7.0, 0.22, RED, false);
        slash(p - d2, p + d2, 16.0, 0.18, PAPER, false);
        spray(p, 14, 1700.0, RED);
        strike(ctx, &v, e, damage(), SRC_PLAYER);
    }
    if moon {
        crimson_moon(ctx, &v);
    }
}

fn crimson_moon(ctx: &mut Ctx, v: &View) {
    FX.with(|fx| fx.borrow_mut().moon = Some(0.0));
    sfx("moon");
    {
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = 1.2;
        s.aberration = 1.0;
    }
    for (e, _) in marks(ctx) {
        strike(ctx, v, e, damage() * 3.0, SRC_MOON);
    }
}

/// Past days replay: each ghost walks the path it walked and strikes where it struck.
fn ghosts(ctx: &mut Ctx, v: &View, t: f32) {
    let n = lvl(K_ECHO) as usize;
    if n == 0 {
        return;
    }
    let vis = v.vis();
    let from = GHOST_T.with(|g| g.get()).min(t);
    GHOST_T.with(|g| g.set(t));
    let mut strikes = Vec::new();
    RECS.with(|r| {
        let recs = r.borrow();
        for rec in recs.iter().rev().take(n) {
            for (ct, uv) in &rec.clicks {
                if *ct > from && *ct <= t {
                    strikes.push(vis.pos() + *uv * vis.size());
                }
            }
        }
    });
    let dmg = damage() * (1.0 + lvf(K_CHAMBER));
    for p in strikes {
        shock(p, 70.0, 0.3, CYAN, OVER);
        sfx("ghost");
        let reach = reach();
        let hits: Vec<Entity> = marks(ctx).iter().filter(|(_, m)| mark_pos(m, vis, t).distance(p) < mark_r(m.kind) + reach).map(|(e, _)| *e).collect();
        for e in hits {
            strike(ctx, v, e, dmg, SRC_GHOST);
        }
    }
}

fn draw_ghosts(ctx: &mut Ctx, v: &View, t: f32) {
    let n = lvl(K_ECHO) as usize;
    if n == 0 {
        return;
    }
    let vis = v.vis();
    let k = kit();
    let mut shown = Vec::new();
    RECS.with(|r| {
        let recs = r.borrow();
        for rec in recs.iter().rev().take(n) {
            let i = rec.samples.partition_point(|s| s.0 <= t);
            if i == 0 || i >= rec.samples.len() {
                continue;
            }
            let trail: Vec<Vec2> = rec.samples[i.saturating_sub(10)..i].iter().map(|s| vis.pos() + s.1 * vis.size()).collect();
            shown.push((rec.day, trail));
        }
    });
    for (day, trail) in shown {
        let Some(&p) = trail.last() else { continue };
        for (j, w) in trail.windows(2).enumerate() {
            let fade = j as f32 / trail.len() as f32;
            line(OVER, v.p(w[0]), v.p(w[1]), 7.0 * v.scale * fade, CYAN.alpha(0.5 * fade));
        }
        let pp = v.p(p);
        let pulse = 1.0 + (t * 6.0).sin() * 0.12;
        ring(OVER, pp, 40.0 * pulse * v.scale, 3.0 * v.scale, CYAN.alpha(0.6), 32);
        burst(OVER, pp, 16.0 * v.scale, 36.0 * v.scale, 5, 1.0, t * 2.0, CYAN.alpha(0.9));
        burst(OVER, pp, 9.0 * v.scale, 22.0 * v.scale, 5, 1.0, t * 2.0, INK.alpha(0.8));
        let lt = Txt::new(OVERTEXT, k.monob, 17.0, INK);
        let label = format!("DAY {day}");
        let sz = text_size(ctx, v, &lt, &label);
        slab(OVER, v.r(Rect::new(p.x + 34.0, p.y + 22.0, sz.x + 20.0, sz.y + 6.0)), 5.0 * v.scale, CYAN);
        text(ctx, v, p + vec2(44.0, 25.0), lt, &label);
    }
}

fn familiars(ctx: &mut Ctx, f: &Frame, t: f32, dt: f32) {
    let v = f.view;
    let vis = v.vis();
    let all: Vec<(Entity, Familiar)> = ctx.world.query::<&Familiar>().iter().map(|(e, b)| (e, *b)).collect();
    if all.is_empty() || dt <= 0.0 {
        return;
    }
    let ms: Vec<(Entity, Mark)> = marks(ctx).into_iter().filter(|(_, m)| !phased(m, t)).collect();
    let swift = lvf(K_SWIFT);
    let hawk = lvl(K_HAWK) > 0;
    for (e, mut b) in all {
        let home = f.pointer + rotate(vec2(150.0, 0.0), t * 2.0 + b.index as f32 * 2.1);
        let mut accel = (home - b.pos) * 14.0 - b.vel * 4.0;
        let mut hit = None;
        if b.rest > 0.0 {
            b.rest -= dt;
        } else {
            let dist = |m: &Mark| mark_pos(m, vis, t).distance(b.pos);
            let target = if hawk {
                ms.iter().max_by(|a, c| KINDS[a.1.kind as usize].ink.total_cmp(&KINDS[c.1.kind as usize].ink).then(dist(&c.1).total_cmp(&dist(&a.1))))
            } else {
                ms.iter().min_by(|a, c| dist(&a.1).total_cmp(&dist(&c.1)))
            };
            if let Some((me, mm)) = target {
                let mp = mark_pos(mm, vis, t);
                let to = mp - b.pos;
                let d = to.length();
                accel = to / d.max(1.0) * 6500.0 * (1.0 + 0.25 * swift) * if b.big { 0.55 } else { 1.0 } - b.vel * 1.5;
                if d < mark_r(mm.kind) + if b.big { 70.0 } else { 20.0 } {
                    hit = Some((*me, mp));
                    b.rest = if b.big { 1.4 } else { 0.8 * (1.0 - 0.22 * swift) };
                    let dir = to / d.max(1.0);
                    b.vel = -dir * 700.0 + vec2(-dir.y, dir.x) * 500.0;
                }
            }
        }
        b.vel += accel * dt;
        let cap = if b.big { 1300.0 } else { 1800.0 * (1.0 + 0.2 * swift) };
        let sp = b.vel.length();
        if sp > cap {
            b.vel *= cap / sp;
        }
        b.pos += b.vel * dt;
        if let Some(mut bm) = ctx.world.get_mut::<Familiar>(e) {
            *bm = b;
        }
        if let Some((me, mp)) = hit {
            let dmg = (damage() + lvf(K_TALONS)) * if b.big { 3.0 } else { 1.0 } * if lvl(K_WINGS) > 0 { 2.0 } else { 1.0 };
            shock(b.pos, if b.big { 160.0 } else { 60.0 }, 0.25, GOLD, OVER);
            strike(ctx, &v, me, dmg, SRC_BIRD);
            if lvl(K_DIVE) > 0 {
                let r = 60.0 + 60.0 * lvf(K_DIVE);
                shock(mp, r, 0.3, GOLD, OVER);
                let near: Vec<Entity> = marks(ctx).iter().filter(|(oe, om)| *oe != me && mark_pos(om, vis, t).distance(mp) < r + mark_r(om.kind)).map(|(oe, _)| *oe).collect();
                for oe in near {
                    strike(ctx, &v, oe, dmg * 0.5, SRC_BIRD);
                }
            }
        }
    }
}

fn chains(ctx: &mut Ctx, v: &View, clock: f32) {
    let due: Vec<Chain> = FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        let (now, later): (Vec<Chain>, Vec<Chain>) = fx.chains.drain(..).partition(|c| clock >= c.due);
        fx.chains = later;
        now
    });
    let t = ctx.world.res::<Loop>().t;
    for c in due {
        let Some(m) = ctx.world.get::<Mark>(c.target).map(|m| *m) else { continue };
        let p = mark_pos(&m, v.vis(), t);
        let src = match c.style {
            0 => {
                slash(c.from, p, 10.0, 0.3, CYAN, true);
                slash(c.from, p, 4.0, 0.3, PAPER, true);
                SRC_ARC
            }
            1 => {
                let d = (p - c.from).normalize_or_zero() * 160.0;
                slash(p - d, p + d, 22.0, 0.25, PAPER, false);
                slash(p - d, p + d, 8.0, 0.25, RED, false);
                SRC_ARC
            }
            _ => {
                slash(c.from, p, 6.0, 0.18, GOLD, false);
                SRC_SHARD
            }
        };
        sfx("slash");
        strike(ctx, v, c.target, c.dmg, src);
    }
}

fn blasts(ctx: &mut Ctx, v: &View, clock: f32) {
    let due: Vec<Blast> = FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        let (now, later): (Vec<Blast>, Vec<Blast>) = fx.blasts.drain(..).partition(|b| clock >= b.due);
        fx.blasts = later;
        now
    });
    let vis = v.vis();
    let t = ctx.world.res::<Loop>().t;
    for b in due {
        shock(b.pos, b.r, 0.4, b.color, OVER);
        shock(b.pos, b.r * 0.6, 0.3, PAPER, OVER);
        let (rot, seed) = (rnd() * TAU, rnd() * 100.0);
        FX.with(|fx| fx.borrow_mut().splats.push(Splat { pos: b.pos, r: b.r * 0.5, rot, seed, color: b.color, age: 0.0 }));
        throw_sparks(ctx, b.pos, 14, true);
        sfx("boom");
        {
            let mut s = ctx.world.res_mut::<Site>();
            s.shake = (s.shake + 0.5).min(1.4);
        }
        let hits: Vec<Entity> = marks(ctx).iter().filter(|(_, m)| mark_pos(m, vis, t).distance(b.pos) < b.r + mark_r(m.kind) * 0.5).map(|(e, _)| *e).collect();
        for e in hits {
            strike(ctx, v, e, b.dmg, SRC_BLAST);
        }
    }
}

/// The crows' sweep: a wall of wings crossing left to right, striking each mark it passes.
fn crows(ctx: &mut Ctx, v: &View, t: f32, dt: f32) {
    let vis = v.vis();
    let Some(x) = FX.with(|fx| fx.borrow().sweep.as_ref().map(|s| s.x)) else { return };
    let x = x + 2600.0 * dt;
    let hit: Vec<u32> = FX.with(|fx| fx.borrow().sweep.as_ref().map(|s| s.hit.clone()).unwrap_or_default());
    let fresh: Vec<(Entity, u32)> = marks(ctx).iter().filter(|(_, m)| mark_pos(m, vis, t).x < x && !hit.contains(&m.id)).map(|(e, m)| (*e, m.id)).collect();
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        if x > vis.x + vis.w + 400.0 {
            fx.sweep = None;
        } else if let Some(s) = fx.sweep.as_mut() {
            s.x = x;
            s.hit.extend(fresh.iter().map(|(_, id)| *id));
        }
    });
    let dmg = damage() * 2.0 + birds() as f32;
    for (e, _) in fresh {
        strike(ctx, v, e, dmg, SRC_CROW);
    }
}

fn start_allout(ctx: &mut Ctx) {
    let ms = marks(ctx);
    let n = ms.len().max(1) as f32;
    let step = (0.85 / n).min(0.12);
    for (i, (e, _)) in ms.iter().enumerate() {
        if let Some(mut m) = ctx.world.get_mut::<Mark>(*e) {
            m.struck = 1.3 + i as f32 * step;
        }
    }
    let mut l = ctx.world.res_mut::<Loop>();
    l.phase = ALLOUT;
    l.phase_t = 0.0;
    l.meter = 0.0;
    l.burst_ink = 0.0;
    drop(l);
    sfx("allout");
    let mut s = ctx.world.res_mut::<Site>();
    s.flash = 0.6;
    s.shake = 1.2;
    s.aberration = 1.0;
}

fn rank_bonus(rank: u32) -> f32 {
    let base = [1.0, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5][rank.min(7) as usize];
    1.0 + (base - 1.0) * (1.0 + lvf(K_ROLLER))
}

fn end_day(ctx: &mut Ctx) {
    let mut l = lp(ctx);
    // The S ranks want nearly every mark and a combo that hardly breaks.
    let ratio = l.kills as f32 / l.spawned.max(1) as f32;
    let chain = l.best_combo as f32 / l.spawned.max(1) as f32;
    l.rank = if ratio >= 0.98 && chain >= 2.5 {
        7
    } else if ratio >= 0.95 && chain >= 1.8 {
        6
    } else if ratio >= 0.9 && chain >= 1.3 {
        5
    } else if ratio >= 0.85 && chain >= 0.9 {
        4
    } else if ratio >= 0.65 {
        3
    } else if ratio >= 0.4 {
        2
    } else {
        1
    };
    l.banked = l.ink * rank_bonus(l.rank);
    l.phase = RESULTS;
    l.phase_t = 0.0;
    let day = l.day;
    SAVE.with(|s| {
        let mut s = s.borrow_mut();
        if day > s.days {
            s.days = day;
            s.bank += l.banked as f64;
            s.spilled += l.banked as f64;
            s.best = s.best.max(l.rank);
        }
    });
    persist();
    let rec = CUR.with(|c| std::mem::take(&mut *c.borrow_mut()));
    RECS.with(|r| {
        let mut r = r.borrow_mut();
        r.push(rec);
        if r.len() > 3 {
            r.remove(0);
        }
    });
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.splats.clear();
        fx.sweep = None;
    });
    STAGE.with(|s| s.set(0));
    *ctx.world.res_mut::<Loop>() = l;
}

// ---------------------------------------------------------------- drawing: world

fn tick_fx(ctx: &mut Ctx, v: &View, dt: f32) {
    let _ = v;
    let mut arrived = false;
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        for p in &mut fx.pops {
            p.age += dt;
            p.at += p.vel * dt;
            p.vel *= (-3.0 * dt).exp();
            if p.fall {
                p.vel.y += 1500.0 * dt;
            }
        }
        fx.pops.retain(|p| p.age < p.life);
        let mut landed = 0.0;
        for d in &mut fx.drops {
            d.age += dt;
            if d.age >= d.life {
                landed += d.value;
            }
        }
        fx.drops.retain(|d| d.age < d.life);
        if landed > 0.0 {
            fx.inflight = (fx.inflight - landed).max(0.0);
            fx.bump = 1.0;
            arrived = true;
        }
        for d in &mut fx.debris {
            d.age += dt;
            d.pos += d.vel * dt;
            d.vel.y += 1800.0 * dt;
            d.rot += d.spin * dt;
        }
        fx.debris.retain(|d| d.age < d.life);
        for s in &mut fx.splats {
            s.age += dt;
        }
        for s in &mut fx.shocks {
            s.age += dt;
        }
        fx.shocks.retain(|s| s.age < s.life);
        for s in &mut fx.slashes {
            s.age += dt;
        }
        fx.slashes.retain(|s| s.age < s.life);
        for c in &mut fx.cuts {
            c.age += dt;
        }
        fx.cuts.retain(|c| c.age < 0.45);
        for p in &mut fx.streaks {
            p.age += dt;
            p.pos += p.vel * dt;
            p.vel *= (-5.0 * dt).exp();
            p.vel.y += 1100.0 * dt;
        }
        fx.streaks.retain(|p| p.age < p.life);
        if let Some(m) = fx.moon.as_mut() {
            *m += dt;
        }
        if fx.moon.is_some_and(|m| m > 0.7) {
            fx.moon = None;
        }
        fx.bump = approach(fx.bump, 0.0, 9.0, dt);
    });
    if arrived {
        sfx("coin");
    }
    let _ = ctx;
}

fn draw_splats(v: &View, l: &Loop) {
    let center = v.vis().center();
    let suck = if l.phase == TIMEUP { ease_in_out(l.phase_t / 1.0) } else { 0.0 };
    FX.with(|fx| {
        let fx = fx.borrow();
        for s in &fx.splats {
            let grow = ease_out_back(s.age / 0.14);
            let r = s.r * grow * (1.0 - suck);
            if r <= 0.5 {
                continue;
            }
            let p = v.p(s.pos.lerp(center, suck));
            // Older splats soak into the page.
            let a = if l.phase == IDLE || l.phase == RESULTS { 0.0 } else { 0.8 * (1.0 - ((s.age - 6.0) / 6.0).clamp(0.0, 0.7)) };
            let blob: Vec<Vec2> = (0..20)
                .map(|i| {
                    let ang = s.rot + i as f32 / 20.0 * TAU;
                    let k = 0.72 + 0.28 * hash(s.seed + i as f32 * 0.71) + 0.18 * (ang * 3.0 + s.seed).sin();
                    p + vec2(ang.cos(), ang.sin()) * r * k * v.scale
                })
                .collect();
            poly(SHAPE, &blob, s.color.alpha(a));
            for i in 0..5 {
                let ang = s.rot + hash(s.seed + i as f32) * TAU;
                let dist = r * (1.05 + 0.5 * hash(s.seed * 2.0 + i as f32));
                disc(SHAPE, p + vec2(ang.cos(), ang.sin()) * dist * v.scale, r * 0.1 * (0.5 + hash(s.seed + i as f32 * 3.0)) * v.scale, s.color.alpha(a), 8);
            }
        }
    });
}

fn draw_fx_over(ctx: &mut Ctx, v: &View, clock: f32) {
    let vis = v.vis();
    let (sweep, moon) = FX.with(|fx| {
        let fx = fx.borrow();
        for d in &fx.debris {
            let k = 1.0 - d.age / d.life;
            let p = v.p(d.pos);
            let s = d.size * v.scale * k.sqrt();
            let pts = [0.0, 2.3, 4.1].map(|a: f32| p + rotate(vec2(a.cos(), a.sin()) * s, d.rot));
            poly(OVER, &pts, d.color);
        }
        for s in &fx.shocks {
            let k = s.age / s.life;
            let r = s.r * ease_out_expo(k) * v.scale;
            ring(s.layer, v.p(s.pos), r, 10.0 * (1.0 - k) * v.scale + 1.0, s.color.alpha(1.0 - k), 40);
        }
        for s in &fx.slashes {
            let k = s.age / s.life;
            let w = s.width * (1.0 - k) * v.scale;
            if s.jag {
                let n = 7;
                let mut prev = s.a;
                for i in 1..=n {
                    let q = s.a.lerp(s.b, i as f32 / n as f32);
                    let d = (s.b - s.a).normalize_or_zero();
                    let jit = if i == n { 0.0 } else { (hash(i as f32 + s.age.floor() + s.a.x) - 0.5) * 60.0 };
                    let q = q + vec2(-d.y, d.x) * jit;
                    line(OVER, v.p(prev), v.p(q), w, s.color);
                    prev = q;
                }
            } else {
                let grow = ease_out_expo(k * 3.0);
                line(OVER, v.p(s.a), v.p(s.a.lerp(s.b, grow)), w, s.color);
            }
        }
        for p in &fx.streaks {
            let k = 1.0 - p.age / p.life;
            let a = v.p(p.pos);
            let b = v.p(p.pos - p.vel * 0.045);
            line(OVER, a, b, p.w * k * v.scale + 1.0, p.color.alpha(k.sqrt()));
        }
        for c in &fx.cuts {
            draw_cut(v, c, clock);
        }
        (fx.sweep.as_ref().map(|s| s.x), fx.moon)
    });
    // The crows: a ragged wall of wings with a dark wake.
    if let Some(x) = sweep {
        let k = kit();
        let wake = [v.p(vec2(x - 420.0, vis.y)), v.p(vec2(x + 40.0, vis.y)), v.p(vec2(x - 40.0, vis.y + vis.h)), v.p(vec2(x - 500.0, vis.y + vis.h))];
        quad4(OVER, wake, INK.alpha(0.3));
        for i in 0..14 {
            let y = vis.y + (i as f32 + 0.5) / 14.0 * vis.h;
            let lag = hash(i as f32 * 3.7) * 160.0;
            let flap = 1.0 + (clock * 22.0 + i as f32).sin() * 0.2;
            let s = 90.0 + 40.0 * hash(i as f32);
            let p = vec2(x - lag, y + (clock * 9.0 + i as f32).sin() * 20.0);
            ctx.draw.image(OVER, k.mark, v.r(Rect::new(p.x + 8.0, p.y + 8.0, s * flap, s))).anchor(0.5, 0.5).rot(0.3).tint(RED).z(3.0);
            ctx.draw.image(OVER, k.mark, v.r(Rect::new(p.x, p.y, s * flap, s))).anchor(0.5, 0.5).rot(0.3).tint(INK).z(3.0);
        }
    }
    // The red moon: a crescent that sweeps across and fades.
    if let Some(age) = moon {
        let k = age / 0.7;
        let c = vec2(vis.x + vis.w * (0.15 + 0.7 * ease_out_expo(k * 1.4)), vis.y + vis.h * 0.5);
        let r = vis.h * 0.55;
        let fade = 1.0 - ease_in_out((k - 0.4) / 0.6);
        let n = 40;
        let mut pts = Vec::new();
        for i in 0..=n {
            let a = -FRAC_PI_2 + i as f32 / n as f32 * PI;
            pts.push(c + vec2(a.cos(), a.sin()) * r);
        }
        for i in (0..=n).rev() {
            let a = -FRAC_PI_2 + i as f32 / n as f32 * PI;
            pts.push(c + vec2(-r * 0.35, 0.0) + vec2(a.cos() * 0.8, a.sin()) * r);
        }
        let layer: Vec<Vec2> = pts.iter().map(|p| v.p(*p)).collect();
        for i in 0..n {
            let j = 2 * n + 1 - i;
            quad4(TOP, [layer[i], layer[i + 1], layer[j - 1], layer[j]], RED.alpha(0.85 * fade));
        }
        for w in layer[..=n].windows(2) {
            line(TOP, w[0], w[1], 8.0 * v.scale, PAPER.alpha(fade));
        }
    }
}

/// The strike, drawn at the cursor: a jagged star punched out of the page, speed lines
/// thrown outward, and flickering bolts to every mark it struck.
fn draw_cut(v: &View, c: &Cut, clock: f32) {
    let k = c.age / 0.45;
    let p = v.p(c.pos);
    let s = v.scale;
    // The star: fast out, then it shrinks away.
    let ks = (c.age / 0.24).min(1.0);
    if ks < 1.0 {
        let grow = ease_out_expo((ks * 3.0).min(1.0)) * (1.0 - ease_in_out(ks));
        let r = 150.0 * grow * s;
        burst(OVER, p, r * 0.42, r * 1.15, 9, c.rot * 7.0, c.rot, INK);
        burst(OVER, p, r * 0.36, r * 0.95, 9, c.rot * 7.0, c.rot, RED);
        burst(OVER, p, r * 0.2, r * 0.55, 7, c.rot * 3.0, c.rot + 0.4, PAPER);
    }
    // Speed lines.
    for i in 0..16 {
        let a = c.rot + i as f32 / 16.0 * TAU + (hash(c.rot + i as f32) - 0.5) * 0.3;
        let d = vec2(a.cos(), a.sin());
        let long = 0.6 + 0.8 * hash(c.rot * 3.0 + i as f32);
        let r0 = (50.0 + 380.0 * ease_out_expo(k)) * s;
        let r1 = r0 + (140.0 * long * (1.0 - k)) * s;
        let w = (if i % 2 == 0 { 9.0 } else { 5.0 }) * (1.0 - k) * s;
        line(OVER, p + d * r0, p + d * r1, w, if i % 3 == 0 { RED } else { PAPER }.alpha(1.0 - k));
    }
    // Bolts to the marks struck, flickering.
    if c.age < 0.16 {
        let fade = 1.0 - c.age / 0.16;
        for (j, h) in c.hits.iter().enumerate() {
            let q = v.p(*h);
            let d = (q - p).normalize_or_zero();
            let side = vec2(-d.y, d.x);
            let n = 7;
            let mut prev = p;
            for i in 1..=n {
                let at = p.lerp(q, i as f32 / n as f32);
                let jit = if i == n { 0.0 } else { (hash(i as f32 * 1.7 + j as f32 + (clock * 40.0).floor()) - 0.5) * 70.0 * s };
                let at = at + side * jit;
                line(OVER, prev, at, 12.0 * fade * s, RED.alpha(fade));
                line(OVER, prev, at, 4.0 * fade * s, PAPER.alpha(fade));
                prev = at;
            }
        }
    }
}

/// The cursor's reticle: a ring that fills, and three fangs that close in as the next
/// strike charges, kicked back out when it lands.
fn reticle(v: &View, pointer: Vec2, l: &Loop, clock: f32) {
    let c = v.p(pointer);
    let s = v.scale;
    let charge = 1.0 - (l.atk * rate()).clamp(0.0, 1.0);
    let ready = charge >= 1.0;
    let kick = 1.0 - ((clock - STRUCK_AT.with(|t| t.get())) / 0.25).clamp(0.0, 1.0);
    let pulse = if ready { 1.0 + (clock * 16.0).sin() * 0.05 } else { 1.0 };
    let rr = (reach() + 44.0) * s * (1.0 + 0.45 * ease_out_expo(kick)) * pulse;
    ring(OVER, c, rr, 2.0 * s, PAPER.alpha(0.25 + 0.3 * kick), 48);
    let n = (40.0 * charge) as usize;
    let w = (3.0 + 5.0 * charge) * s;
    for i in 0..n {
        let a0 = -FRAC_PI_2 + i as f32 / 40.0 * TAU;
        let a1 = -FRAC_PI_2 + (i + 1) as f32 / 40.0 * TAU;
        line(OVER, c + vec2(a0.cos(), a0.sin()) * rr, c + vec2(a1.cos(), a1.sin()) * rr, w, RED.alpha(0.55 + 0.4 * charge));
    }
    let close = ease_in_out(charge);
    let spin = clock * 1.2 + charge * charge * PI * 1.5;
    for i in 0..3 {
        let a = spin + i as f32 / 3.0 * TAU;
        let d = vec2(a.cos(), a.sin());
        let side = vec2(-d.y, d.x);
        let dist = rr * (2.1 - 1.1 * close);
        let tip = c + d * (dist - 18.0 * s);
        let b0 = c + d * (dist + 26.0 * s) + side * 15.0 * s;
        let b1 = c + d * (dist + 26.0 * s) - side * 15.0 * s;
        let o = vec2(4.0, 4.0) * s;
        poly(OVER, &[tip + o, b0 + o, b1 + o], INK.alpha(0.8));
        poly(OVER, &[tip, b0, b1], if ready { PAPER } else { RED }.alpha(0.5 + 0.5 * close));
    }
    if ready {
        for i in 0..4 {
            let a = i as f32 * FRAC_PI_2 + clock * 3.0;
            let d = vec2(a.cos(), a.sin());
            line(OVER, c + d * 8.0 * s, c + d * 20.0 * s, 4.0 * s, RED);
        }
    }
    disc(OVER, c, 5.0 * s * (1.0 + kick), PAPER, 12);
}

fn eyes(v: &View, p: Vec2, r: f32, look: Vec2, alpha: f32, angry: bool, white: Color) {
    for s in [-1.0f32, 1.0] {
        let c = p + vec2(s * r * 0.32, -r * 0.06);
        let ew = if angry { r * 0.2 } else { r * 0.18 };
        poly(OVER, &almond(c, ew, ew * 0.62, s * 0.4).iter().map(|q| v.p(*q)).collect::<Vec<_>>(), INK.alpha(alpha));
        poly(OVER, &almond(c, ew * 0.8, ew * 0.48, s * 0.4).iter().map(|q| v.p(*q)).collect::<Vec<_>>(), white.alpha(alpha));
        disc(OVER, v.p(c + look * r * 0.05), r * 0.065 * v.scale, INK.alpha(alpha), 10);
        if angry {
            let b0 = c + vec2(-s * r * 0.2, -r * 0.2);
            let b1 = c + vec2(s * r * 0.14, -r * 0.1);
            line(OVER, v.p(b0), v.p(b1), r * 0.08 * v.scale, INK.alpha(alpha));
        }
    }
}

fn almond(c: Vec2, w: f32, h: f32, rot: f32) -> Vec<Vec2> {
    [(-1.0, 0.0), (-0.5, -0.8), (0.4, -1.0), (1.0, -0.2), (0.6, 0.6), (-0.3, 0.7)]
        .iter()
        .map(|(x, y)| c + rotate(vec2(x * w, y * h), rot))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn draw_mark(ctx: &mut Ctx, v: &View, m: &Mark, pos: Vec2, t: f32, shrink: f32, pointer: Vec2, clock: f32) {
    let kd = &KINDS[m.kind as usize];
    let age = t - m.born;
    let grow = ease_out_back(age / 0.35) * shrink;
    if grow <= 0.01 {
        return;
    }
    let left = m.life - age;
    let blink = if left < 1.5 { 0.55 + 0.45 * ((clock * 26.0).sin() * 0.5 + 0.5) } else { 1.0 };
    let alpha = blink * if phased(m, t) { 0.25 } else { 1.0 };
    let r = kd.r * grow * (1.0 + m.flash * 0.2);
    let col = kind_color(m.kind, clock, m.seed);
    let s0 = m.seed * 40.0;
    // A halo in the mark's own colour lifts it off whatever is behind.
    burst(OVER, v.p(pos), r * 0.95 * v.scale, r * 1.5 * v.scale, 9, m.seed * 9.0 + (clock * 8.0).floor(), clock * 0.4, col.alpha(0.24 * alpha));
    let kick = m.flash * 0.9;
    let rot = match m.kind {
        M_CLOCK => Mat3::from_rotation_y((age * 1.3 + s0).sin() * 0.55 + kick) * Mat3::from_rotation_x((age * 0.9).cos() * 0.25),
        M_BRUTE | M_CHEST => Mat3::from_rotation_y((age * 0.8 + s0).sin() * 0.5 + kick * 0.5) * Mat3::from_rotation_x(-0.28 + (age * 0.7).cos() * 0.1),
        M_DART => {
            let dir = if m.seed < 0.5 { 1.0 } else { -1.0 };
            Mat3::from_rotation_z(dir * FRAC_PI_2 * 0.6) * Mat3::from_rotation_y(age * 14.0)
        }
        M_BOSS => Mat3::from_rotation_y(age * 0.5 + kick) * Mat3::from_rotation_x(0.3 + (age * 0.4).sin() * 0.2),
        _ => Mat3::from_rotation_y(age * (0.9 + m.seed) + s0 + kick) * Mat3::from_rotation_x(age * 0.6 + s0 * 0.5),
    };
    let solid = Solid::new(pos, r, rot);
    solid.draw(OVER, v, kd.shape, col, alpha, 5.0, if m.flash > 0.45 { 1.0 } else { 0.0 });
    let look = (pointer - pos).normalize_or_zero();
    match m.kind {
        M_SHADE | M_SPLITTER | M_MINI | M_JACK => eyes(v, pos, r, look, alpha, false, PAPER),
        M_BOSS => {
            eyes(v, pos, r * 0.8, look, alpha, true, GOLD);
            // The boss's health, in a bar over it.
            let w = 300.0;
            let at = pos + vec2(-w * 0.5, -r * 1.6);
            slab(OVER, v.r(Rect::new(at.x - 6.0, at.y - 6.0, w + 12.0, 34.0)), 8.0 * v.scale, INK);
            slab(OVER, v.r(Rect::new(at.x, at.y, w * (m.hp / m.max_hp).clamp(0.0, 1.0), 22.0)), 6.0 * v.scale, RED);
            let k = kit();
            text(ctx, v, at + vec2(0.0, -26.0), Txt::new(OVERTEXT, k.anton, 30.0, PAPER).anchor(0.0, 0.5).rot(-0.04), "THE WARDEN");
        }
        M_PHANTOM => {
            for s in [-1.0f32, 1.0] {
                let c = pos + vec2(s * r * 0.28, -r * 0.05);
                poly(OVER, &almond(c, r * 0.16, r * 0.22, s * 0.2).iter().map(|q| v.p(*q)).collect::<Vec<_>>(), INK.alpha(alpha));
            }
        }
        M_BRUTE => {
            // A red mask on the front face, cracking as it takes damage.
            if solid.facing(vec3(0.0, 0.0, -1.0)) {
                let shape = [
                    (-1.0, -0.2), (-0.6, -0.62), (-0.2, -0.42), (0.0, -0.55), (0.2, -0.42), (0.6, -0.62),
                    (1.0, -0.2), (0.78, 0.25), (0.3, 0.42), (0.0, 0.3), (-0.3, 0.42), (-0.78, 0.25),
                ];
                let on = |x: f32, y: f32| v.p(solid.point(vec3(x * 0.5, y * 0.5 - 0.02, -0.63)));
                let pts: Vec<Vec2> = shape.iter().map(|(x, y)| on(*x, *y)).collect();
                poly(OVER, &pts, RED.alpha(alpha));
                for s in [-1.0f32, 1.0] {
                    let hole: Vec<Vec2> = (0..8).map(|i| {
                        let a = i as f32 / 8.0 * TAU;
                        on(s * 0.42 + a.cos() * 0.2, -0.12 + a.sin() * 0.12)
                    }).collect();
                    poly(OVER, &hole, INK.alpha(alpha));
                    disc(OVER, on(s * 0.42 + look.x * 0.06, -0.12 + look.y * 0.04), r * 0.06 * v.scale, GOLD.alpha(alpha), 8);
                }
                let cracks = ((m.max_hp - m.hp).max(0.0) * 1.5) as usize;
                for c in 0..cracks.min(6) {
                    let a = hash(m.seed + c as f32 * 5.1) * TAU;
                    let p0 = on(a.cos() * 0.15, a.sin() * 0.15);
                    let p1 = on((a + 0.3).cos() * 0.55, (a + 0.3).sin() * 0.55);
                    let p2 = on((a - 0.1).cos() * 0.95, (a - 0.1).sin() * 0.95);
                    line(OVER, p0, p1, 4.0 * v.scale, INK);
                    line(OVER, p1, p2, 3.0 * v.scale, INK);
                }
            }
        }
        M_CLOCK => {
            let z = if solid.facing(vec3(0.0, 0.0, -1.0)) { -0.24 } else { 0.24 };
            let on = |x: f32, y: f32| v.p(solid.point(vec3(x, y, z)));
            let face: Vec<Vec2> = (0..20).map(|i| {
                let a = i as f32 / 20.0 * TAU;
                on(a.cos() * 0.78, a.sin() * 0.78)
            }).collect();
            poly(OVER, &face, PAPER.alpha(alpha));
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                line(OVER, on(a.cos() * 0.56, a.sin() * 0.56), on(a.cos() * 0.7, a.sin() * 0.7), 3.0 * v.scale, INK);
            }
            let h1 = clock * 6.0 + m.seed * 9.0;
            let h2 = clock * 0.5;
            line(OVER, on(0.0, 0.0), on(h1.cos() * 0.6, h1.sin() * 0.6), 4.0 * v.scale, INK);
            line(OVER, on(0.0, 0.0), on(h2.cos() * 0.4, h2.sin() * 0.4), 6.0 * v.scale, RED);
        }
        M_BOMB => {
            // A lit fuse, and a skull of a face.
            let top = pos + vec2(0.0, -r * 0.95);
            let tip = top + vec2(r * 0.25, -r * 0.45);
            line(OVER, v.p(top), v.p(tip), 7.0 * v.scale, INK);
            line(OVER, v.p(top), v.p(tip), 3.0 * v.scale, PAPER);
            let fl = 0.8 + 0.4 * (clock * 40.0).sin();
            burst(OVER, v.p(tip), r * 0.12 * v.scale, r * 0.42 * fl * v.scale, 6, clock * 30.0, clock * 9.0, GOLD);
            burst(OVER, v.p(tip), r * 0.06 * v.scale, r * 0.22 * fl * v.scale, 5, clock * 20.0, -clock * 7.0, ORANGE);
            for s in [-1.0f32, 1.0] {
                disc(OVER, v.p(pos + vec2(s * r * 0.28, -r * 0.05)), r * 0.16 * v.scale, PAPER.alpha(alpha), 10);
                disc(OVER, v.p(pos + vec2(s * r * 0.28, -r * 0.02) + look * r * 0.05), r * 0.08 * v.scale, INK.alpha(alpha), 8);
            }
            line(OVER, v.p(pos + vec2(-r * 0.25, r * 0.35)), v.p(pos + vec2(r * 0.25, r * 0.35)), 5.0 * v.scale, PAPER.alpha(alpha));
        }
        M_CHEST => {
            if solid.facing(vec3(0.0, 0.0, -1.0)) {
                let on = |x: f32, y: f32| v.p(solid.point(vec3(x, y, -0.56)));
                for x in [-0.55f32, 0.55] {
                    line(OVER, on(x, -0.6), on(x, 0.6), 10.0 * v.scale, INK);
                }
                line(OVER, on(-0.85, -0.15), on(0.85, -0.15), 6.0 * v.scale, INK);
                let lock: Vec<Vec2> = (0..10).map(|i| {
                    let a = i as f32 / 10.0 * TAU;
                    on(a.cos() * 0.14, 0.05 + a.sin() * 0.16)
                }).collect();
                poly(OVER, &lock, INK);
                disc(OVER, on(0.0, 0.03), r * 0.04 * v.scale, GOLD, 8);
            }
            let tw = (clock * 3.0 + m.seed * 10.0).sin() * 0.5 + 0.5;
            burst(OVER, v.p(pos + vec2(r * 0.7, -r * 0.7)), 3.0 * v.scale, r * 0.3 * tw * v.scale, 4, 0.0, 0.0, PAPER);
        }
        M_GILT => {
            for i in 0..3 {
                let a = clock * 2.0 + i as f32 * 2.1;
                let q = pos + vec2(a.cos(), a.sin()) * r * 1.3;
                let tw = (clock * 9.0 + i as f32).sin() * 0.5 + 0.5;
                burst(OVER, v.p(q), 2.0 * v.scale, r * 0.25 * tw * v.scale, 4, 0.0, 0.0, PAPER);
            }
        }
        M_DART => {
            let dir = if m.seed < 0.5 { 1.0 } else { -1.0 };
            for i in 0..4 {
                let y = pos.y + (i as f32 - 1.5) * r * 0.35;
                let len = r * (1.6 + hash(i as f32 + (clock * 20.0).floor()) * 1.4);
                line(OVER, v.p(vec2(pos.x - dir * r * 0.9, y)), v.p(vec2(pos.x - dir * (r * 0.9 + len), y)), 4.0 * v.scale, ORANGE.alpha(0.7 * alpha));
            }
        }
        _ => {}
    }
    if m.max_hp > 1.0 && m.kind != M_BOSS {
        let n = m.max_hp.ceil() as usize;
        if n <= 6 {
            for i in 0..n {
                let q = v.p(pos + vec2((i as f32 - (n as f32 - 1.0) * 0.5) * 20.0, -r * 1.35));
                let col = if (i as f32) < m.hp { RED } else { INK.alpha(0.5) };
                let s = 8.0 * v.scale;
                quad4(OVER, [q + vec2(0.0, -s), q + vec2(s, 0.0), q + vec2(0.0, s), q + vec2(-s, 0.0)], INK);
                let s = 6.0 * v.scale;
                quad4(OVER, [q + vec2(0.0, -s), q + vec2(s, 0.0), q + vec2(0.0, s), q + vec2(-s, 0.0)], col);
            }
        } else {
            let w = 160.0;
            let at = pos + vec2(-w * 0.5, -r * 1.4);
            slab(OVER, v.r(Rect::new(at.x - 4.0, at.y - 4.0, w + 8.0, 20.0)), 5.0 * v.scale, INK);
            slab(OVER, v.r(Rect::new(at.x, at.y, w * (m.hp / m.max_hp).clamp(0.0, 1.0), 12.0)), 4.0 * v.scale, GOLD);
        }
    }
}

fn lock_on(v: &View, p: Vec2, r: f32, clock: f32) {
    let s = (r * 1.3 + (clock * 8.0).sin() * 4.0) * v.scale;
    let c = v.p(p);
    let rot = clock * 1.5;
    for i in 0..4 {
        let a = rot + i as f32 * PI * 0.5;
        let corner = c + rotate(vec2(s, s), a);
        let d1 = rotate(vec2(-s * 0.35, 0.0), a);
        let d2 = rotate(vec2(0.0, -s * 0.35), a);
        line(OVER, corner, corner + d1, 5.0 * v.scale, RED);
        line(OVER, corner, corner + d2, 5.0 * v.scale, RED);
    }
}

fn draw_birds(ctx: &mut Ctx, v: &View, clock: f32) {
    let all: Vec<Familiar> = ctx.world.query::<&Familiar>().iter().map(|(_, b)| *b).collect();
    if all.is_empty() {
        return;
    }
    let k = kit();
    for b in all {
        let ang = b.vel.y.atan2(b.vel.x);
        let flap = 1.0 + (clock * if b.big { 9.0 } else { 18.0 } + b.index as f32).sin() * 0.12;
        for i in (0..4).rev() {
            let p = b.pos - b.vel * 0.025 * i as f32;
            let size = if b.big { 190.0 } else { 76.0 } * (1.0 - i as f32 * 0.15);
            let col = if b.big { RED } else { GOLD };
            let col = if i == 0 { col } else { col.alpha(0.25) };
            if i == 0 {
                ctx.draw.image(OVER, k.mark, v.r(Rect::new(p.x + 6.0, p.y + 8.0, size * flap, size))).anchor(0.5, 0.5).rot(ang * 0.25).tint(INK.alpha(0.6)).z(3.0);
            }
            ctx.draw
                .image(OVER, k.mark, v.r(Rect::new(p.x, p.y, size * flap, size)))
                .anchor(0.5, 0.5)
                .rot(ang * 0.25 + (clock * 3.0 + b.index as f32).sin() * 0.15)
                .tint(col)
                .z(3.0);
        }
    }
}

// ---------------------------------------------------------------- hud

/// The day's panel, combos, numbers, and the screens between days. Drawn over everything.
pub fn hud(ctx: &mut Ctx) {
    let f = frame_raw(ctx);
    let v = f.view;
    let (intro, page) = {
        let s = ctx.world.res::<Site>();
        (s.intro, s.page)
    };
    if intro < 2.4 {
        return;
    }
    let l = lp(ctx);
    draw_ghosts(ctx, &v, l.t);
    match l.phase {
        IDLE => {
            if page != LOOP {
                launcher(ctx, &f);
            }
        }
        RUNNING | ALLOUT => {
            if l.phase == ALLOUT {
                allout(ctx, &f, &l);
            }
            day_panel(ctx, &f, &l);
            combo_panel(ctx, &f, &l);
            if l.phase == RUNNING && l.t < 2.2 {
                day_banner(ctx, &f, &l);
            }
        }
        TIMEUP => {
            day_panel(ctx, &f, &l);
            timeup(ctx, &f, &l);
        }
        RESULTS => results(ctx, &f, &l),
        _ => {}
    }
    draw_drops(&v);
    draw_pops(ctx, &v);
    if l.phase == FINALE {
        finale(ctx, &f, &l);
    }
}

fn draw_drops(v: &View) {
    let anchor = ink_anchor(v);
    FX.with(|fx| {
        let fx = fx.borrow();
        for d in &fx.drops {
            if d.age < 0.0 {
                continue;
            }
            let k = (d.age / d.life).clamp(0.0, 1.0);
            let e = k * k;
            let a = d.from.lerp(d.bend, e);
            let b = d.bend.lerp(anchor, e);
            let p = v.p(a.lerp(b, e));
            let s = (9.0 + 5.0 * (1.0 - k)) * v.scale;
            let rot = k * 9.0;
            quad4(TOP, [p + rotate(vec2(0.0, -s), rot), p + rotate(vec2(s * 0.7, 0.0), rot), p + rotate(vec2(0.0, s), rot), p + rotate(vec2(-s * 0.7, 0.0), rot)], d.color);
        }
    });
}

fn draw_pops(ctx: &mut Ctx, v: &View) {
    let k = kit();
    type Shown = (String, Vec2, f32, Color, Option<Color>, f32, f32);
    let pops: Vec<Shown> = FX.with(|fx| {
        fx.borrow()
            .pops
            .iter()
            .map(|p| {
                let inn = ease_out_back(p.age / 0.16);
                let out = 1.0 - ((p.age - p.life * 0.7) / (p.life * 0.3)).clamp(0.0, 1.0);
                (p.text.clone(), p.at, p.size, p.color, p.plate, p.rot, inn * out)
            })
            .collect()
    });
    for (s, at, size, color, plate, rot, sc) in pops {
        if sc <= 0.01 {
            continue;
        }
        let font = if plate.is_some() { k.abril } else { k.archivo };
        let t = Txt::new(TOPTEXT, font, size, color).anchor(0.5, 0.5).rot(rot).scale(sc);
        if let Some(pc) = plate {
            // Plated callouts are cards that flip open toward you and fold away as they go.
            let side = if hash(at.x * 0.37 + at.y) > 0.5 { 1.0 } else { -1.0 };
            let p = Persp::new(at, side * (0.3 + (1.0 - sc) * 1.1), -0.12, rot);
            let b = (text_size(ctx, v, &t, &s) + vec2(size * 0.5, size * 0.1)) * sc;
            quad4(TOP, p.slab(v, Rect::new(-b.x * 0.5 + 8.0, -b.y * 0.5 + 8.0, b.x, b.y), size * 0.15, 20.0), INK);
            quad4(TOP, p.slab(v, Rect::new(-b.x * 0.5, -b.y * 0.5, b.x, b.y), size * 0.15, 0.0), pc);
            ptext(ctx, v, &p, vec3(0.0, 0.0, -6.0), t.rot(0.0), &s, vec3(size * 0.01, size * 0.012, size * 0.04), 5, INK);
            continue;
        }
        text(ctx, v, at + vec2(4.0, 5.0), t.color(INK), &s);
        text(ctx, v, at, t, &s);
    }
}

fn affordable() -> bool {
    let sv = save();
    (1..N).any(|i| {
        let s = &SKILLS[i];
        let l = sv.levels[i] as usize;
        sv.levels[s.parent] > 0 && l < s.costs.len() && sv.bank >= s.costs[l]
    }) || (!sv.broken && GATES.iter().all(|g| sv.levels[*g] > 0) && sv.bank >= BREAK_COST)
}

/// The loop's emblem: a clock coin turning in 3D, its name orbiting it on a tilted ring. The
/// ring's far half passes behind the coin. `layers` are back shapes, back text, front shapes
/// and front text.
#[allow(clippy::too_many_arguments)]
fn emblem(ctx: &mut Ctx, v: &View, ring_plane: &Persp, size: f32, t: f32, hot: f32, layers: [Layer; 4], label_scale: f32) {
    let k = kit();
    let at = ring_plane.at;
    let rr = size * 1.5;
    let phase = -t * (0.7 + hot * 2.0);
    // The orbit's track: dashes, far half behind the coin.
    let n = 48;
    let mut front = Vec::new();
    for i in 0..n {
        if i % 2 == 1 {
            continue;
        }
        let a0 = i as f32 / n as f32 * TAU;
        let a1 = (i + 1) as f32 / n as f32 * TAU;
        let p0 = vec3(a0.cos() * rr * 1.18, a0.sin() * rr * 1.18, 0.0);
        let p1 = vec3(a1.cos() * rr * 1.18, a1.sin() * rr * 1.18, 0.0);
        let seg = (v.p(ring_plane.project3(p0)), v.p(ring_plane.project3(p1)));
        if ring_plane.depth(p0) > 0.0 {
            line(layers[0], seg.0, seg.1, 3.0 * v.scale, GOLD.alpha(0.5));
        } else {
            front.push(seg);
        }
    }
    let tt = Txt::new(layers[3], k.anton, size * 0.6 * label_scale, PAPER).anchor(0.5, 0.5);
    orbit_text(ctx, v, ring_plane, rr, phase, tt, "THE LOOP \u{b7} THE LOOP \u{b7} ", layers[1], layers[3]);
    // The coin, with a clock on its face.
    let flip = hot * (t * 7.0).sin() * 0.3;
    let rot = Mat3::from_rotation_y((t * 0.8).sin() * 0.45 + flip) * Mat3::from_rotation_x((t * 0.6).cos() * 0.25 - 0.15);
    let s = Solid::new(at, size, rot);
    s.draw(layers[2], v, COIN, RED, 1.0, 4.0, 0.0);
    let z = if s.facing(vec3(0.0, 0.0, -1.0)) { -0.24 } else { 0.24 };
    let on = |x: f32, y: f32| v.p(s.point(vec3(x, y, z)));
    let face: Vec<Vec2> = (0..24).map(|i| {
        let a = i as f32 / 24.0 * TAU;
        on(a.cos() * 0.8, a.sin() * 0.8)
    }).collect();
    poly(layers[2], &face, INK);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let len = if i % 3 == 0 { 0.5 } else { 0.62 };
        line(layers[2], on(a.cos() * len, a.sin() * len), on(a.cos() * 0.72, a.sin() * 0.72), if i % 3 == 0 { 4.0 } else { 2.5 } * v.scale, PAPER);
    }
    // The hands run backwards: it is a loop.
    let h1 = -t * 2.4 * (1.0 + hot * 3.0) - FRAC_PI_2;
    let h2 = -t * 0.2 - FRAC_PI_2;
    line(layers[2], on(0.0, 0.0), on(h1.cos() * 0.66, h1.sin() * 0.66), 3.5 * v.scale, RED);
    line(layers[2], on(0.0, 0.0), on(h2.cos() * 0.42, h2.sin() * 0.42), 6.0 * v.scale, PAPER);
    let hub: Vec<Vec2> = (0..10).map(|i| {
        let a = i as f32 / 10.0 * TAU;
        on(a.cos() * 0.1, a.sin() * 0.1)
    }).collect();
    poly(layers[2], &hub, RED);
    for (a, b) in front {
        line(layers[2], a, b, 3.0 * v.scale, GOLD.alpha(0.9));
    }
}

/// The way into the game when no day is running: the emblem and a plate to start a day.
fn launcher(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let r = idle_rect(v);
    let sv = save();
    let hot = f.present && r.contains(f.pointer);
    let hv = if hot { 1.0 } else { 0.0 };
    let por = v.portrait;
    let es = if por { 58.0 } else { 50.0 };
    let ec = vec2(r.x + es * 1.2, r.y + r.h * 0.52);
    // The plate, leaning back toward the emblem.
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    let px = ec.x + es * 1.5;
    let pw = r.x + r.w - px;
    let mut pp = Persp::new(vec2(px, r.y + r.h * 0.5), -0.32 + hv * 0.2, 0.06, -0.04).toward(ptr, ec, 600.0, 0.15);
    pp.focal = 900.0;
    let ph = r.h * 0.74;
    quad4(TOP, pp.slab(v, Rect::new(10.0, -ph * 0.5 + 10.0, pw, ph), 14.0, 16.0), if hot { INK } else { RED });
    quad4(TOP, pp.slab(v, Rect::new(0.0, -ph * 0.5, pw, ph), 14.0, 0.0), if hot { RED } else { INK });
    let face = pp.slab(v, Rect::new(0.0, -ph * 0.5, pw, ph), 14.0, 0.0);
    outline(TOP, &face, 2.0 * v.scale, PAPER.alpha(0.85));
    let big = if sv.days == 0 { "PLAY".to_string() } else { format!("DAY  {:02}", sv.days + 1) };
    let bt = Txt::new(TOPTEXT, k.abril, if por { 64.0 } else { 52.0 }, PAPER).anchor(0.0, 0.5).shear(-0.12);
    ptext(ctx, v, &pp, vec3(es * 0.9, -ph * 0.12, -4.0), bt, &big, vec3(0.6, 0.8, 2.5), 5, if hot { INK } else { RED });
    let sub = if sv.days == 0 { "15-SECOND TIME LOOP  [L]" } else { "THE SAME DAY AGAIN  [L]" };
    let st = Txt::new(TOPTEXT, k.monob, if por { 19.0 } else { 14.0 }, if hot { PAPER } else { GOLD }).anchor(0.0, 0.5);
    ptext(ctx, v, &pp, vec3(es * 0.95, ph * 0.3, -4.0), st, sub, Vec3::ZERO, 0, INK);
    // The emblem over the plate's end.
    let mut ring = Persp::new(ec, 0.12, -0.92, -0.32).toward(ptr, ec, 700.0, 0.2);
    ring.focal = 700.0;
    // A first visit: the emblem glows to say it can be played.
    if sv.days == 0 {
        burst(OVER, v.p(ec), es * 1.1 * v.scale, es * 1.9 * v.scale, 10, 2.0, f.t * 0.6, GOLD.alpha(0.5 + 0.3 * (f.t * 5.0).sin()));
    }
    emblem(ctx, v, &ring, es, f.t, hv, [OVER, OVERTEXT, TOP, TOPTEXT], 1.0);
    if hot {
        clickable();
        if f.pressed {
            sfx("select");
            begin(ctx);
        }
    }
    if sv.days > 0 {
        let br = Rect::new(r.x + r.w + 16.0, r.y + r.h * 0.5 - if por { 34.0 } else { 28.0 }, if por { 150.0 } else { 124.0 }, if por { 68.0 } else { 56.0 });
        if button(ctx, f, br, "SKILLS", if por { 30.0 } else { 24.0 }, false, None, (TOP, TOPTEXT)) {
            go(ctx, LOOP, f.pointer);
        }
        if affordable() {
            let d = vec2(br.x + br.w - 4.0, br.y + 2.0);
            disc(TOP, v.p(d), (9.0 + (f.t * 8.0).sin() * 2.0) * v.scale, GOLD, 14);
        }
    }
}

fn fmt(n: f64) -> String {
    let n = n.max(0.0).floor() as u64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn slab_quad(v: &View, r: Rect, lean: f32) -> [Vec2; 4] {
    let r = v.r(r);
    let lean = lean * v.scale;
    [vec2(r.x + lean, r.y), vec2(r.x + r.w + lean, r.y), vec2(r.x + r.w - lean, r.y + r.h), vec2(r.x - lean, r.y + r.h)]
}

fn day_panel(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let r = panel_rect(v);
    let left = (l.length - l.t).max(0.0);
    let urgent = left < 10.0;
    let shake = if urgent { vec2((f.t * 50.0).sin(), (f.t * 43.0).cos()) * 2.0 } else { Vec2::ZERO };
    let r = Rect::new(r.x + shake.x, r.y + shake.y, r.w, r.h);
    let lean = 16.0;
    slab(TOP, v.r(Rect::new(r.x + 10.0, r.y + 9.0, r.w, r.h)), lean * v.scale, if urgent { PAPER } else { RED });
    slab(TOP, v.r(r), lean * v.scale, INK);
    outline(TOP, &slab_quad(v, r, lean), 2.0 * v.scale, PAPER.alpha(0.8));
    text(ctx, v, vec2(r.x + 30.0, r.y + 24.0), Txt::new(TOPTEXT, k.anton, 18.0, PAPER.alpha(0.7)).anchor(0.0, 0.5), "DAY");
    text(ctx, v, vec2(r.x + 26.0, r.y + 62.0), Txt::new(TOPTEXT, k.abril, 58.0, RED).anchor(0.0, 0.5).rot(-0.05), &format!("{:02}", l.day));
    let secs = left.ceil() as u32;
    let clock = if l.overtime && left <= 0.0 {
        "OT".to_string()
    } else if secs >= 60 {
        format!("{}:{:02}", secs / 60, secs % 60)
    } else {
        format!("{secs}")
    };
    let beat = if urgent { 1.0 + (1.0 - left.fract()).powi(3) * 0.25 } else { 1.0 };
    let tcol = if l.freeze > 0.0 { CYAN } else if urgent { RED } else { PAPER };
    text(ctx, v, vec2(r.x + 230.0, r.y + 54.0), Txt::new(TOPTEXT, k.abril, 62.0, tcol).anchor(0.5, 0.5).scale(beat), &clock);
    let under = if l.freeze > 0.0 { "TIME STOPPED" } else if l.overtime && left <= 0.0 { "UNTIL THE COMBO BREAKS" } else { "SECONDS LEFT" };
    text(ctx, v, vec2(r.x + 230.0, r.y + 92.0), Txt::new(TOPTEXT, k.monob, 12.0, PAPER.alpha(0.6)).anchor(0.5, 0.5), under);
    // Time drains as a bar along the bottom edge.
    let frac = (left / l.length).clamp(0.0, 1.0);
    let bar = Rect::new(r.x + 18.0, r.y + r.h - 8.0, (r.w - 36.0) * frac, 6.0);
    slab(TOP, v.r(bar), 3.0 * v.scale, if urgent { RED } else { CYAN });
    let (inflight, bump) = FX.with(|fx| {
        let fx = fx.borrow();
        (fx.inflight, fx.bump)
    });
    let shown = (l.ink - inflight).max(0.0);
    text(ctx, v, vec2(r.x + r.w - 30.0, r.y + 24.0), Txt::new(TOPTEXT, k.anton, 18.0, PAPER.alpha(0.7)).anchor(1.0, 0.5), "INK");
    text(ctx, v, vec2(r.x + r.w - 28.0, r.y + 62.0), Txt::new(TOPTEXT, k.anton, 50.0, GOLD).anchor(1.0, 0.5).scale(1.0 + bump * 0.25), &fmt(shown as f64));
    // Under the panel: the all-out meter, the rewind tape, then what is helping.
    let mut y = r.y + r.h + 14.0;
    if lvl(K_ALLOUT) > 0 {
        let mr = Rect::new(r.x + 20.0, y, r.w - 40.0, 24.0);
        slab(TOP, v.r(mr), 8.0 * v.scale, INK.alpha(0.85));
        slab(TOP, v.r(Rect::new(mr.x, mr.y, mr.w * l.meter, mr.h)), 8.0 * v.scale, if l.meter >= 1.0 { GOLD } else { RED });
        if l.meter >= 1.0 && l.phase == RUNNING && !marks(ctx).is_empty() {
            let br = Rect::new(r.x + r.w * 0.5 - 150.0, y + 30.0, 300.0, 56.0);
            let jig = (f.t * 12.0).sin() * 3.0;
            if button(ctx, f, Rect::new(br.x + jig, br.y, br.w, br.h), "ALL-OUT!  [Q]", 30.0, true, None, (TOP, TOPTEXT)) {
                start_allout(ctx);
            }
            y += 70.0;
        } else {
            text(ctx, v, vec2(mr.x + 14.0, mr.y + 12.0), Txt::new(TOPTEXT, k.monob, 13.0, PAPER).anchor(0.0, 0.5), "ALL-OUT");
        }
        y += 34.0;
    }
    // The tape: seconds of the day that can still be rewound. Hold R, or hold the tape itself.
    if l.phase == RUNNING {
        let tape = TAPE_LEFT.with(|t| t.get());
        let max = tape_max();
        let tr = Rect::new(r.x + 20.0, y, r.w - 40.0, if v.portrait { 44.0 } else { 34.0 });
        let hot = f.present && tr.contains(f.pointer);
        let on = rewinding() > 0.5;
        if hot && f.down && tape > 0.0 {
            set_rewind(true);
        }
        if hot {
            clickable();
            set_blocked(true);
        }
        slab(TOP, v.r(Rect::new(tr.x + 5.0, tr.y + 5.0, tr.w, tr.h)), 8.0 * v.scale, if on { RED } else { INK.alpha(0.6) });
        slab(TOP, v.r(tr), 8.0 * v.scale, if on { PAPER } else { INK.alpha(0.9) });
        slab(TOP, v.r(Rect::new(tr.x + 3.0, tr.y + 3.0, (tr.w - 6.0) * (tape / max).clamp(0.0, 1.0), tr.h - 6.0)), 6.0 * v.scale, if tape <= 0.0 { INK } else if on { RED } else { CYAN.alpha(0.45) });
        // Two reels turning, backward while it rewinds.
        for (i, x) in [tr.x + 26.0, tr.x + tr.w - 26.0].iter().enumerate() {
            let c = v.p(vec2(*x, tr.y + tr.h * 0.5));
            let a = f.t * if on { -14.0 } else { 1.0 } + i as f32;
            ring(TOP, c, tr.h * 0.3 * v.scale, 3.0 * v.scale, if on { INK } else { PAPER }, 16);
            for j in 0..3 {
                let b = a + j as f32 * TAU / 3.0;
                line(TOP, c, c + vec2(b.cos(), b.sin()) * tr.h * 0.3 * v.scale, 2.5 * v.scale, if on { INK } else { PAPER });
            }
        }
        let label = if tape <= 0.0 { "TAPE SPENT".to_string() } else if web_touch() { format!("HOLD TO REWIND  {tape:.1}s") } else { format!("HOLD R TO REWIND  {tape:.1}s") };
        let lt = Txt::new(TOPTEXT, k.monob, if v.portrait { 19.0 } else { 14.0 }, if on { INK } else { PAPER }).anchor(0.5, 0.5);
        text(ctx, v, vec2(tr.x + tr.w * 0.5, tr.y + tr.h * 0.5), lt, &label);
        y += tr.h + 14.0;
    }
    let mut bits = Vec::new();
    let echoes = lvl(K_ECHO).min(RECS.with(|r| r.borrow().len() as u32));
    if echoes > 0 {
        bits.push(format!("{echoes} GHOST{}", if echoes > 1 { "S" } else { "" }));
    }
    if birds() > 0 {
        bits.push(format!("{} BIRD{}", birds(), if birds() > 1 { "S" } else { "" }));
    }
    if !bits.is_empty() {
        let bt = Txt::new(TOPTEXT, k.monob, if v.portrait { 18.0 } else { 14.0 }, CYAN).anchor(0.5, 0.5);
        let line = bits.join("   //   ");
        let sz = text_size(ctx, v, &bt, &line);
        slab(TOP, v.r(Rect::new(r.x + r.w * 0.5 - sz.x * 0.5 - 16.0, y - 4.0, sz.x + 32.0, 28.0)), 6.0 * v.scale, INK.alpha(0.85));
        text(ctx, v, vec2(r.x + r.w * 0.5, y + 10.0), bt, &line);
    }
}

fn combo_at(v: &View) -> Vec2 {
    let vis = v.vis();
    if v.portrait { vec2(1030.0, vis.y + 330.0) } else { vec2(1860.0, 330.0) }
}

fn combo_panel(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    if l.combo < 3 {
        return;
    }
    let v = &f.view;
    let k = kit();
    let at = combo_at(v);
    let fresh = (l.combo_left / window()).clamp(0.0, 1.0);
    let kick = ease_out_back(1.0 - (fresh - 0.85).max(0.0) / 0.15);
    let rot = -0.12;
    let n = l.combo.to_string();
    let size = 150.0 + (l.combo.min(100) as f32) * 0.8;
    let t = Txt::new(TOPTEXT, k.abril, size, PAPER).anchor(1.0, 0.5).shear(-0.15).scale(0.85 + 0.15 * kick);
    let jit = vec2((f.t * 60.0).sin(), (f.t * 47.0).cos()) * (l.combo.min(60) as f32 * 0.08);
    // The count is a card swung out from the screen's edge, flicked round by every hit.
    let mut p = Persp::new(at + jit, 0.42 + (1.0 - kick) * 0.9, -0.1 - (1.0 - kick) * 0.3, rot);
    p.focal = 1100.0;
    ptext(ctx, v, &p, Vec3::ZERO, t, &n, vec3(size * 0.01, size * 0.012, size * 0.05), 8, RED);
    let ht = Txt::new(TOPTEXT, k.anton, 40.0, INK).anchor(1.0, 0.5);
    let sz = text_size(ctx, v, &ht, "HIT COMBO");
    quad4(TOP, p.slab(v, Rect::new(-sz.x - 20.0, size * 0.55 - sz.y * 0.5 - 4.0, sz.x + 28.0, sz.y + 8.0), 8.0, -10.0), GOLD);
    ptext(ctx, v, &p, vec3(-6.0, size * 0.55, -10.0), ht, "HIT COMBO", Vec3::ZERO, 0, INK);
    let mt = Txt::new(TOPTEXT, k.monob, 22.0, GOLD).anchor(1.0, 0.5);
    ptext(ctx, v, &p, vec3(-6.0, size * 0.55 + 46.0, 0.0), mt, &format!("x{:.2} INK", combo_mult(l.combo)), Vec3::ZERO, 0, INK);
    // The window left before it breaks.
    let wr = at + rotate(vec2(-200.0, size * 0.55 + 80.0), rot);
    let w = 200.0 * fresh;
    line(TOP, v.p(wr), v.p(wr + rotate(vec2(w, 0.0), rot)), 6.0 * v.scale, PAPER);
}

fn day_banner(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let t = l.t;
    let inn = ease_out_expo(t / 0.35);
    let out = ease_in_out((t - 1.7) / 0.5);
    let c = vis.center() + vec2(out * vis.w * 1.2, 0.0);
    let rot = -0.08;
    let band_h = if v.portrait { 300.0 } else { 260.0 };
    // The band is a plane that swings in from edge-on and tips away as it leaves.
    let bp = Persp::new(c, 0.22 + (1.0 - inn) * 1.1 - out * 0.6, -0.08, rot);
    let bw = vis.w * 1.4 * inn;
    quad4(TOP, bp.slab(v, Rect::new(-bw * 0.5, -band_h * 0.5 + 16.0, bw, band_h), 0.0, 40.0), INK);
    quad4(TOP, bp.slab(v, Rect::new(-bw * 0.5, -band_h * 0.41, bw, band_h * 0.82), 0.0, 0.0), RED);
    let label = format!("DAY {:02}", l.day);
    let size = if v.portrait { 150.0 } else { 170.0 };
    let w = size * 0.62 * label.len() as f32;
    ransom(ctx, v, c + vec2(-w * 0.5, -30.0), &label, size, 3.0 + l.day as f32, t * 1.6, (TOP, TOPTEXT), false);
    let sub = news(l.day).unwrap_or(if l.day == 1 { "YOUR CURSOR STRIKES ON ITS OWN. THE DAY WILL REPEAT." } else { "THE SAME DAY. AGAIN." });
    let st = Txt::new(TOPTEXT, k.anton, 34.0, if news(l.day).is_some() { INK } else { PAPER }).anchor(0.5, 0.5);
    let sz = (text_size(ctx, v, &st, sub) + vec2(40.0, 10.0)) * inn;
    quad4(TOP, bp.slab(v, Rect::new(-sz.x * 0.5, size * 0.62 - sz.y * 0.5, sz.x, sz.y), 10.0, -20.0), if news(l.day).is_some() { GOLD } else { INK });
    ptext(ctx, v, &bp, vec3(0.0, size * 0.62, -20.0), st.alpha(inn), sub, Vec3::ZERO, 0, INK);
}

fn timeup(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let pt = l.phase_t;
    let dim = ease_in_out(pt / 0.5);
    let r = v.visible;
    quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], INK.alpha(0.55 * dim));
    let c = vis.center();
    let grow = ease_out_back(pt / 0.4);
    let rr = 230.0 * grow;
    ring(TOP, v.p(c), rr * v.scale, 18.0 * v.scale, PAPER, 64);
    ring(TOP, v.p(c), rr * 1.12 * v.scale, 4.0 * v.scale, RED, 64);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU;
        let d = vec2(a.cos(), a.sin());
        line(TOP, v.p(c + d * rr * 0.78), v.p(c + d * rr * 0.9), 8.0 * v.scale, PAPER);
    }
    let h1 = -pt * 16.0 - PI * 0.5;
    let h2 = -pt * 2.5 - PI * 0.5;
    line(TOP, v.p(c), v.p(c + vec2(h1.cos(), h1.sin()) * rr * 0.75), 10.0 * v.scale, RED);
    line(TOP, v.p(c), v.p(c + vec2(h2.cos(), h2.sin()) * rr * 0.5), 16.0 * v.scale, PAPER);
    disc(TOP, v.p(c), 18.0 * v.scale, RED, 16);
    if pt > 0.15 {
        let s = 1.0 + (1.0 - ease_out_back((pt - 0.15) / 0.3)) * 1.5;
        let size = if v.portrait { 170.0 } else { 190.0 };
        let t = Txt::new(TOPTEXT, k.abril, size, PAPER).anchor(0.5, 0.5).shear(-0.15).scale(s);
        let p = Persp::new(c, -0.3 + (s - 1.0) * 0.9, 0.12 - (s - 1.0) * 0.5, -0.08);
        ptext(ctx, v, &p, Vec3::ZERO, t, "DAY OVER", vec3(size * 0.012, size * 0.014, size * 0.05), 9, RED);
    }
}

fn rank_name(r: u32) -> &'static str {
    ["-", "C", "B", "A", "S", "S+", "SS", "SSS"][r.min(7) as usize]
}

fn results(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let pt = l.phase_t;
    let sv = save();
    let r = v.visible;
    quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], INK.alpha(0.86 * ease_in_out(pt / 0.3)));
    let por = v.portrait;
    let band = ease_out_expo(pt / 0.35);
    let title_at = if por { vec2(60.0, vis.y + 200.0) } else { vec2(90.0, 200.0) };
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    let tp = Persp::new(title_at, 0.26 + (1.0 - band) * 1.0, -0.06, -0.06).toward(ptr, vec2(960.0, 540.0), 960.0, 0.1);
    let bw = 2600.0 * band;
    quad4(TOP, tp.slab(v, Rect::new(500.0 - bw * 0.5, 10.0 - 105.0, bw, 210.0), 0.0, 30.0), RED);
    ransom(ctx, v, title_at + vec2(10.0, -130.0), &format!("DAY {:02}", l.day), if por { 64.0 } else { 52.0 }, 5.0 + l.day as f32, pt * 1.5, (TOP, TOPTEXT), false);
    let ts = if por { 160.0 } else { 170.0 };
    let tt = Txt::new(TOPTEXT, k.abril, ts, PAPER).anchor(0.0, 0.5).shear(-0.1);
    let slide = (1.0 - ease_out_expo(pt / 0.4)) * -900.0;
    ptext(ctx, v, &tp, vec3(slide, 0.0, -10.0), tt, "RESULTS", vec3(ts * 0.012, ts * 0.014, ts * 0.05), 8, INK);

    let bonus = rank_bonus(l.rank);
    let rows = [
        ("MARKS SHATTERED", format!("{} / {}", l.kills, l.spawned)),
        ("BEST COMBO", format!("{}", l.best_combo)),
        ("ONE MORES", format!("{}", l.crits)),
        ("GHOST AND BIRD ASSISTS", format!("{}", l.assists)),
        ("RANK BONUS", format!("x{bonus:.2}")),
    ];
    let (rx, mut ry, rw, rh) = if por { (60.0, vis.y + 360.0, 960.0, 80.0) } else { (110.0, 350.0, 820.0, 70.0) };
    let stage = STAGE.with(|s| s.get());
    let rp = Persp::new(vec2(rx, ry), if por { 0.1 } else { 0.2 }, -0.04, 0.0).toward(ptr, vec2(960.0, 540.0), 960.0, 0.06);
    let ry0 = ry;
    for (i, (label, value)) in rows.iter().enumerate() {
        let at = 0.35 + i as f32 * 0.16;
        let e = ease_out_expo((pt - at) / 0.3);
        if e <= 0.0 {
            ry += rh + 14.0;
            continue;
        }
        if stage <= i as u32 {
            STAGE.with(|s| s.set(i as u32 + 1));
            sfx("tick");
        }
        let row = Rect::new((1.0 - e) * -700.0 + i as f32 * 8.0, ry - ry0, rw, rh);
        let z = (1.0 - e) * -200.0;
        let q = rp.slab(v, row, 12.0, z);
        quad4(TOP, q, if i == 4 { RED } else { PAPER.alpha(0.08) });
        outline(TOP, &q, 1.5 * v.scale, PAPER.alpha(0.5));
        let cy = row.y + rh * 0.5;
        ptext(ctx, v, &rp, vec3(row.x + 30.0, cy, z), Txt::new(TOPTEXT, k.anton, if por { 38.0 } else { 32.0 }, PAPER).anchor(0.0, 0.5), label, Vec3::ZERO, 0, INK);
        ptext(ctx, v, &rp, vec3(row.x + rw - 30.0, cy, z), Txt::new(TOPTEXT, k.abril, if por { 52.0 } else { 46.0 }, if i == 4 { PAPER } else { GOLD }).anchor(1.0, 0.5), value, Vec3::ZERO, 0, INK);
        ry += rh + 14.0;
    }
    // The rank, stamped.
    let rank_at = if por { vec2(300.0, ry + 230.0) } else { vec2(1170.0, 540.0) };
    let rs = 1.6;
    if pt > rs {
        if stage < 10 {
            STAGE.with(|s| s.set(10));
            sfx(if l.rank >= 5 { "rankup" } else { "rank" });
            let mut s = ctx.world.res_mut::<Site>();
            s.shake = if l.rank >= 5 { 1.5 } else { 1.0 };
            s.flash = if l.rank >= 6 { 0.8 } else { 0.3 };
            s.aberration = 1.0;
            drop(s);
            if l.rank >= 4 {
                throw_sparks(ctx, rank_at, 10 * (l.rank as usize - 2), true);
                spray(rank_at, 12 * l.rank as usize, 1900.0, GOLD);
            }
        }
        let e = (pt - rs) / 0.25;
        let sc = 1.0 + (1.0 - ease_out_back(e)) * 2.0;
        let rr = if por { 180.0 } else { 200.0 };
        if l.rank >= 5 {
            // The high ranks get a second, gold crown of spikes turning the other way.
            let n = 10 + 4 * (l.rank as usize - 4);
            burst(TOP, v.p(rank_at), rr * 0.9 * sc * v.scale, rr * (1.45 + 0.08 * l.rank as f32) * sc * v.scale, n, 9.0, -pt * 0.35, GOLD);
        }
        burst(TOP, v.p(rank_at), rr * 0.75 * sc * v.scale, rr * 1.25 * sc * v.scale, 14, 5.0, pt * 0.2, RED);
        disc(TOP, v.p(rank_at), rr * 0.82 * sc * v.scale, INK, 40);
        ring(TOP, v.p(rank_at), rr * 0.74 * sc * v.scale, 6.0 * v.scale, PAPER, 40);
        // The letter is stamped down: it falls from edge-on and rocks as it lands.
        let fit = [1.0, 1.0, 1.0, 1.0, 1.0, 0.72, 0.72, 0.56][l.rank.min(7) as usize];
        let lt = Txt::new(TOPTEXT, k.abril, rr * 1.5 * fit, if l.rank >= 4 { GOLD } else { PAPER }).anchor(0.5, 0.5).scale(sc);
        let rock = (pt * 2.0).sin() * 0.12;
        let lp = Persp::new(rank_at + vec2(0.0, -8.0), rock - 0.2, (1.0 - ease_out_back(e.min(1.0))) * 1.3 + 0.1, -0.15);
        ptext(ctx, v, &lp, Vec3::ZERO, lt, rank_name(l.rank), vec3(2.0, 2.5, 9.0), 8, if l.rank >= 4 { RED } else { DEEP });
        text(ctx, v, rank_at + vec2(0.0, -rr * 1.15 * sc), Txt::new(TOPTEXT, k.anton, 40.0, PAPER).anchor(0.5, 0.5).rot(-0.05), "RANK");
    }
    // The ink, counted into the bank.
    let ink_at = if por { vec2(600.0, ry + 190.0) } else { vec2(1480.0, 400.0) };
    let ce = ease_out_cubic((pt - 1.9) / 0.8);
    if pt > 1.9 {
        if stage < 11 {
            STAGE.with(|s| s.set(11));
            sfx("buy");
        }
        let it = Txt::new(TOPTEXT, k.anton, 34.0, PAPER).anchor(0.0, 0.5);
        text(ctx, v, ink_at, it, "INK EARNED");
        let gs = if por { 86.0 } else { 96.0 };
        let gt = Txt::new(TOPTEXT, k.abril, gs, GOLD).anchor(0.0, 0.5);
        let gp = Persp::new(ink_at + vec2(0.0, 80.0), 0.35 + (1.0 - ce) * 0.8, -0.05, -0.05);
        ptext(ctx, v, &gp, Vec3::ZERO, gt, &format!("+{}", fmt((l.banked * ce) as f64)), vec3(1.2, 1.4, 5.0), 7, DEEP);
        let bt = Txt::new(TOPTEXT, k.monob, 22.0, CYAN).anchor(0.0, 0.5);
        text(ctx, v, ink_at + vec2(4.0, 160.0), bt, &format!("BANK  {}", fmt(sv.bank - l.banked as f64 * (1.0 - ce) as f64)));
    }
    // What next.
    if pt > 2.2 {
        let be = ease_out_back((pt - 2.2) / 0.35);
        let (b1, b2, b3) = if por {
            let y = vis.y + vis.h - 420.0;
            (Rect::new(60.0, y, 960.0, 110.0), Rect::new(60.0, y + 130.0, 960.0, 110.0), Rect::new(60.0, y + 260.0, 960.0, 90.0))
        } else {
            (Rect::new(860.0, 900.0, 400.0, 84.0), Rect::new(1280.0, 900.0, 370.0, 84.0), Rect::new(110.0, 930.0, 260.0, 64.0))
        };
        let off = (1.0 - be) * 400.0;
        let bs = if por { 44.0 } else { 34.0 };
        let new_skills = affordable();
        if button(ctx, f, Rect::new(b1.x + off, b1.y, b1.w, b1.h), "SKILL BOARD  [T]", bs, true, None, (TOP, TOPTEXT)) || ctx.input.pressed(Key::T) {
            ctx.world.res_mut::<Loop>().phase = IDLE;
            go(ctx, LOOP, f.pointer);
            return;
        }
        if new_skills {
            let tag = vec2(b1.x + off + b1.w * 0.5, b1.y - 18.0);
            let tt = Txt::new(TOPTEXT, k.anton, if por { 28.0 } else { 22.0 }, INK).anchor(0.5, 0.5).rot(-0.04);
            let bob = (f.t * 6.0).sin() * 3.0;
            let sz = text_size(ctx, v, &tt, "NEW SKILLS IN REACH");
            slab_turned(TOP, v.p(tag + vec2(0.0, bob)), (sz + vec2(24.0, 8.0)) * v.scale, 6.0 * v.scale, -0.04, GOLD);
            text(ctx, v, tag + vec2(0.0, bob), tt, "NEW SKILLS IN REACH");
        }
        if button(ctx, f, Rect::new(b2.x + off, b2.y, b2.w, b2.h), "NEXT DAY  [L]", bs, false, None, (TOP, TOPTEXT)) || ctx.input.pressed(Key::Enter) {
            begin(ctx);
            return;
        }
        if button(ctx, f, Rect::new(b3.x - off, b3.y, b3.w, b3.h), "CLOSE  [ESC]", bs * 0.75, false, None, (TOP, TOPTEXT)) || ctx.input.pressed(Key::Escape) {
            ctx.world.res_mut::<Loop>().phase = IDLE;
            sfx("select");
        }
    } else if f.pressed {
        ctx.world.res_mut::<Loop>().phase_t = 2.2;
        STAGE.with(|s| s.set(11));
    }
}

fn allout(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let pt = l.phase_t;
    let c = vis.center();
    // Wedges slam in from two corners and leave a band across the middle.
    let inn = ease_out_expo(pt / 0.22);
    let out = ease_in_out((pt - 2.4) / 0.45);
    let w = vis.w.max(vis.h) * 1.6;
    let dir = rotate(vec2(1.0, 0.0), -0.2);
    let nrm = vec2(-dir.y, dir.x);
    for s in [-1.0f32, 1.0] {
        let off = nrm * s * (vis.h * 0.2 + (1.0 - inn) * vis.h + out * vis.h);
        let base = c + off;
        let pts = [base - dir * w, base + dir * w, base + dir * w + nrm * s * w, base - dir * w + nrm * s * w];
        quad4(TOP, pts.map(|p| v.p(p)), INK);
        let edge = [base - dir * w, base + dir * w, base + dir * w + nrm * s * 18.0, base - dir * w + nrm * s * 18.0];
        quad4(TOP, edge.map(|p| v.p(p)), RED);
    }
    // The cut-in: the eyes, inked, sliding through the band.
    let cut_in = ease_out_expo((pt - 0.08) / 0.3);
    let cut_out = ease_in_out((pt - 1.05) / 0.25);
    if cut_in > 0.0 && cut_out < 1.0 {
        let drift = (1.0 - cut_in) * 2200.0 - (pt - 0.08) * 120.0 - cut_out * 2600.0;
        let sw = vis.w * 1.25;
        let sh = vis.h * 0.36;
        let sc = c + dir * drift;
        slab_turned(TOP, v.p(sc + vec2(14.0, 14.0)), vec2(sw, sh) * v.scale, 40.0 * v.scale, -0.2, RED);
        let mut m = Material::new(k.portrait);
        m.params[0] = [f.t, 1.0, if pt < 0.25 { 0.8 } else { 0.0 }, 0.0];
        m.params[1] = [0.5, 0.5, 4.2, 60.0];
        m.params[2] = [0.08, 0.03, 1.0, 1.15];
        m.params[3] = [0.5, 0.37, sw / sh, 0.0];
        ctx.draw.image(TOP, k.face, v.r(Rect::new(sc.x, sc.y, sw, sh))).anchor(0.5, 0.5).rot(-0.2).material(m).z(5.0);
    }
    if pt > 0.3 && pt < 1.3 {
        let s = 1.0 + (1.0 - ease_out_back((pt - 0.3) / 0.25)) * 2.0;
        let size = if v.portrait { 150.0 } else { 200.0 };
        let at = c + vec2(-size * 1.6, size * 0.95);
        let t = Txt::new(TOPTEXT, k.abril, size, PAPER).anchor(0.0, 0.5).shear(-0.2).scale(s);
        let mut p = Persp::new(at, -0.42 + (s - 1.0) * 0.5, 0.15, -0.2);
        p.focal = 1200.0;
        ptext(ctx, v, &p, Vec3::ZERO, t, "ALL-OUT", vec3(size * 0.012, size * 0.014, size * 0.06), 10, INK);
        if pt > 0.45 {
            ransom(ctx, v, at + vec2(size * 0.4, size * 0.75), "ATTACK!", size * 0.55, 11.0, (pt - 0.45) * 2.0, (TOP, TOPTEXT), false);
        }
    }
    if pt > 2.05 {
        let e = ease_out_back((pt - 2.05) / 0.3) * (1.0 - out);
        let p = Persp::new(c, 0.25 + (1.0 - e) * 1.2, -0.1, -0.08);
        quad4(TOP, p.slab(v, Rect::new(-550.0 * e + 14.0, -130.0 * e + 14.0, 1100.0 * e, 260.0 * e), 30.0 * e, 30.0), INK);
        quad4(TOP, p.slab(v, Rect::new(-550.0 * e, -130.0 * e, 1100.0 * e, 260.0 * e), 30.0 * e, 0.0), PAPER);
        let t = Txt::new(TOPTEXT, k.abril, 110.0, RED).anchor(0.5, 0.5).scale(e);
        ptext(ctx, v, &p, vec3(0.0, -30.0 * e, -10.0), t, "CURTAIN CALL", vec3(1.3, 1.5, 5.0), 6, DEEP);
        let gt = Txt::new(TOPTEXT, k.anton, 54.0, INK).anchor(0.5, 0.5).scale(e);
        ptext(ctx, v, &p, vec3(0.0, 70.0 * e, -10.0), gt, &format!("+{} INK", fmt(l.burst_ink as f64)), Vec3::ZERO, 0, INK);
    }
}

fn finale(ctx: &mut Ctx, f: &Frame, l: &Loop) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let pt = l.phase_t;
    let origin = FINALE_AT.with(|a| a.get());
    // Cracks race out from the core before everything breaks.
    if pt < 1.2 {
        let grow = ease_in_out(pt / 1.1);
        for i in 0..11 {
            let a = i as f32 / 11.0 * TAU + hash(i as f32) * 0.4;
            let mut p = origin;
            let len = vis.w.max(vis.h) * grow;
            let steps = 12;
            for j in 0..steps {
                let jit = (hash(i as f32 * 9.0 + j as f32) - 0.5) * 0.7;
                let d = vec2((a + jit).cos(), (a + jit).sin());
                let q = p + d * len / steps as f32;
                line(TOP, v.p(p), v.p(q), (10.0 - j as f32 * 0.6).max(2.0) * v.scale, INK);
                line(TOP, v.p(p), v.p(q), (4.0 - j as f32 * 0.25).max(1.0) * v.scale, GOLD);
                p = q;
            }
        }
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = s.shake.max(grow);
        s.aberration = s.aberration.max(grow);
        return;
    }
    let t = pt - 1.2;
    let fade = 1.0 - ease_in_out((pt - (FINALE_LEN - 1.4)) / 1.2);
    let r = v.visible;
    quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], INK.alpha(0.72 * fade));
    let c = vis.center();
    let size = if v.portrait { 150.0 } else { 190.0 };
    let e1 = ease_out_back(t / 0.4);
    let tt = Txt::new(TOPTEXT, k.abril, size, PAPER).anchor(0.5, 0.5).shear(-0.15).scale(e1).alpha(fade);
    let top = c + vec2(0.0, -size * 1.1);
    let p = Persp::new(top, (1.0 - e1) * 1.4 + (t * 0.8).sin() * 0.12, -0.1, -0.08);
    ptext(ctx, v, &p, Vec3::ZERO, tt, "THE LOOP", vec3(size * 0.012, size * 0.014, size * 0.05), 9, GOLD);
    if t > 0.5 {
        let w = size * 0.6 * 9.0;
        ransom(ctx, v, c + vec2(-w * 0.5, size * 0.05), "IS BROKEN", size * 0.8, 21.0, (t - 0.5) * 1.6, (TOP, TOPTEXT), false);
    }
    if t > 2.0 {
        let sv = save();
        let e = ease_out_expo((t - 2.0) / 0.5) * fade;
        let st = Txt::new(TOPTEXT, k.monob, if v.portrait { 26.0 } else { 24.0 }, CYAN).anchor(0.5, 0.5).alpha(e);
        text(ctx, v, c + vec2(0.0, size * 1.0), st, &format!("{} DAYS LIVED  //  {} INK SPILLED", sv.days, fmt(sv.spilled)));
    }
    if t > 3.0 {
        let e = ease_out_expo((t - 3.0) / 0.5) * fade;
        let st = Txt::new(TOPTEXT, k.dmi, if v.portrait { 60.0 } else { 64.0 }, PAPER).anchor(0.5, 0.5).alpha(e).rot(-0.04);
        text(ctx, v, c + vec2(0.0, size * 1.5), st, "Thank you for playing.");
    }
    if t > 4.2 {
        let e = ease_out_expo((t - 4.2) / 0.5) * fade;
        let st = Txt::new(TOPTEXT, k.anton, 40.0, GOLD).anchor(0.5, 0.5).alpha(e);
        text(ctx, v, c + vec2(0.0, size * 1.95), st, "NOW, ABOUT THAT SOMETHING UNREASONABLE");
    }
}

// ---------------------------------------------------------------- the skill board

/// Radii of the board's rings, core outward.
const RING: [f32; 6] = [0.0, 220.0, 390.0, 565.0, 740.0, 910.0];

/// Where a skill sits on the board, in board units about the core.
fn node_at(i: usize) -> Vec2 {
    let s = &SKILLS[i];
    if s.tier == 0 {
        return Vec2::ZERO;
    }
    let base = [0.0, PI, -FRAC_PI_2, 0.0, FRAC_PI_2][s.branch as usize];
    // The board is seen tilted, which squashes the sides: spread the side branches further.
    let side = if s.branch % 2 == 1 { 1.3 } else { 1.0 };
    let spread = [0.0, 0.0, 0.44, 0.27, 0.21, 0.0][s.tier as usize] * side;
    let a = base + s.slot * spread;
    vec2(a.cos(), a.sin()) * RING[s.tier as usize]
}

fn node_size(i: usize) -> f32 {
    match SKILLS[i].tier {
        0 => 74.0,
        5 => 50.0,
        4 => 38.0,
        _ => 34.0,
    }
}

/// The skill board: forty-eight skills on a clock-face disc seen at an angle, gems floating
/// over it. Drag turns and tilts it; the wheel zooms.
pub fn tree(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    header(ctx, f, "THE LOOP", "INK SPENT HERE OUTLIVES THE DAY");
    let sv = save();
    let mut ui = TREE.with(|t| t.borrow().clone());
    let por = v.portrait;
    let touch = web_touch();
    if ui.tilt == 0.0 {
        ui.tilt = if por { 0.86 } else { 0.92 };
    }
    let wheel = ctx.input.scroll;
    if wheel != 0.0 {
        ui.zoom = (ui.zoom * (1.0 + wheel.clamp(-3.0, 3.0) * 0.1)).clamp(0.6, 1.9);
    }
    let enter = ease_out_expo((e - 0.05) / 1.0);
    let zoom = if por { 0.92 } else { 0.7 } * ui.zoom * (0.55 + 0.45 * enter);
    let center = if por { vec2(540.0, vis.y + vis.h * 0.5) } else { vec2(940.0, 560.0) };
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    if let Some(aim) = ui.aim {
        ui.spin = approach(ui.spin, aim, 6.0, f.dt);
        if (ui.spin - aim).abs() < 0.002 {
            ui.aim = None;
        }
    }
    let spin = ui.spin + (1.0 - enter) * 2.6 + (f.t * 0.15).sin() * 0.03;
    let mut bp = Persp::new(center, -(ptr.x - 960.0) / 960.0 * 0.06, -(ui.tilt + (1.0 - enter) * 0.4) + (ptr.y - 540.0) / 540.0 * 0.04, 0.0);
    bp.focal = 2600.0;
    bp.spin = spin;
    let at3 = |q: Vec2, h: f32| vec3(q.x * zoom, q.y * zoom, -h * zoom);
    let proj = |q: Vec2, h: f32| bp.project3(at3(q, h));
    let scale_at = |q: Vec2, h: f32| bp.scale_at(at3(q, h)) * zoom;
    let gates_done = GATES.iter().all(|g| sv.levels[*g] > 0);

    // Where each gem floats this frame.
    let lift = |i: usize| if i == K_CORE { 120.0 } else { 70.0 + (f.t * 1.3 + i as f32).sin() * 6.0 };
    let gem: Vec<(Vec2, f32)> = (0..N).map(|i| (proj(node_at(i), lift(i)), node_size(i) * scale_at(node_at(i), lift(i)))).collect();

    // Hover, presses and drags.
    let mut hovered = -1;
    let mut best = f32::MAX;
    for (i, (p, r)) in gem.iter().enumerate() {
        let d = p.distance(f.pointer);
        if f.present && d < r * 1.25 && d < best {
            best = d;
            hovered = i as i32;
        }
    }
    let over_ui = tooltip_rect(v).contains(f.pointer) && ui.sel >= 0 && por;
    if f.pressed && !over_ui {
        ui.press = Some((f.pointer, hovered, ui.spin, ui.tilt));
        ui.dragged = false;
        ui.aim = None;
    }
    if f.down
        && let Some((p0, _, s0, t0)) = ui.press
    {
        let d = f.pointer - p0;
        if d.length() > 14.0 {
            ui.dragged = true;
        }
        if ui.dragged {
            ui.spin = s0 - d.x * 0.0042;
            ui.tilt = (t0 - d.y * 0.0018).clamp(0.4, 1.2);
        }
    }
    let mut sel = if touch { ui.sel } else { hovered };
    if f.released || (!f.down && ui.press.is_some()) {
        if let Some((_, node, _, _)) = ui.press
            && !ui.dragged
        {
            if node >= 0 && (touch || node == hovered) {
                let h = node as usize;
                if touch && ui.sel != node {
                    sel = node;
                    sfx("tick");
                    // Bring the chosen skill round to the front of the board.
                    let a = node_at(h).to_angle();
                    if h != K_CORE {
                        let mut aim = FRAC_PI_2 - a;
                        while aim - ui.spin > PI {
                            aim -= TAU;
                        }
                        while aim - ui.spin < -PI {
                            aim += TAU;
                        }
                        ui.aim = Some(aim);
                    }
                } else {
                    TREE.with(|t| *t.borrow_mut() = ui.clone());
                    buy(ctx, h, gem[h].0, f.t);
                    ui = TREE.with(|t| t.borrow().clone());
                }
            } else if node < 0 && touch {
                sel = -1;
            }
        }
        ui.press = None;
    }
    ui.sel = sel;
    if hovered >= 0 {
        clickable();
    }
    TREE.with(|t| *t.borrow_mut() = ui.clone());
    let sv = save();

    // The disc: faint branch wedges, rings with turning ticks, and the hours at the rim.
    for b in 1..=4u8 {
        let base = [0.0, PI, -FRAC_PI_2, 0.0, FRAC_PI_2][b as usize];
        let half = if b % 2 == 1 { 0.62 } else { 0.5 };
        let col = branch_color(b);
        let n = 14;
        for j in 0..n {
            let a0 = base - half + j as f32 / n as f32 * half * 2.0;
            let a1 = base - half + (j + 1) as f32 / n as f32 * half * 2.0;
            let q = [
                vec2(a0.cos(), a0.sin()) * 150.0,
                vec2(a0.cos(), a0.sin()) * 990.0,
                vec2(a1.cos(), a1.sin()) * 990.0,
                vec2(a1.cos(), a1.sin()) * 150.0,
            ];
            quad4(SHAPE, q.map(|p| v.p(proj(p, 0.0))), col.alpha(0.07 * enter));
        }
        // The branch's name, set along the rim.
        let name = branch_name(b);
        let fs = 66.0;
        let rr = 1040.0;
        let bt = Txt::new(TEXT, k.abril, fs, col.alpha(0.75 * enter)).scale(zoom);
        let widths: Vec<f32> = name.chars().map(|c| text_size(ctx, v, &bt, &c.to_string()).x + 6.0).collect();
        let total: f32 = widths.iter().sum();
        let screen_a = (base + spin).rem_euclid(TAU);
        let flip = screen_a > 0.05 && screen_a < PI - 0.05;
        let mut x = -total * 0.5;
        for (c, w) in name.chars().zip(widths) {
            let s = (x + w * 0.5) / rr * if flip { -1.0 } else { 1.0 };
            let a = base + s;
            let q = vec2(a.cos(), a.sin()) * rr;
            let turn = a + if flip { -FRAC_PI_2 } else { FRAC_PI_2 };
            pglyph_turned(ctx, v, &bp, at3(q, 0.0), &bt, &c.to_string(), turn);
            x += w;
        }
    }
    for (j, rr) in RING.iter().enumerate().skip(1).chain([(6, &990.0)]) {
        let n = 96;
        let alpha = if j == 6 { 0.35 } else { 0.13 };
        let pts: Vec<Vec2> = (0..=n).map(|i| {
            let a = i as f32 / n as f32 * TAU;
            v.p(proj(vec2(a.cos(), a.sin()) * *rr, 0.0))
        }).collect();
        for w in pts.windows(2) {
            line(SHAPE, w[0], w[1], if j == 6 { 4.0 } else { 2.0 } * v.scale * enter, PAPER.alpha(alpha));
        }
    }
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU - f.t * 0.02;
        let d = vec2(a.cos(), a.sin());
        let len = if i % 5 == 0 { 36.0 } else { 14.0 };
        line(SHAPE, v.p(proj(d * 990.0, 0.0)), v.p(proj(d * (990.0 - len), 0.0)), 2.0 * v.scale, PAPER.alpha(0.3 * enter));
    }
    let numerals = ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
    let nt = Txt::new(TEXT, k.dm, 30.0, PAPER.alpha(0.3 * enter)).anchor(0.5, 0.5).scale(zoom);
    for (i, n) in numerals.iter().enumerate() {
        let a = i as f32 / 12.0 * TAU - FRAC_PI_2;
        ptext(ctx, v, &Persp { spin: spin + a + FRAC_PI_2, ..bp }, at3(vec2(0.0, -935.0), 0.0), nt, n, Vec3::ZERO, 0, INK);
    }

    // Paths between skills, on the disc.
    for i in 1..N {
        let s = &SKILLS[i];
        let (a, b) = (node_at(s.parent), node_at(i));
        let en = ease_out_cubic((e - 0.2 - b.length() / 2400.0) / 0.5);
        if en <= 0.0 {
            continue;
        }
        let b = a.lerp(b, en);
        let col = branch_color(s.branch);
        let owned = sv.levels[i] > 0;
        let avail = sv.levels[s.parent] > 0;
        let w = scale_at(a, 0.0);
        if owned {
            let tb = ui.bought.iter().rev().find(|(n, _)| *n == i).map(|(_, t)| *t).unwrap_or(-10.0);
            let grow = ease_out_cubic((f.t - tb) / 0.35);
            let tip = a.lerp(b, grow);
            line(SHAPE, v.p(proj(a, 0.0)), v.p(proj(tip, 0.0)), 10.0 * w * v.scale, col);
            let len = a.distance(tip);
            let d = (b - a).normalize_or_zero();
            let mut s = (f.t * 160.0) % 50.0;
            while s < len {
                line(SHAPE, v.p(proj(a + d * s, 0.0)), v.p(proj(a + d * (s + 16.0).min(len), 0.0)), 4.0 * w * v.scale, PAPER.alpha(0.85));
                s += 50.0;
            }
        } else if avail {
            let len = a.distance(b);
            let d = (b - a).normalize_or_zero();
            let mut s = 0.0;
            while s < len {
                line(SHAPE, v.p(proj(a + d * s, 0.0)), v.p(proj(a + d * (s + 18.0).min(len), 0.0)), 4.0 * w * v.scale, PAPER.alpha(0.6));
                s += 32.0;
            }
        } else {
            line(SHAPE, v.p(proj(a, 0.0)), v.p(proj(b, 0.0)), 2.5 * w * v.scale, PAPER.alpha(0.16));
        }
    }
    // The four rim skills each hold a thread to the core, arcing high over the disc.
    for g in GATES {
        let a = node_at(g);
        let owned = sv.levels[g] > 0;
        let mut prev = proj(a, lift(g));
        for j in 1..=24 {
            let q = j as f32 / 24.0;
            let h = lift(g) + (q * PI).sin() * 420.0 + (lift(K_CORE) - lift(g)) * q;
            let p = proj(a.lerp(Vec2::ZERO, q), h);
            if j % 2 == 0 || owned {
                let pulse = if owned { 0.55 + 0.45 * ((f.t * 5.0 - j as f32 * 0.5).sin() * 0.5 + 0.5) } else { 0.2 };
                line(SHAPE, v.p(prev), v.p(p), if owned { 4.0 } else { 2.0 } * v.scale, GOLD.alpha(pulse * enter));
            }
            prev = p;
        }
    }

    // The core: the emblem, its name orbiting on the disc.
    {
        let cp = proj(Vec2::ZERO, lift(K_CORE));
        let mut ring_p = bp;
        ring_p.at = cp;
        ring_p.spin = -f.t * 0.5;
        let floor = gem[K_CORE].1;
        let label = if sv.broken { "BROKEN" } else if gates_done { "BREAK IT" } else { "" };
        let hot = if hovered == K_CORE as i32 { 1.0 } else { 0.0 };
        if gates_done && !sv.broken {
            burst(SHAPE, v.p(cp), floor * 1.2 * v.scale, floor * 2.0 * v.scale, 12, 4.0, f.t, GOLD.alpha(0.6));
        }
        // Its shadow on the disc.
        let sh: Vec<Vec2> = (0..20).map(|i| {
            let a = i as f32 / 20.0 * TAU;
            v.p(proj(vec2(a.cos(), a.sin()) * 80.0, 0.0))
        }).collect();
        poly(SHAPE, &sh, INK.alpha(0.5));
        let ring_scaled = Persp { at: cp, ..ring_p };
        emblem_board(ctx, v, &ring_scaled, floor, f.t, hot, zoom);
        if !label.is_empty() {
            let lt = Txt::new(TEXT, k.abril, 44.0 * zoom, if sv.broken { GOLD } else { PAPER }).anchor(0.5, 0.5).rot(-0.06);
            text(ctx, v, cp + vec2(0.0, floor * 1.9), lt, label);
        }
    }

    // The gems, far ones first.
    let mut order: Vec<usize> = (1..N).collect();
    order.sort_by(|a, b| bp.depth(at3(node_at(*b), 0.0)).total_cmp(&bp.depth(at3(node_at(*a), 0.0))));
    let core_screen = proj(Vec2::ZERO, 0.0);
    for i in order {
        let s = &SKILLS[i];
        let q = node_at(i);
        let en = ease_out_back((e - 0.25 - q.length() / 2400.0) / 0.4);
        if en <= 0.0 {
            continue;
        }
        let lv = sv.levels[i] as usize;
        let max = s.costs.len();
        let avail = sv.levels[s.parent] > 0;
        let cost = if lv < max { s.costs[lv] } else { 0.0 };
        let can = avail && lv < max && sv.bank >= cost;
        let hot = hovered == i as i32 || sel == i as i32;
        let tb = ui.bought.iter().rev().find(|(n, _)| *n == i).map(|(_, t)| *t).unwrap_or(-10.0);
        let bump = (1.0 - ((f.t - tb) / 0.5).clamp(0.0, 1.0)) * ((f.t - tb) * 30.0).sin().abs();
        let shake = if ui.denied.0 == i as i32 { ((f.t - ui.denied.1) * 60.0).sin() * 10.0 * (1.0 - (f.t - ui.denied.1) / 0.4).max(0.0) } else { 0.0 };
        let h = lift(i) + if hot { 30.0 } else { 0.0 } + bump * 40.0;
        let floor = proj(q, 0.0);
        let p = proj(q, h) + vec2(shake, 0.0);
        let sc = scale_at(q, h);
        let r = node_size(i) * sc * en * (1.0 + if hot { 0.12 } else { 0.0 } + bump * 0.2);
        let col = branch_color(s.branch);
        // Its shadow and stalk.
        let sh: Vec<Vec2> = (0..14).map(|j| {
            let a = j as f32 / 14.0 * TAU;
            v.p(proj(q + vec2(a.cos(), a.sin()) * node_size(i) * 0.9, 0.0))
        }).collect();
        poly(SHAPE, &sh, INK.alpha(0.45 * en));
        if can {
            let pr: Vec<Vec2> = (0..=24).map(|j| {
                let a = j as f32 / 24.0 * TAU + f.t;
                v.p(proj(q + vec2(a.cos(), a.sin()) * node_size(i) * (1.5 + 0.1 * (f.t * 5.0).sin()), 0.0))
            }).collect();
            for (j, w) in pr.windows(2).enumerate() {
                if j % 2 == 0 {
                    line(SHAPE, w[0], w[1], 5.0 * sc * v.scale, GOLD);
                }
            }
        }
        line(SHAPE, v.p(floor), v.p(p), 3.0 * sc * v.scale, col.alpha(if lv > 0 { 0.8 } else { 0.25 }));
        if hot {
            burst(SHAPE, v.p(p), r * 1.0 * v.scale, r * 1.6 * v.scale, 7, i as f32 + 3.0, -f.t * 1.2, col);
        }
        let (fill, fg) = if lv > 0 {
            (col, INK)
        } else if avail {
            (Color::hex(0x8d93a1), INK)
        } else {
            (Color::hex(0x2e323b), PAPER.alpha(0.45))
        };
        let shape = match s.tier {
            5 => SPIKY,
            4 => ICO,
            3 => CRYSTAL,
            _ => OCTA,
        };
        let spinr = f.t * if hot { 2.4 } else { 0.6 } + i as f32;
        let rot = Mat3::from_rotation_y(spinr) * Mat3::from_rotation_x(0.35);
        Solid::new(p, r, rot).draw(SHAPE, v, shape, fill, 1.0, 3.5 * sc.max(0.6), if bump > 0.5 { 1.0 } else { 0.0 });
        let ct = Txt::new(TEXT, k.abril, r * 0.75, fg).anchor(0.5, 0.5).rot(-0.08);
        if lv > 0 || avail {
            text(ctx, v, p + vec2(2.0, 3.0), ct.color(if lv > 0 { PAPER } else { INK }).alpha(0.5), s.code);
        }
        text(ctx, v, p, ct, s.code);
        // Levels as pips over the gem.
        for j in 0..max {
            let c = v.p(p + vec2((j as f32 - (max as f32 - 1.0) * 0.5) * 18.0 * sc, -r - 16.0 * sc));
            let z = 7.0 * sc * v.scale;
            quad4(SHAPE, [c + vec2(0.0, -z - 2.0), c + vec2(z + 2.0, 0.0), c + vec2(0.0, z + 2.0), c + vec2(-z - 2.0, 0.0)], INK);
            quad4(SHAPE, [c + vec2(0.0, -z), c + vec2(z, 0.0), c + vec2(0.0, z), c + vec2(-z, 0.0)], if j < lv { col } else { PAPER.alpha(0.25) });
        }
        // The name, set outward from the core so it never sits on a path.
        let out = (floor - core_screen).normalize_or_zero();
        let ls = (if por { 34.0 } else { 24.0 }) * sc / zoom * zoom.max(0.75);
        let lt = Txt::new(TEXT, k.anton, ls, if lv > 0 { PAPER } else if avail { PAPER.alpha(0.85) } else { PAPER.alpha(0.35) })
            .anchor(0.5 - 0.5 * out.x, 0.5 - 0.5 * out.y);
        let lp = p + out * (r + 14.0 * sc) + vec2(0.0, r * 0.35);
        text(ctx, v, lp + vec2(2.0, 2.0), lt.color(INK), s.name);
        text(ctx, v, lp, lt, s.name);
    }

    // The bank.
    let shown = approach(ui.shown as f32, sv.bank as f32, 8.0, f.dt) as f64;
    let shown = if (shown - sv.bank).abs() < 1.0 { sv.bank } else { shown };
    TREE.with(|t| t.borrow_mut().shown = shown);
    let be = ease_out_expo((e - 0.2) / 0.5);
    let br = if por { Rect::new(480.0 + (1.0 - be) * 600.0, vis.y + 400.0, 560.0, 110.0) } else { Rect::new(1330.0 + (1.0 - be) * 600.0, 110.0, 540.0, 100.0) };
    slab(SHAPE, v.r(Rect::new(br.x + 10.0, br.y + 9.0, br.w, br.h)), 16.0 * v.scale, GOLD);
    slab(SHAPE, v.r(br), 16.0 * v.scale, INK);
    text(ctx, v, vec2(br.x + 34.0, br.y + 30.0), Txt::new(TEXT, k.anton, 24.0, PAPER.alpha(0.7)).anchor(0.0, 0.5), "INK IN THE BANK");
    text(ctx, v, vec2(br.x + br.w - 30.0, br.y + br.h * 0.58), Txt::new(TEXT, k.abril, 66.0, GOLD).anchor(1.0, 0.5).rot(-0.03), &fmt(shown));
    let learned: u32 = sv.levels.iter().skip(1).map(|l| *l as u32).sum();
    let total: usize = SKILLS.iter().map(|s| s.costs.len()).sum();
    let meta = if sv.days == 0 {
        format!("NO DAYS LIVED YET  //  {learned} / {total} LEVELS")
    } else {
        format!("{} DAYS  //  BEST RANK {}  //  {learned} / {total} LEVELS", sv.days, rank_name(sv.best))
    };
    text(ctx, v, vec2(br.x + 30.0, br.y + br.h + 26.0), Txt::new(TEXT, k.monob, if por { 20.0 } else { 15.0 }, CYAN), &meta);
    let hint = if touch { "DRAG TO TURN  //  TAP A SKILL, THEN LEARN" } else { "DRAG TO TURN AND TILT  //  WHEEL TO ZOOM  //  CLICK TO LEARN" };
    text(ctx, v, vec2(if por { 60.0 } else { 64.0 }, if por { vis.y + 450.0 } else { 300.0 }), Txt::new(TEXT, k.monob, if por { 19.0 } else { 14.0 }, PAPER.alpha(0.45)), hint);

    // The next day.
    let nr = if por { Rect::new(60.0, vis.y + vis.h - 200.0, 960.0, 110.0) } else { Rect::new(1250.0, 968.0, 410.0, 84.0) };
    let label = format!("BEGIN DAY {}  [L]", sv.days + 1);
    if button(ctx, f, nr, &label, if por { 46.0 } else { 32.0 }, true, None, (SHAPE, TEXT)) {
        begin(ctx);
        go(ctx, MENU, f.pointer);
    }

    // Forgetting everything takes a long press.
    if sv.days > 0 || sv.levels.iter().skip(1).any(|l| *l > 0) {
        let rr = if por { Rect::new(60.0, vis.y + vis.h - 70.0, 700.0, 50.0) } else { Rect::new(64.0, 1018.0, 470.0, 40.0) };
        let hot = f.present && rr.contains(f.pointer);
        let mut hold = ui.hold;
        if hot && f.down {
            hold += f.dt;
            clickable();
        } else {
            hold = 0.0;
        }
        if hold >= 2.0 {
            SAVE.with(|s| *s.borrow_mut() = Save::default());
            RECS.with(|r| r.borrow_mut().clear());
            persist();
            hold = 0.0;
            sfx("reset");
            let mut s = ctx.world.res_mut::<Site>();
            s.flash = 0.8;
            s.shake = 1.0;
        }
        TREE.with(|t| t.borrow_mut().hold = hold);
        if hold > 0.0 {
            slab(SHAPE, v.r(Rect::new(rr.x, rr.y, rr.w * hold / 2.0, rr.h)), 8.0 * v.scale, RED);
        }
        let ft = Txt::new(TEXT, k.monob, if por { 20.0 } else { 14.0 }, if hot { PAPER } else { PAPER.alpha(0.4) }).anchor(0.0, 0.5);
        text(ctx, v, vec2(rr.x + 14.0, rr.y + rr.h * 0.5), ft, "HOLD TO FORGET EVERY DAY AND EVERY SKILL");
    }

    // What the chosen skill does.
    if sel >= 0 {
        tooltip(ctx, f, sel as usize, gem[sel as usize].0, gem[sel as usize].1, &sv);
    }
    let mut s = ctx.world.res_mut::<Site>();
    let cs = proj(Vec2::ZERO, lift(K_CORE));
    s.bloom_x = approach(s.bloom_x, cs.x, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, cs.y, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, if gates_done { 340.0 } else { 220.0 }, 4.0, f.dt);
}

/// The emblem as the board's core: its ring lies on the disc.
fn emblem_board(ctx: &mut Ctx, v: &View, plane: &Persp, size: f32, t: f32, hot: f32, zoom: f32) {
    let _ = zoom;
    emblem(ctx, v, plane, size, t, hot, [SHAPE, BG, SHAPE, TEXT], 1.0);
}

fn tooltip_rect(v: &View) -> Rect {
    let vis = v.vis();
    Rect::new(40.0, vis.y + vis.h - 640.0, 1000.0, 400.0)
}

fn tooltip(ctx: &mut Ctx, f: &Frame, i: usize, p: Vec2, r: f32, sv: &Save) {
    let v = &f.view;
    let k = kit();
    let s = &SKILLS[i];
    let por = v.portrait;
    let w = if por { 1000.0 } else { 480.0 };
    let pr = if por {
        tooltip_rect(v)
    } else {
        let x = if p.x > 1100.0 { p.x - r - 50.0 - w } else { p.x + r + 50.0 };
        Rect::new(x.clamp(40.0, 1880.0 - w), (p.y - 120.0).clamp(240.0, 700.0), w, 270.0)
    };
    let col = branch_color(s.branch);
    slab(OVER, v.r(Rect::new(pr.x + 12.0, pr.y + 12.0, pr.w, pr.h)), 18.0 * v.scale, col);
    slab(OVER, v.r(pr), 18.0 * v.scale, INK);
    outline(OVER, &slab_quad(v, pr, 18.0), 2.0 * v.scale, PAPER.alpha(0.8));
    let lv = sv.levels[i] as usize;
    let max = s.costs.len();
    let nt = Txt::new(OVERTEXT, k.anton, if por { 54.0 } else { 40.0 }, PAPER);
    text(ctx, v, vec2(pr.x + 34.0, pr.y + 18.0), nt, s.name);
    if i != K_CORE {
        let lt = Txt::new(OVERTEXT, k.monob, if por { 22.0 } else { 16.0 }, col).anchor(1.0, 0.0);
        text(ctx, v, vec2(pr.x + pr.w - 30.0, pr.y + 22.0), lt, branch_name(s.branch));
        text(ctx, v, vec2(pr.x + pr.w - 30.0, pr.y + if por { 52.0 } else { 44.0 }), lt.color(PAPER.alpha(0.7)), &format!("LV {lv} / {max}"));
    }
    let dt = Txt::new(OVERTEXT, k.body, if por { 32.0 } else { 22.0 }, PAPER.alpha(0.9));
    let dh = paragraph(ctx, v, vec2(pr.x + 34.0, pr.y + if por { 90.0 } else { 72.0 }), pr.w - 68.0, dt, s.desc, 1.25);
    let gates_done = GATES.iter().all(|g| sv.levels[*g] > 0);
    let (msg, ok) = if i == K_CORE {
        if sv.broken {
            ("BROKEN. THE DAYS GO ON FOR FUN.".to_string(), true)
        } else if !gates_done {
            ("LOCKED: LEARN THE FOUR SKILLS ON THE RIM".to_string(), false)
        } else {
            (format!("BREAK IT FOR {} INK", fmt(BREAK_COST)), sv.bank >= BREAK_COST)
        }
    } else if lv >= max {
        ("MASTERED".to_string(), true)
    } else if sv.levels[s.parent] == 0 {
        (format!("LOCKED: LEARN {} FIRST", SKILLS[s.parent].name), false)
    } else {
        (format!("LEARN FOR {} INK", fmt(s.costs[lv])), sv.bank >= s.costs[lv])
    };
    let my = pr.y + if por { 110.0 } else { 86.0 } + dh.y + 14.0;
    let mt = Txt::new(OVERTEXT, k.anton, if por { 34.0 } else { 26.0 }, if ok { GOLD } else { RED });
    text(ctx, v, vec2(pr.x + 34.0, my), mt, &msg);
    if por && i != K_CORE && lv < max || por && i == K_CORE && gates_done && !sv.broken {
        let bb = Rect::new(pr.x + pr.w - 300.0, pr.y + pr.h - 100.0, 260.0, 76.0);
        if button(ctx, f, bb, "LEARN", 40.0, ok, None, (OVER, OVERTEXT)) {
            buy(ctx, i, p, f.t);
        }
    }
}

fn buy(ctx: &mut Ctx, i: usize, at: Vec2, now: f32) {
    let sv = save();
    let deny = |msg: &str| {
        sfx("deny");
        TREE.with(|t| t.borrow_mut().denied = (i as i32, now));
        pop(msg, at + vec2(0.0, -110.0), 40.0, PAPER, Some(RED), -0.06, vec2(0.0, -80.0), 1.0, false);
    };
    if i == K_CORE {
        let gates_done = GATES.iter().all(|g| sv.levels[*g] > 0);
        if sv.broken {
            return;
        }
        if !gates_done {
            deny("LEARN THE FOUR ON THE RIM");
            return;
        }
        if sv.bank < BREAK_COST {
            deny("NOT ENOUGH INK");
            return;
        }
        SAVE.with(|s| {
            let mut s = s.borrow_mut();
            s.bank -= BREAK_COST;
            s.broken = true;
        });
        persist();
        FINALE_AT.with(|a| a.set(at));
        let mut l = ctx.world.res_mut::<Loop>();
        l.phase = FINALE;
        l.phase_t = 0.0;
        drop(l);
        sfx("finale");
        return;
    }
    let s = &SKILLS[i];
    let lv = sv.levels[i] as usize;
    if lv >= s.costs.len() {
        deny("MASTERED");
        return;
    }
    if sv.levels[s.parent] == 0 {
        deny("LOCKED");
        return;
    }
    let cost = s.costs[lv];
    if sv.bank < cost {
        deny("NOT ENOUGH INK");
        return;
    }
    SAVE.with(|x| {
        let mut x = x.borrow_mut();
        x.bank -= cost;
        x.levels[i] += 1;
    });
    persist();
    TREE.with(|t| t.borrow_mut().bought.push((i, now)));
    sfx("buy");
    throw_sparks(ctx, at, 28, true);
    shock(at, 260.0, 0.45, branch_color(s.branch), OVER);
    shock(at, 160.0, 0.3, PAPER, OVER);
    let label = if lv + 1 == s.costs.len() { "MASTERED!".to_string() } else { format!("LV {}!", lv + 1) };
    pop(&label, at + vec2(0.0, -100.0), 56.0, INK, Some(branch_color(s.branch)), -0.08, vec2(0.0, -110.0), 1.0, false);
    let mut site = ctx.world.res_mut::<Site>();
    site.shake = 0.7;
    site.flash = 0.22;
    site.aberration = 0.8;
}
