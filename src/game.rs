//! The loop: a time-loop game over the site, for visitors who start it. A day lasts under a
//! minute and replays exactly, so the same marks rise at the same moments every time. Shatter
//! them for ink and spend the ink on a skill tree that outlives the day. Past days come back
//! as ghosts that strike what you struck, and Fowlr birds hunt beside you.
//!
//! The day lives in the world (the `Loop` resource and the `Mark` and `Familiar` entities),
//! so the x-ray reads it and rewinding winds it back. What outlives the day, the bank and the
//! skills, lives outside the world and is saved in the browser.

use crate::gfx::*;
use crate::pages::{button, header, ransom, scroll_page};
use crate::*;
use std::cell::{Cell, RefCell};
use std::f32::consts::{PI, TAU};

pub const IDLE: u32 = 0;
pub const RUNNING: u32 = 1;
pub const TIMEUP: u32 = 2;
pub const RESULTS: u32 = 3;
pub const ALLOUT: u32 = 4;
pub const FINALE: u32 = 5;

const BLOT: u32 = 0;
const MASK: u32 = 1;
const CLOCK: u32 = 2;
const GILT: u32 = 3;

const SRC_PLAYER: u32 = 0;
const SRC_GHOST: u32 = 1;
const SRC_BIRD: u32 = 2;
const SRC_ARC: u32 = 3;
const SRC_ALLOUT: u32 = 4;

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
    pub meter: f32,
    pub hitstop: f32,
    pub burst_ink: f32,
    pub rank: u32,
    pub banked: f32,
    pub next_id: u32,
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
            meter: 0.0,
            hitstop: 0.0,
            burst_ink: 0.0,
            rank: 0,
            banked: 0.0,
            next_id: 1,
        }
    }
}

/// A mark: ink with eyes, risen to be shattered. It sits at `u, v` of the visible area and
/// drifts on a path fixed by its seed, so every day it moves the same way.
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
}

/// A Fowlr bird that hunts marks.
#[derive(Component, Default, Clone, Copy)]
#[fowlr(default)]
pub struct Familiar {
    pub index: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub rest: f32,
}

// ---------------------------------------------------------------- skills

pub const K_CORE: usize = 0;
const K_EDGE: usize = 1;
const K_SPLASH: usize = 2;
const K_CRIT: usize = 3;
const K_CHAIN: usize = 4;
const K_ALLOUT: usize = 5;
const K_LONGER: usize = 6;
const K_MOMENTUM: usize = 7;
const K_CLOCKWORK: usize = 8;
const K_ECHO: usize = 9;
const K_PARADOX: usize = 10;
const K_FAMILIAR: usize = 11;
const K_FLOCK: usize = 12;
const K_GREED: usize = 13;
const K_LURE: usize = 14;
const K_GOLD: usize = 15;
const N: usize = 16;
const GATES: [usize; 3] = [K_ALLOUT, K_PARADOX, K_GOLD];
const BREAK_COST: f64 = 10000.0;

pub struct Skill {
    pub name: &'static str,
    pub code: &'static str,
    /// 0 the core, 1 strike, 2 time, 3 fowl.
    pub branch: u8,
    pub costs: &'static [f64],
    pub parent: usize,
    /// Landscape position; portrait turns the tree on its side.
    pub at: (f32, f32),
    pub desc: &'static str,
}

pub const SKILLS: [Skill; N] = [
    Skill { name: "THE LOOP", code: "", branch: 0, costs: &[], parent: K_CORE, at: (960.0, 610.0), desc: "The day you keep living. Master the three paths that end in gold, then break it." },
    Skill { name: "EDGE", code: "Ed", branch: 1, costs: &[12.0, 50.0, 200.0], parent: K_CORE, at: (750.0, 610.0), desc: "Every strike deals 1 more damage." },
    Skill { name: "SPLASH", code: "Sp", branch: 1, costs: &[35.0, 160.0], parent: K_EDGE, at: (575.0, 465.0), desc: "Clicks burst wider and strike everything inside." },
    Skill { name: "ONE MORE", code: "1M", branch: 1, costs: &[45.0, 180.0, 700.0], parent: K_EDGE, at: (575.0, 765.0), desc: "12% chance per level to find a weak point: triple damage, double ink." },
    Skill { name: "CHAIN", code: "Ch", branch: 1, costs: &[250.0, 1000.0], parent: K_CRIT, at: (380.0, 860.0), desc: "A shattered mark arcs into the nearest one. One more arc per level." },
    Skill { name: "ALL-OUT", code: "AO", branch: 1, costs: &[900.0], parent: K_SPLASH, at: (360.0, 400.0), desc: "Hits fill a meter. Press Q or tap it to strike every mark at once, for double ink." },
    Skill { name: "LONGER DAY", code: "Ld", branch: 2, costs: &[20.0, 90.0, 360.0], parent: K_CORE, at: (1150.0, 470.0), desc: "The day lasts 15 seconds longer." },
    Skill { name: "MOMENTUM", code: "Mo", branch: 2, costs: &[80.0], parent: K_LONGER, at: (1000.0, 300.0), desc: "Combos last twice as long before they break." },
    Skill { name: "CLOCKWORK", code: "Cw", branch: 2, costs: &[140.0], parent: K_LONGER, at: (1400.0, 560.0), desc: "Clock marks rise. Each one shattered adds 3 seconds to the day." },
    Skill { name: "ECHO", code: "Ec", branch: 2, costs: &[70.0, 350.0, 1500.0], parent: K_LONGER, at: (1330.0, 320.0), desc: "Yesterday replays beside you: a ghost that strikes what you struck. One more day per level." },
    Skill { name: "PARADOX", code: "Px", branch: 2, costs: &[700.0], parent: K_ECHO, at: (1600.0, 380.0), desc: "Hold R to rewind. The marks come back; your ink stays. Three times a day." },
    Skill { name: "FAMILIAR", code: "Fm", branch: 3, costs: &[90.0], parent: K_CORE, at: (1150.0, 770.0), desc: "A Fowlr bird hunts marks beside you." },
    Skill { name: "FLOCK", code: "Fl", branch: 3, costs: &[400.0, 1800.0], parent: K_FAMILIAR, at: (1000.0, 930.0), desc: "One more bird." },
    Skill { name: "GREED", code: "Gr", branch: 3, costs: &[55.0, 260.0, 1200.0], parent: K_FAMILIAR, at: (1385.0, 800.0), desc: "Marks spill 50% more ink." },
    Skill { name: "LURE", code: "Lu", branch: 3, costs: &[110.0, 550.0], parent: K_GREED, at: (1290.0, 965.0), desc: "More marks rise every day." },
    Skill { name: "GOLD RUSH", code: "Au", branch: 3, costs: &[600.0], parent: K_GREED, at: (1620.0, 690.0), desc: "Gilded marks rise: fast, rare and worth twenty ink." },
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
        format!(
            "1;{};{};{};{};{};{}",
            self.bank.floor(),
            self.days,
            self.best,
            self.broken as u8,
            self.spilled.floor(),
            levels.join(",")
        )
    }

    fn decode(s: &str) -> Option<Save> {
        let p: Vec<&str> = s.split(';').collect();
        if p.len() != 7 || p[0] != "1" {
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
        for (i, l) in p[6].split(',').enumerate().take(N) {
            save.levels[i] = l.parse::<u8>().ok()?.min(SKILLS[i].costs.len() as u8);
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

struct Chain {
    target: Entity,
    due: f32,
    from: Vec2,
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

#[derive(Clone, Default)]
struct TreeUi {
    sel: i32,
    bought: Vec<(usize, f32)>,
    denied: (i32, f32),
    shown: f64,
    hold: f32,
}

thread_local! {
    static SAVE: RefCell<Save> = RefCell::new(Save::default());
    static FX: RefCell<Fx> = RefCell::new(Fx::default());
    static RECS: RefCell<Vec<Rec>> = const { RefCell::new(Vec::new()) };
    static CUR: RefCell<Rec> = RefCell::new(Rec::default());
    static GHOST_T: Cell<f32> = const { Cell::new(0.0) };
    static PARADOX_LEFT: Cell<u32> = const { Cell::new(0) };
    static PARADOX_ON: Cell<bool> = const { Cell::new(false) };
    static TREE: RefCell<TreeUi> = RefCell::new(TreeUi { sel: -1, denied: (-1, -10.0), ..Default::default() });
    static STAGE: Cell<u32> = const { Cell::new(0) };
    static BEAT: Cell<i32> = const { Cell::new(-1) };
    static REWIND_FX: Cell<f32> = const { Cell::new(0.0) };
    static FINALE_AT: Cell<Vec2> = const { Cell::new(Vec2::ZERO) };
    static SPARK_AT: Cell<f32> = const { Cell::new(0.0) };
    static BOT_AT: Cell<f32> = const { Cell::new(0.0) };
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

// ---------------------------------------------------------------- state

pub fn save() -> Save {
    SAVE.with(|s| s.borrow().clone())
}

fn lvl(i: usize) -> u32 {
    SAVE.with(|s| s.borrow().levels[i] as u32)
}

fn persist() {
    let s = SAVE.with(|s| s.borrow().encode());
    web_save(&s);
}

/// Reads the save the browser kept.
pub fn load() {
    if let Some(s) = Save::decode(&web_load()) {
        TREE.with(|t| t.borrow_mut().shown = s.bank);
        SAVE.with(|x| *x.borrow_mut() = s);
    }
}

fn lp(ctx: &Ctx) -> Loop {
    ctx.world.res::<Loop>().clone()
}

fn damage() -> f32 {
    1.0 + lvl(K_EDGE) as f32
}

fn reach() -> f32 {
    16.0 + 50.0 * lvl(K_SPLASH) as f32
}

fn crit_chance() -> f32 {
    0.12 * lvl(K_CRIT) as f32
}

fn window() -> f32 {
    if lvl(K_MOMENTUM) > 0 { 3.2 } else { 1.6 }
}

fn day_length() -> f32 {
    40.0 + 15.0 * lvl(K_LONGER) as f32
}

fn greed() -> f32 {
    1.0 + 0.5 * lvl(K_GREED) as f32
}

fn birds() -> u32 {
    if lvl(K_FAMILIAR) > 0 { 1 + lvl(K_FLOCK) } else { 0 }
}

fn combo_mult(c: u32) -> f32 {
    1.0 + 0.05 * c.min(40) as f32
}

fn mark_r(kind: u32) -> f32 {
    [64.0, 86.0, 56.0, 52.0][kind as usize]
}

fn kind_color(kind: u32) -> Color {
    [RED, RED, CYAN, GOLD][kind as usize]
}

fn branch_color(b: u8) -> Color {
    match b {
        1 => RED,
        2 => CYAN,
        3 => GOLD,
        _ => PAPER,
    }
}

fn mark_pos(m: &Mark, vis: Rect, t: f32) -> Vec2 {
    let age = t - m.born;
    let base = vec2(vis.x + m.u * vis.w, vis.y + m.v * vis.h);
    let s = m.seed * 20.0;
    if m.kind == GILT {
        base + vec2((age * 2.3 + s).sin() * 260.0, (age * 3.1 + s * 1.3).sin() * 140.0)
    } else {
        base + vec2((age * 0.8 + s).sin() * 44.0, (age * 0.6 + s * 0.7).cos() * 30.0)
    }
}

fn marks(ctx: &Ctx) -> Vec<(Entity, Mark)> {
    let mut all: Vec<(Entity, Mark)> = ctx.world.query::<&Mark>().iter().map(|(e, m)| (e, *m)).collect();
    all.sort_by_key(|(_, m)| m.id);
    all
}

/// True while the game owns the screen and the page should not answer the pointer.
pub fn modal(ctx: &Ctx) -> bool {
    matches!(ctx.world.res::<Loop>().phase, TIMEUP | RESULTS | ALLOUT | FINALE)
}

/// How much of the tape-rewind look the end of a day adds.
pub fn rewind_fx() -> f32 {
    REWIND_FX.with(|r| r.get())
}

/// Called after each rewound frame. With PARADOX the ink stays where it was.
pub fn on_rewind(ctx: &Ctx, ink_before: f32) {
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.drops.clear();
        fx.chains.clear();
        fx.inflight = 0.0;
    });
    let mut l = ctx.world.res_mut::<Loop>();
    if l.phase == RUNNING && lvl(K_PARADOX) > 0 {
        if !PARADOX_ON.with(|p| p.get()) && PARADOX_LEFT.with(|p| p.get()) > 0 {
            PARADOX_ON.with(|p| p.set(true));
            PARADOX_LEFT.with(|p| p.set(p.get() - 1));
            sfx("ready");
        }
        if PARADOX_ON.with(|p| p.get()) {
            l.ink = l.ink.max(ink_before);
        }
    }
    let t = l.t;
    GHOST_T.with(|g| g.set(t));
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        c.samples.retain(|s| s.0 <= t);
        c.clicks.retain(|s| s.0 <= t);
    });
}

pub fn rewind_released() {
    PARADOX_ON.with(|p| p.set(false));
}

pub fn ink_now(ctx: &Ctx) -> f32 {
    ctx.world.res::<Loop>().ink
}

fn clear<T: Component>(ctx: &Ctx) {
    let all: Vec<Entity> = ctx.world.query::<&T>().iter().map(|(e, _)| e).collect();
    for e in all {
        ctx.world.despawn(e);
    }
}

/// Starts a new day.
fn begin(ctx: &mut Ctx) {
    clear::<Mark>(ctx);
    clear::<Familiar>(ctx);
    let sv = save();
    let day = sv.days + 1;
    *ctx.world.res_mut::<Loop>() = Loop { phase: RUNNING, day, length: day_length(), ..Default::default() };
    let vis = View::of(ctx).vis();
    for i in 0..birds() {
        let a = i as f32 * 2.1;
        ctx.world.spawn((Familiar {
            index: i,
            pos: vis.center() + vec2(a.cos(), a.sin()) * 200.0,
            vel: Vec2::ZERO,
            rest: 0.6 + i as f32 * 0.3,
        },));
    }
    CUR.with(|c| *c.borrow_mut() = Rec { day, ..Default::default() });
    GHOST_T.with(|g| g.set(0.0));
    PARADOX_LEFT.with(|p| p.set(3));
    STAGE.with(|s| s.set(0));
    BEAT.with(|b| b.set(-1));
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        fx.splats.clear();
        fx.chains.clear();
    });
    clear_history();
    sfx("day");
    let mut s = ctx.world.res_mut::<Site>();
    s.flash = 0.35;
    s.shake = 0.7;
    s.aberration = 0.8;
}

fn new_mark(stream: u32, i: u32, born: f32, id: u32) -> Mark {
    let h = |k: f32| hash(i as f32 * 7.31 + k + stream as f32 * 101.7);
    let r = h(0.5);
    let kind = if lvl(K_GOLD) > 0 && r < 0.05 {
        GILT
    } else if lvl(K_CLOCKWORK) > 0 && r > 0.93 {
        CLOCK
    } else if r > 0.66 {
        MASK
    } else {
        BLOT
    };
    let hp = [1.0, 3.0, 1.0, 2.0][kind as usize];
    Mark {
        id,
        kind,
        hp,
        max_hp: hp,
        u: 0.1 + 0.8 * h(1.1),
        v: 0.24 + 0.64 * h(2.3),
        born,
        life: [7.0, 9.0, 5.5, 4.5][kind as usize],
        seed: h(3.9),
        flash: 0.0,
        struck: 0.0,
    }
}

fn spawn_due(ctx: &Ctx) {
    let cap = 9 + 3 * lvl(K_LURE) as usize;
    let mut alive = ctx.world.query::<&Mark>().iter().count();
    let mut l = ctx.world.res_mut::<Loop>();
    let mut fresh = Vec::new();
    while l.t >= l.base_at {
        if alive < cap {
            fresh.push(new_mark(0, l.base_i, l.base_at, l.next_id));
            l.next_id += 1;
            l.spawned += 1;
            alive += 1;
        }
        l.base_i += 1;
        l.base_at += 1.3 - 0.55 * (l.base_at / 70.0).min(1.0);
    }
    let lure = lvl(K_LURE);
    if lure > 0 {
        while l.t >= l.lure_at {
            if alive < cap {
                fresh.push(new_mark(1, l.lure_i, l.lure_at, l.next_id));
                l.next_id += 1;
                l.spawned += 1;
                alive += 1;
            }
            l.lure_i += 1;
            l.lure_at += 2.4 / lure as f32;
        }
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
    let clock = ctx.world.res::<Site>().clock;
    let pos = mark_pos(&m, vis, t);
    let r = mark_r(m.kind);
    let crit = matches!(src, SRC_PLAYER | SRC_GHOST) && hash(clock * 91.7 + m.id as f32 * 3.3) < crit_chance();
    let dmg = if crit { dmg * 3.0 } else { dmg };
    m.hp -= dmg;
    m.flash = 1.0;
    let (combo, ready_now) = {
        let mut l = ctx.world.res_mut::<Loop>();
        l.combo += 1;
        l.best_combo = l.best_combo.max(l.combo);
        l.combo_left = window();
        let was = l.meter >= 1.0;
        if lvl(K_ALLOUT) > 0 && l.phase == RUNNING {
            l.meter = (l.meter + 1.0 / 24.0).min(1.0);
        }
        if crit {
            l.crits += 1;
            l.hitstop = 0.1;
        } else if src == SRC_PLAYER {
            l.hitstop = l.hitstop.max(0.035);
        }
        (l.combo, !was && l.meter >= 1.0)
    };
    let shown = (dmg * 97.0 + hash(clock * 3.1 + m.id as f32) * 30.0) as u32;
    let side = rnd() - 0.5;
    pop(
        &shown.to_string(),
        pos + vec2(side * 40.0, -r * 0.5),
        if crit { 66.0 } else { 46.0 },
        if crit { GOLD } else { PAPER },
        None,
        side * 0.4,
        vec2(side * 320.0, -560.0),
        0.75,
        true,
    );
    if crit {
        pop("ONE MORE!", pos + vec2(0.0, -r - 70.0), 64.0, PAPER, Some(RED), -0.12, vec2(0.0, -70.0), 0.95, false);
        sfx("crit");
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = (s.shake + 0.45).min(1.4);
        s.aberration = s.aberration.max(0.6);
    } else {
        sfx("hit");
    }
    throw_sparks(ctx, pos, if crit { 12 } else { 5 }, src != SRC_GHOST);
    if [10, 25, 50, 100, 200, 500].contains(&combo) {
        pop(&format!("{combo} HITS!"), pos + vec2(0.0, -r - 140.0), 90.0, INK, Some(GOLD), -0.1, vec2(0.0, -90.0), 1.2, false);
        sfx("combo");
    }
    if ready_now {
        pop("ALL-OUT READY", pos + vec2(0.0, r + 80.0), 56.0, PAPER, Some(INK), 0.06, vec2(0.0, -40.0), 1.3, false);
        sfx("ready");
    }
    if m.hp <= 0.0 {
        kill(ctx, v, e, m, pos, crit, src);
    } else if let Some(mut mm) = ctx.world.get_mut::<Mark>(e) {
        mm.hp = m.hp;
        mm.flash = 1.0;
    }
}

fn kill(ctx: &mut Ctx, v: &View, e: Entity, m: Mark, pos: Vec2, crit: bool, src: u32) {
    let base = [1.0, 4.0, 1.0, 20.0][m.kind as usize];
    let gain = {
        let mut l = ctx.world.res_mut::<Loop>();
        let gain = base * greed() * combo_mult(l.combo) * if crit { 2.0 } else { 1.0 } * if src == SRC_ALLOUT { 2.0 } else { 1.0 };
        l.ink += gain;
        l.kills += 1;
        if matches!(src, SRC_GHOST | SRC_BIRD) {
            l.assists += 1;
        }
        if src == SRC_ALLOUT {
            l.burst_ink += gain;
        }
        if m.kind == CLOCK {
            l.length += 3.0;
        }
        gain
    };
    ctx.world.despawn(e);
    let r = mark_r(m.kind);
    let color = kind_color(m.kind);
    let anchor = ink_anchor(v);
    let rand: Vec<f32> = (0..80).map(|_| rnd()).collect();
    FX.with(|fx| {
        let mut fx = fx.borrow_mut();
        for i in 0..10 {
            let a = rand[i] * TAU;
            let s = 300.0 + 700.0 * rand[i + 10];
            fx.debris.push(Debris {
                pos,
                vel: vec2(a.cos(), a.sin()) * s - vec2(0.0, 300.0),
                rot: rand[i + 20] * TAU,
                spin: (rand[i + 30] - 0.5) * 20.0,
                age: 0.0,
                life: 0.6 + 0.4 * rand[i + 40],
                size: r * (0.25 + 0.35 * rand[i + 50]),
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
        let n = ((gain / 2.0).ceil() as usize).clamp(2, 14);
        for i in 0..n {
            let a = rand[(70 + i) % 80] * TAU;
            fx.drops.push(InkDrop {
                from: pos,
                bend: pos + vec2(a.cos(), a.sin()) * (120.0 + 160.0 * rand[(i * 7) % 80]) + (pos - anchor).normalize_or_zero() * 80.0,
                age: -(i as f32) * 0.025,
                life: 0.55 + 0.25 * rand[(i * 3 + 1) % 80],
                value: gain / n as f32,
                color: if m.kind == GILT { GOLD } else if i % 4 == 0 { PAPER } else { RED },
            });
        }
        fx.inflight += gain;
        fx.shocks.push(Shock { pos, r: r * 2.6, age: 0.0, life: 0.35, color: PAPER, layer: OVER });
    });
    if m.kind == CLOCK {
        pop("+3 SEC", pos + vec2(0.0, -r - 30.0), 60.0, INK, Some(CYAN), -0.08, vec2(0.0, -120.0), 1.1, false);
    }
    if m.kind == GILT {
        pop(&format!("+{}", fmt(gain as f64)), pos + vec2(0.0, -r - 30.0), 70.0, INK, Some(GOLD), -0.08, vec2(0.0, -120.0), 1.1, false);
        sfx("gold");
    }
    sfx("kill");
    {
        let mut s = ctx.world.res_mut::<Site>();
        s.shake = (s.shake + 0.16).min(1.2);
    }
    let arcs = lvl(K_CHAIN);
    if arcs > 0 && src != SRC_ARC && src != SRC_ALLOUT {
        let vis = v.vis();
        let t = ctx.world.res::<Loop>().t;
        let clock = ctx.world.res::<Site>().clock;
        let mut others: Vec<(Entity, f32)> = marks(ctx)
            .iter()
            .map(|(oe, om)| (*oe, mark_pos(om, vis, t).distance(pos)))
            .filter(|(_, d)| *d < 700.0)
            .collect();
        others.sort_by(|a, b| a.1.total_cmp(&b.1));
        FX.with(|fx| {
            let mut fx = fx.borrow_mut();
            for (i, (oe, _)) in others.iter().take(arcs as usize).enumerate() {
                fx.chains.push(Chain { target: *oe, due: clock + 0.09 + i as f32 * 0.07, from: pos });
            }
        });
    }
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
    if v.portrait { Rect::new(250.0, vis.y + 24.0, 400.0, 84.0) } else { Rect::new(760.0, 24.0, 330.0, 76.0) }
}

/// The game's per-frame step, before the page draws: time, spawns, input, ghosts, birds,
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
            {
                let mut lm = ctx.world.res_mut::<Loop>();
                if lm.hitstop > 0.0 {
                    lm.hitstop -= real;
                    dt *= 0.08;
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
            spawn_due(ctx);
            let t = ctx.world.res::<Loop>().t;
            // Marks that outstay their life slip away.
            for (e, m) in marks(ctx) {
                if t - m.born > m.life {
                    let p = mark_pos(&m, vis, t);
                    ctx.world.despawn(e);
                    shock(p, mark_r(m.kind) * 1.4, 0.3, INK, OVER);
                    pop("ESCAPED", p, 30.0, PAPER.alpha(0.7), None, 0.0, vec2(0.0, -80.0), 0.6, false);
                } else if m.flash > 0.0
                    && let Some(mut mm) = ctx.world.get_mut::<Mark>(e)
                {
                    mm.flash = (mm.flash - real * 6.0).max(0.0);
                }
            }
            player_input(ctx, &f, t);
            ghosts(ctx, &v, t);
            familiars(ctx, &f, t, dt);
            chains(ctx, &v, clock);
            // The countdown's last ten seconds beat like a heart.
            let left = ctx.world.res::<Loop>().length - t;
            let beat = left.ceil() as i32;
            if left < 10.0 && beat != BEAT.with(|b| b.get()) {
                BEAT.with(|b| b.set(beat));
                sfx("beat");
                ctx.world.res_mut::<Site>().aberration += 0.25;
            }
            if left <= 0.0 {
                let mut lm = ctx.world.res_mut::<Loop>();
                lm.phase = TIMEUP;
                lm.phase_t = 0.0;
                lm.combo = 0;
                drop(lm);
                clear_history();
                sfx("reset");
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
                    strike(ctx, &v, e, 999.0, SRC_ALLOUT);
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
    let shrink = if l.phase == TIMEUP { 1.0 - ease_in_out(l.phase_t / 0.9) } else { 1.0 };
    let pointer = f.pointer;
    let mut nearest: Option<(Vec2, f32, f32)> = None;
    for (_, m) in marks(ctx) {
        let p = mark_pos(&m, vis, l.t);
        draw_mark(&v, &m, p, l.t, shrink, pointer, clock);
        let d = p.distance(pointer);
        let r = mark_r(m.kind);
        if l.phase == RUNNING && f.present && d < r + reach() && nearest.is_none_or(|(_, nd, _)| d < nd) {
            nearest = Some((p, d, r));
        }
    }
    if let Some((p, _, r)) = nearest
        && !web_touch()
    {
        lock_on(&v, p, r, clock);
    }
    draw_birds(ctx, &v, clock);
    draw_fx_over(&v);
    if l.phase == RUNNING && lvl(K_SPLASH) > 0 && f.present && !web_touch() {
        ring(OVER, v.p(pointer), reach() * v.scale, 2.0 * v.scale, PAPER.alpha(0.3), 40);
    }
}

fn player_input(ctx: &mut Ctx, f: &Frame, t: f32) {
    let v = f.view;
    let vis = v.vis();
    // `?bot` plays by itself, for testing: it strikes the oldest mark ten times a second, and
    // with the all-out meter full it fires it at the next mark.
    let mut f = Frame { ..*f };
    if web_flag("bot") {
        let clock = ctx.world.res::<Site>().clock;
        let full = ctx.world.res::<Loop>().meter >= 1.0;
        if full && !marks(ctx).is_empty() && ctx.world.res::<Loop>().phase == RUNNING {
            start_allout(ctx);
            return;
        }
        if let Some((_, m)) = marks(ctx).first().filter(|_| !full) {
            f.pointer = mark_pos(m, vis, t);
            f.present = true;
            f.pressed = clock - BOT_AT.with(|b| b.get()) > 0.1;
            if f.pressed {
                BOT_AT.with(|b| b.set(clock));
            }
        }
    }
    let f = &f;
    let reach = reach();
    let hits: Vec<Entity> = marks(ctx)
        .iter()
        .filter(|(_, m)| mark_pos(m, vis, t).distance(f.pointer) < mark_r(m.kind) + reach)
        .map(|(e, _)| *e)
        .collect();
    let over = marks(ctx).iter().any(|(_, m)| mark_pos(m, vis, t).distance(f.pointer) < mark_r(m.kind) + 10.0);
    if f.present && over {
        set_blocked(true);
        clickable();
    }
    let uv = (f.pointer - vis.pos()) / vis.size();
    CUR.with(|c| {
        let mut c = c.borrow_mut();
        if c.samples.last().is_none_or(|s| t - s.0 >= 1.0 / 30.0) {
            c.samples.push((t, uv));
        }
        if f.pressed {
            c.clicks.push((t, uv));
        }
    });
    if f.pressed && !hits.is_empty() {
        set_blocked(true);
        shock(f.pointer, reach + 40.0, 0.25, RED, OVER);
        for e in hits {
            strike(ctx, &v, e, damage(), SRC_PLAYER);
        }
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
    for p in strikes {
        shock(p, 70.0, 0.3, CYAN, OVER);
        sfx("ghost");
        let reach = reach();
        let hits: Vec<Entity> = marks(ctx)
            .iter()
            .filter(|(_, m)| mark_pos(m, vis, t).distance(p) < mark_r(m.kind) + reach)
            .map(|(e, _)| *e)
            .collect();
        for e in hits {
            strike(ctx, v, e, damage(), SRC_GHOST);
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
    let ms = marks(ctx);
    for (e, mut b) in all {
        let home = f.pointer + rotate(vec2(150.0, 0.0), t * 2.0 + b.index as f32 * 2.1);
        let mut accel = (home - b.pos) * 14.0 - b.vel * 4.0;
        let mut hit = None;
        if b.rest > 0.0 {
            b.rest -= dt;
        } else if let Some((me, mm)) = ms.iter().min_by(|a, c| {
            mark_pos(&a.1, vis, t).distance(b.pos).total_cmp(&mark_pos(&c.1, vis, t).distance(b.pos))
        }) {
            let mp = mark_pos(mm, vis, t);
            let to = mp - b.pos;
            let d = to.length();
            accel = to / d.max(1.0) * 6500.0 - b.vel * 1.5;
            if d < mark_r(mm.kind) + 20.0 {
                hit = Some(*me);
                b.rest = 0.8;
                let dir = to / d.max(1.0);
                b.vel = -dir * 700.0 + vec2(-dir.y, dir.x) * 500.0;
            }
        }
        b.vel += accel * dt;
        let sp = b.vel.length();
        if sp > 1800.0 {
            b.vel *= 1800.0 / sp;
        }
        b.pos += b.vel * dt;
        if let Some(mut bm) = ctx.world.get_mut::<Familiar>(e) {
            *bm = b;
        }
        if let Some(me) = hit {
            shock(b.pos, 60.0, 0.25, GOLD, OVER);
            strike(ctx, &v, me, damage(), SRC_BIRD);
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
        slash(c.from, p, 10.0, 0.3, CYAN, true);
        slash(c.from, p, 4.0, 0.3, PAPER, true);
        sfx("slash");
        strike(ctx, v, c.target, damage(), SRC_ARC);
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

fn end_day(ctx: &mut Ctx) {
    let mut l = lp(ctx);
    let ratio = l.kills as f32 / l.spawned.max(1) as f32;
    l.rank = if ratio >= 0.85 {
        4
    } else if ratio >= 0.65 {
        3
    } else if ratio >= 0.4 {
        2
    } else {
        1
    };
    let bonus = [1.0, 1.0, 1.1, 1.25, 1.5][l.rank as usize];
    l.banked = l.ink * bonus;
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
    FX.with(|fx| fx.borrow_mut().splats.clear());
    STAGE.with(|s| s.set(0));
    *ctx.world.res_mut::<Loop>() = l;
}

// ---------------------------------------------------------------- drawing: world

fn tick_fx(ctx: &mut Ctx, v: &View, dt: f32) {
    let anchor = ink_anchor(v);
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
        fx.bump = approach(fx.bump, 0.0, 9.0, dt);
    });
    let _ = anchor;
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

fn draw_fx_over(v: &View) {
    FX.with(|fx| {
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
    });
}

fn almond(c: Vec2, w: f32, h: f32, rot: f32) -> Vec<Vec2> {
    [(-1.0, 0.0), (-0.5, -0.8), (0.4, -1.0), (1.0, -0.2), (0.6, 0.6), (-0.3, 0.7)]
        .iter()
        .map(|(x, y)| c + rotate(vec2(x * w, y * h), rot))
        .collect()
}

fn draw_mark(v: &View, m: &Mark, pos: Vec2, t: f32, shrink: f32, pointer: Vec2, clock: f32) {
    let age = t - m.born;
    let grow = ease_out_back(age / 0.35) * shrink;
    if grow <= 0.01 {
        return;
    }
    let left = m.life - age;
    let blink = if left < 1.5 { 0.45 + 0.55 * ((clock * 26.0).sin() * 0.5 + 0.5) } else { 1.0 };
    let squash = vec2(1.0 + m.flash * 0.3, 1.0 - m.flash * 0.22);
    let r = mark_r(m.kind) * grow * v.scale;
    let p = v.p(pos);
    let boil = (clock * 9.0).floor();
    let white = m.flash > 0.45;
    let body = if white { PAPER } else { INK };
    let look = (pointer - pos).normalize_or_zero() * r * 0.05;
    let sq = |q: Vec2| p + (q - p) * squash;
    match m.kind {
        BLOT | MASK => {
            let big = m.kind == MASK;
            burst(OVER, p + vec2(9.0, 11.0) * v.scale, r * 0.7, r * 1.08, 11, m.seed + boil, clock * 0.3, INK.alpha(0.35 * blink));
            let outer: Vec<Vec2> = {
                let n = if big { 26 } else { 22 };
                (0..n)
                    .map(|i| {
                        let a = i as f32 / n as f32 * TAU + clock * 0.3;
                        let j = 0.75 + 0.5 * hash(m.seed * 31.0 + i as f32 * 1.37 + boil);
                        let rr = if i % 2 == 0 { r * 1.08 * j } else { r * 0.74 };
                        sq(p + vec2(a.cos(), a.sin()) * rr)
                    })
                    .collect()
            };
            poly(OVER, &outer, body.alpha(blink));
            if !white {
                burst(OVER, p, r * 0.42, r * 0.68, 7, m.seed * 7.0 + boil, -clock * 0.5, kind_color(m.kind).alpha(blink));
            }
            if big {
                let shape = [
                    (-1.0, -0.2), (-0.6, -0.62), (-0.2, -0.42), (0.0, -0.55), (0.2, -0.42), (0.6, -0.62),
                    (1.0, -0.2), (0.78, 0.25), (0.3, 0.42), (0.0, 0.3), (-0.3, 0.42), (-0.78, 0.25),
                ];
                let pts: Vec<Vec2> = shape.iter().map(|(x, y)| sq(p + vec2(x * r * 0.86, y * r * 0.8 - r * 0.05))).collect();
                poly(OVER, &pts, if white { RED } else { PAPER }.alpha(blink));
                for s in [-1.0f32, 1.0] {
                    let c = p + vec2(s * r * 0.4, -r * 0.08);
                    poly(OVER, &almond(c, r * 0.2, r * 0.13, s * 0.35), INK.alpha(blink));
                    disc(OVER, c + look, r * 0.075, RED.alpha(blink), 10);
                }
                // Cracks for the damage it has taken.
                let cracks = ((m.max_hp - m.hp).max(0.0) * 2.0) as usize;
                for c in 0..cracks.min(6) {
                    let a = hash(m.seed + c as f32 * 5.1) * TAU;
                    let a0 = p + vec2(a.cos(), a.sin()) * r * 0.15;
                    let a1 = p + vec2((a + 0.3).cos(), (a + 0.3).sin()) * r * 0.55;
                    let a2 = p + vec2((a - 0.1).cos(), (a - 0.1).sin()) * r * 0.85;
                    line(OVER, a0, a1, 3.0 * v.scale, INK);
                    line(OVER, a1, a2, 2.5 * v.scale, INK);
                }
            } else {
                for s in [-1.0f32, 1.0] {
                    let c = p + vec2(s * r * 0.3, -r * 0.06);
                    poly(OVER, &almond(c, r * 0.2, r * 0.12, s * 0.4), PAPER.alpha(blink));
                    disc(OVER, c + look, r * 0.06, INK.alpha(blink), 8);
                }
            }
            if m.max_hp > 1.0 {
                for i in 0..m.max_hp as usize {
                    let q = p + vec2((i as f32 - (m.max_hp - 1.0) * 0.5) * 18.0 * v.scale, -r * 1.25);
                    let col = if (i as f32) < m.hp { RED } else { INK.alpha(0.5) };
                    quad4(OVER, [q + vec2(0.0, -7.0) * v.scale, q + vec2(7.0, 0.0) * v.scale, q + vec2(0.0, 7.0) * v.scale, q + vec2(-7.0, 0.0) * v.scale], col);
                }
            }
        }
        CLOCK => {
            disc(OVER, p + vec2(8.0, 10.0) * v.scale, r, INK.alpha(0.35), 24);
            disc(OVER, p, r, if white { PAPER } else { INK }, 24);
            ring(OVER, p, r * 0.9, r * 0.16, CYAN.alpha(blink), 28);
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU;
                let d = vec2(a.cos(), a.sin());
                line(OVER, p + d * r * 0.58, p + d * r * 0.72, 3.0 * v.scale, PAPER);
            }
            let h1 = clock * 6.0 + m.seed * 9.0;
            let h2 = clock * 0.5;
            line(OVER, p, p + vec2(h1.cos(), h1.sin()) * r * 0.6, 4.0 * v.scale, PAPER);
            line(OVER, p, p + vec2(h2.cos(), h2.sin()) * r * 0.4, 6.0 * v.scale, RED);
            disc(OVER, p, r * 0.1, RED, 10);
        }
        _ => {
            for i in 1..5 {
                let back = v.p(mark_pos(m, Rect::new(0.0, 0.0, 0.0, 0.0), t - i as f32 * 0.03) - mark_pos(m, Rect::new(0.0, 0.0, 0.0, 0.0), t) + pos);
                disc(OVER, back, r * 0.5 * (1.0 - i as f32 * 0.2), GOLD.alpha(0.35), 10);
            }
            burst(OVER, p, r * 0.5, r * 1.25, 4, 2.0, clock * 3.0, if white { PAPER } else { GOLD });
            burst(OVER, p, r * 0.3, r * 0.75, 4, 3.0, -clock * 2.0 + 0.4, PAPER);
            for s in [-1.0f32, 1.0] {
                let c = p + vec2(s * r * 0.2, -r * 0.02);
                poly(OVER, &almond(c, r * 0.14, r * 0.09, s * 0.4), INK);
            }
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
        let flap = 1.0 + (clock * 18.0 + b.index as f32).sin() * 0.12;
        for i in (0..4).rev() {
            let p = b.pos - b.vel * 0.025 * i as f32;
            let size = 76.0 * (1.0 - i as f32 * 0.15);
            let col = if i == 0 { GOLD } else { GOLD.alpha(0.25) };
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
                idle_panel(ctx, &f);
            }
        }
        RUNNING | ALLOUT => {
            if l.phase == ALLOUT {
                allout(ctx, &f, &l);
            }
            day_panel(ctx, &f, &l);
            combo_panel(ctx, &f, &l);
            if l.phase == RUNNING && l.t < 1.9 {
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
        } else {
            text(ctx, v, at + vec2(4.0, 5.0), t.color(INK), &s);
        }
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

fn idle_panel(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let r = idle_rect(v);
    let sv = save();
    let hot = f.present && r.contains(f.pointer);
    let pulse = 1.0 + (f.t * 4.0).sin() * 0.03;
    let lean = 14.0 * v.scale;
    slab(TOP, v.r(Rect::new(r.x + 8.0, r.y + 7.0, r.w, r.h)), lean, if hot { INK } else { RED });
    slab(TOP, v.r(r), lean, if hot { RED } else { INK });
    outline(TOP, &slab_quad(v, r, 14.0), 2.0 * v.scale, PAPER.alpha(0.85));
    let c = vec2(r.x + 42.0, r.y + r.h * 0.5);
    ring(TOP, v.p(c), 22.0 * v.scale * pulse, 4.0 * v.scale, PAPER, 28);
    let a1 = -f.t * 3.0;
    let a2 = -f.t * 0.4;
    line(TOP, v.p(c), v.p(c + vec2(a1.cos(), a1.sin()) * 16.0), 3.0 * v.scale, RED);
    line(TOP, v.p(c), v.p(c + vec2(a2.cos(), a2.sin()) * 11.0), 4.0 * v.scale, PAPER);
    let ts = if v.portrait { 44.0 } else { 36.0 };
    text(ctx, v, vec2(r.x + 78.0, r.y + r.h * 0.4), Txt::new(TOPTEXT, k.abril, ts, PAPER).anchor(0.0, 0.5).rot(-0.03), "THE LOOP");
    let sub = if sv.days == 0 { "PLAY  [L]".to_string() } else { format!("DAY {}  [L]", sv.days + 1) };
    let ss = if v.portrait { 20.0 } else { 14.0 };
    text(ctx, v, vec2(r.x + 80.0, r.y + r.h * 0.78), Txt::new(TOPTEXT, k.monob, ss, if hot { PAPER } else { GOLD }).anchor(0.0, 0.5), &sub);
    if hot {
        clickable();
        if f.pressed {
            sfx("select");
            begin(ctx);
        }
    }
    if sv.days == 0 {
        let tag = vec2(r.x + r.w - 20.0, r.y + r.h + 6.0);
        let bob = (f.t * 5.0).sin() * 4.0;
        let tt = Txt::new(TOPTEXT, k.anton, if v.portrait { 24.0 } else { 18.0 }, INK).anchor(0.5, 0.5).rot(0.08);
        let sz = text_size(ctx, v, &tt, "A GAME, IF YOU WANT ONE");
        slab_turned(TOP, v.p(tag + vec2(-sz.x * 0.5, bob)), (sz + vec2(22.0, 8.0)) * v.scale, 6.0 * v.scale, 0.08, GOLD);
        text(ctx, v, tag + vec2(-sz.x * 0.5, bob), tt, "A GAME, IF YOU WANT ONE");
    } else {
        let br = Rect::new(r.x + r.w + 14.0, r.y + 12.0, if v.portrait { 140.0 } else { 118.0 }, r.h - 24.0);
        if button(ctx, f, br, "SKILLS", if v.portrait { 28.0 } else { 22.0 }, false, None, (TOP, TOPTEXT)) {
            go(ctx, LOOP, f.pointer);
        }
        if affordable() {
            let d = vec2(br.x + br.w - 4.0, br.y + 2.0);
            disc(TOP, v.p(d), (9.0 + (f.t * 8.0).sin() * 2.0) * v.scale, GOLD, 14);
        }
    }
}

fn slab_quad(v: &View, r: Rect, lean: f32) -> [Vec2; 4] {
    let r = v.r(r);
    let lean = lean * v.scale;
    [
        vec2(r.x + lean, r.y),
        vec2(r.x + r.w + lean, r.y),
        vec2(r.x + r.w - lean, r.y + r.h),
        vec2(r.x - lean, r.y + r.h),
    ]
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
    let clock = if secs >= 60 { format!("{}:{:02}", secs / 60, secs % 60) } else { format!("{secs}") };
    let beat = if urgent { 1.0 + (1.0 - left.fract()).powi(3) * 0.25 } else { 1.0 };
    text(ctx, v, vec2(r.x + 230.0, r.y + 54.0), Txt::new(TOPTEXT, k.abril, 62.0, if urgent { RED } else { PAPER }).anchor(0.5, 0.5).scale(beat), &clock);
    text(ctx, v, vec2(r.x + 230.0, r.y + 92.0), Txt::new(TOPTEXT, k.monob, 12.0, PAPER.alpha(0.6)).anchor(0.5, 0.5), "SECONDS LEFT");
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
    text(
        ctx,
        v,
        vec2(r.x + r.w - 28.0, r.y + 62.0),
        Txt::new(TOPTEXT, k.anton, 50.0, GOLD).anchor(1.0, 0.5).scale(1.0 + bump * 0.25),
        &fmt(shown as f64),
    );
    // Under the panel: the all-out meter, then what is helping.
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
    let mut bits = Vec::new();
    let echoes = lvl(K_ECHO).min(RECS.with(|r| r.borrow().len() as u32));
    if echoes > 0 {
        bits.push(format!("{echoes} GHOST{}", if echoes > 1 { "S" } else { "" }));
    }
    if birds() > 0 {
        bits.push(format!("{} BIRD{}", birds(), if birds() > 1 { "S" } else { "" }));
    }
    if lvl(K_PARADOX) > 0 {
        bits.push(format!("PARADOX x{}  [R]", PARADOX_LEFT.with(|p| p.get())));
    }
    if !bits.is_empty() {
        let bt = Txt::new(TOPTEXT, k.monob, if v.portrait { 18.0 } else { 14.0 }, CYAN).anchor(0.5, 0.5);
        let line = bits.join("   //   ");
        let sz = text_size(ctx, v, &bt, &line);
        slab(TOP, v.r(Rect::new(r.x + r.w * 0.5 - sz.x * 0.5 - 16.0, y - 10.0, sz.x + 32.0, 28.0)), 6.0 * v.scale, INK.alpha(0.85));
        text(ctx, v, vec2(r.x + r.w * 0.5, y + 4.0), bt, &line);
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
    let out = ease_in_out((t - 1.4) / 0.5);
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
    let sub = if l.day == 1 { "SHATTER THE MARKS. THE DAY WILL REPEAT." } else { "THE SAME DAY. AGAIN." };
    let st = Txt::new(TOPTEXT, k.anton, if v.portrait { 40.0 } else { 34.0 }, PAPER).anchor(0.5, 0.5);
    let sz = (text_size(ctx, v, &st, sub) + vec2(40.0, 10.0)) * inn;
    quad4(TOP, bp.slab(v, Rect::new(-sz.x * 0.5, size * 0.62 - sz.y * 0.5, sz.x, sz.y), 10.0, -20.0), INK);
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
    ["-", "C", "B", "A", "S"][r.min(4) as usize]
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

    let bonus = [1.0, 1.0, 1.1, 1.25, 1.5][l.rank as usize];
    let rows = [
        ("MARKS SHATTERED", format!("{} / {}", l.kills, l.spawned), l.kills as f32),
        ("BEST COMBO", format!("{}", l.best_combo), l.best_combo as f32),
        ("ONE MORES", format!("{}", l.crits), l.crits as f32),
        ("GHOST AND BIRD ASSISTS", format!("{}", l.assists), l.assists as f32),
        ("RANK BONUS", format!("x{bonus:.2}"), 0.0),
    ];
    let (rx, mut ry, rw, rh) = if por { (60.0, vis.y + 360.0, 960.0, 80.0) } else { (110.0, 350.0, 820.0, 70.0) };
    let stage = STAGE.with(|s| s.get());
    let rp = Persp::new(vec2(rx, ry), if por { 0.1 } else { 0.2 }, -0.04, 0.0).toward(ptr, vec2(960.0, 540.0), 960.0, 0.06);
    let ry0 = ry;
    for (i, (label, value, _)) in rows.iter().enumerate() {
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
            sfx("rank");
            let mut s = ctx.world.res_mut::<Site>();
            s.shake = 1.0;
            s.flash = 0.3;
            s.aberration = 1.0;
        }
        let e = (pt - rs) / 0.25;
        let sc = 1.0 + (1.0 - ease_out_back(e)) * 2.0;
        let rr = if por { 180.0 } else { 200.0 };
        burst(TOP, v.p(rank_at), rr * 0.75 * sc * v.scale, rr * 1.25 * sc * v.scale, 14, 5.0, pt * 0.2, RED);
        disc(TOP, v.p(rank_at), rr * 0.82 * sc * v.scale, INK, 40);
        ring(TOP, v.p(rank_at), rr * 0.74 * sc * v.scale, 6.0 * v.scale, PAPER, 40);
        // The letter is stamped down: it falls from edge-on and rocks as it lands.
        let lt = Txt::new(TOPTEXT, k.abril, rr * 1.5, if l.rank == 4 { GOLD } else { PAPER }).anchor(0.5, 0.5).scale(sc);
        let rock = (pt * 2.0).sin() * 0.12;
        let lp = Persp::new(rank_at + vec2(0.0, -8.0), rock - 0.2, (1.0 - ease_out_back(e.min(1.0))) * 1.3 + 0.1, -0.15);
        ptext(ctx, v, &lp, Vec3::ZERO, lt, rank_name(l.rank), vec3(2.0, 2.5, 9.0), 8, if l.rank == 4 { RED } else { DEEP });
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
            (Rect::new(1080.0, 900.0, 400.0, 84.0), Rect::new(1500.0, 900.0, 370.0, 84.0), Rect::new(110.0, 930.0, 260.0, 64.0))
        };
        let off = (1.0 - be) * 400.0;
        let bs = if por { 44.0 } else { 34.0 };
        let new_skills = affordable();
        if button(ctx, f, Rect::new(b1.x + off, b1.y, b1.w, b1.h), "SKILL TREE  [T]", bs, true, None, (TOP, TOPTEXT)) || ctx.input.pressed(Key::T) {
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
    let r = v.visible;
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
    let _ = r;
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
        let at = c + vec2(0.0, 0.0);
        let p = Persp::new(at, 0.25 + (1.0 - e) * 1.2, -0.1, -0.08);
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

// ---------------------------------------------------------------- the skill tree

pub fn tree(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let scroll = if v.portrait { ctx.world.res::<Site>().scroll } else { 0.0 };
    header(ctx, f, "THE LOOP", "INK SPENT HERE OUTLIVES THE DAY");
    let sv = save();
    let ui = TREE.with(|t| t.borrow().clone());
    let por = v.portrait;
    let ns = if por { 1.2 } else { 1.0 };
    let at = |i: usize| -> Vec2 {
        let (x, y) = SKILLS[i].at;
        if por { vec2(540.0 + (y - 610.0) * 0.98, vis.y + 1130.0 + (x - 960.0) * 0.98 - scroll) } else { vec2(x, y) }
    };
    let node_r = |i: usize| -> f32 {
        (if i == K_CORE {
            96.0
        } else if GATES.contains(&i) {
            60.0
        } else {
            50.0
        }) * ns
    };
    let gates_done = GATES.iter().all(|g| sv.levels[*g] > 0);
    let core = at(K_CORE);
    let enter = |i: usize| ease_out_back((e - 0.15 - at(i).distance(core) / 2400.0) / 0.4);

    // The clock face behind it all.
    let ce = ease_out_expo((e - 0.05) / 0.6);
    for (j, rr) in [330.0f32, 250.0, 420.0].iter().enumerate() {
        ring(SHAPE, v.p(core), rr * ns * ce * v.scale, 2.0 * v.scale, PAPER.alpha(0.12), 96);
        let a = f.t * 0.04 * (j as f32 + 1.0) * if j % 2 == 0 { 1.0 } else { -1.0 };
        for i in 0..60 {
            if i % (j + 1) != 0 {
                continue;
            }
            let b = a + i as f32 / 60.0 * TAU;
            let d = vec2(b.cos(), b.sin());
            let len = if i % 5 == 0 { 18.0 } else { 8.0 };
            line(SHAPE, v.p(core + d * rr * ns * ce), v.p(core + d * (rr * ns * ce - len)), 2.0 * v.scale, PAPER.alpha(0.18));
        }
    }

    // Hover and taps.
    let mut hovered = -1;
    for i in 0..N {
        if f.present && at(i).distance(f.pointer) < node_r(i) * 1.1 {
            hovered = i as i32;
        }
    }
    let touch = web_touch();
    let mut sel = if touch { ui.sel } else { hovered };
    if hovered >= 0 && f.pressed {
        let h = hovered as usize;
        if touch && ui.sel != hovered {
            sel = hovered;
            sfx("tick");
        } else {
            buy(ctx, h, at(h), f.t);
        }
    } else if touch && f.pressed && hovered < 0 && !tooltip_rect(v).contains(f.pointer) {
        sel = -1;
    }
    TREE.with(|t| t.borrow_mut().sel = sel);
    if hovered >= 0 {
        clickable();
    }
    let ui = TREE.with(|t| t.borrow().clone());
    let sv = save();

    // Lines between skills.
    for i in 1..N {
        let s = &SKILLS[i];
        let (a, b) = (at(s.parent), at(i));
        let en = enter(i);
        if en <= 0.0 {
            continue;
        }
        let b = a.lerp(b, en.min(1.0));
        let col = branch_color(s.branch);
        let owned = sv.levels[i] > 0;
        let avail = sv.levels[s.parent] > 0;
        if owned {
            let tb = ui.bought.iter().rev().find(|(n, _)| *n == i).map(|(_, t)| *t).unwrap_or(-10.0);
            let grow = ease_out_cubic((f.t - tb) / 0.35);
            let tip = a.lerp(b, grow);
            line(SHAPE, v.p(a), v.p(tip), 8.0 * v.scale, col);
            let len = a.distance(tip);
            let d = (b - a).normalize_or_zero();
            let mut s = (f.t * 140.0) % 46.0;
            while s < len {
                line(SHAPE, v.p(a + d * s), v.p(a + d * (s + 14.0).min(len)), 3.0 * v.scale, PAPER.alpha(0.85));
                s += 46.0;
            }
        } else if avail {
            let len = a.distance(b);
            let d = (b - a).normalize_or_zero();
            let mut s = 0.0;
            while s < len {
                line(SHAPE, v.p(a + d * s), v.p(a + d * (s + 16.0).min(len)), 3.0 * v.scale, PAPER.alpha(0.55));
                s += 28.0;
            }
        } else {
            line(SHAPE, v.p(a), v.p(b), 2.0 * v.scale, PAPER.alpha(0.14));
        }
    }
    // The three keystones each hold a thread to the core.
    for g in GATES {
        let a = at(g);
        let owned = sv.levels[g] > 0;
        let mid = (a + core) * 0.5 + (a - core).perp().normalize_or_zero() * 90.0;
        let mut prev = a;
        for j in 1..=16 {
            let q = j as f32 / 16.0;
            let p = a.lerp(mid, q).lerp(mid.lerp(core, q), q);
            if j % 2 == 0 || owned {
                let pulse = if owned { 0.55 + 0.45 * ((f.t * 5.0 - j as f32 * 0.5).sin() * 0.5 + 0.5) } else { 0.15 };
                line(SHAPE, v.p(prev), v.p(p), if owned { 4.0 } else { 2.0 } * v.scale, GOLD.alpha(pulse * enter(g).clamp(0.0, 1.0)));
            }
            prev = p;
        }
    }

    // The nodes.
    for i in 0..N {
        let p = at(i);
        let en = enter(i);
        if en <= 0.0 {
            continue;
        }
        let s = &SKILLS[i];
        let lv = sv.levels[i] as usize;
        let max = s.costs.len();
        let avail = i == K_CORE || sv.levels[s.parent] > 0;
        let cost = if i == K_CORE { BREAK_COST } else if lv < max { s.costs[lv] } else { 0.0 };
        let can = if i == K_CORE { gates_done && !sv.broken && sv.bank >= BREAK_COST } else { avail && lv < max && sv.bank >= cost };
        let hot = hovered == i as i32;
        let tb = ui.bought.iter().rev().find(|(n, _)| *n == i).map(|(_, t)| *t).unwrap_or(-10.0);
        let bump = (1.0 - ((f.t - tb) / 0.5).clamp(0.0, 1.0)) * ((f.t - tb) * 30.0).sin().abs();
        let shake = if ui.denied.0 == i as i32 { ((f.t - ui.denied.1) * 60.0).sin() * 10.0 * (1.0 - (f.t - ui.denied.1) / 0.4).max(0.0) } else { 0.0 };
        let p = p + vec2(shake, 0.0);
        let r = node_r(i) * en * (1.0 + if hot { 0.12 } else { 0.0 } + bump * 0.25);
        let col = branch_color(s.branch);
        if can {
            let pr = r * (1.35 + 0.08 * (f.t * 5.0).sin());
            burst(SHAPE, v.p(p), pr * 0.8 * v.scale, pr * v.scale, 10, i as f32, f.t * 0.8, GOLD.alpha(0.9));
        }
        if hot {
            burst(SHAPE, v.p(p), r * 0.95 * v.scale, r * 1.45 * v.scale, 7, i as f32 + 3.0, -f.t * 1.2, col);
        }
        if i == K_CORE {
            let cp = v.p(p);
            disc(SHAPE, cp + vec2(10.0, 12.0) * v.scale, r * v.scale, INK.alpha(0.6), 48);
            disc(SHAPE, cp, r * v.scale, if sv.broken { GOLD } else { INK }, 48);
            ring(SHAPE, cp, r * 0.92 * v.scale, 6.0 * v.scale, if gates_done { GOLD } else { PAPER }, 48);
            for j in 0..12 {
                let a = j as f32 / 12.0 * TAU;
                let d = vec2(a.cos(), a.sin());
                line(SHAPE, cp + d * r * 0.7 * v.scale, cp + d * r * 0.82 * v.scale, 4.0 * v.scale, PAPER);
            }
            let speed = if gates_done { 6.0 } else { 1.0 };
            let h1 = -f.t * speed;
            let h2 = -f.t * speed * 0.1;
            line(SHAPE, cp, cp + vec2(h1.cos(), h1.sin()) * r * 0.62 * v.scale, 5.0 * v.scale, RED);
            line(SHAPE, cp, cp + vec2(h2.cos(), h2.sin()) * r * 0.42 * v.scale, 8.0 * v.scale, PAPER);
            disc(SHAPE, cp, 10.0 * v.scale, RED, 12);
            if gates_done && !sv.broken {
                for j in 0..5 {
                    let a = j as f32 * 1.3 + 0.4;
                    let d = vec2(a.cos(), a.sin());
                    line(SHAPE, cp + d * r * 0.3 * v.scale, cp + rotate(d, 0.3) * r * 1.0 * v.scale, 3.0 * v.scale, GOLD);
                }
            }
            let label = if sv.broken { "BROKEN" } else if gates_done { "BREAK IT" } else { "THE LOOP" };
            // On a phone the tree turns on its side and a node sits where the label would go.
            if !por {
                let lt = Txt::new(TEXT, k.abril, 38.0, if sv.broken { GOLD } else { PAPER }).anchor(0.5, 0.5).rot(-0.06);
                text(ctx, v, p + vec2(0.0, r + 34.0), lt, label);
            }
            continue;
        }
        let pts = [p + vec2(0.0, -r), p + vec2(r, 0.0), p + vec2(0.0, r), p + vec2(-r, 0.0)].map(|q| v.p(p + rotate(q - p, -0.12)));
        let shadow = pts.map(|q| q + vec2(8.0, 9.0) * v.scale);
        poly(SHAPE, &shadow, INK.alpha(0.6));
        let (fill, fg, edge) = if lv > 0 {
            (col, INK, PAPER)
        } else if avail {
            (INK, PAPER, PAPER.alpha(0.85))
        } else {
            (INK.alpha(0.8), PAPER.alpha(0.3), PAPER.alpha(0.2))
        };
        poly(SHAPE, &pts, fill);
        outline(SHAPE, &pts, 3.0 * v.scale, edge);
        let gt = Txt::new(TEXT, k.abril, r * 0.72, fg).anchor(0.5, 0.5).rot(-0.12);
        text(ctx, v, p, gt, s.code);
        let lt = Txt::new(TEXT, k.anton, if por { 30.0 } else { 23.0 }, if avail { PAPER } else { PAPER.alpha(0.35) }).anchor(0.5, 0.5);
        text(ctx, v, p + vec2(0.0, r + 22.0), lt, s.name);
        for j in 0..max {
            let q = p + vec2((j as f32 - (max as f32 - 1.0) * 0.5) * 20.0 * ns, r + 48.0 * ns);
            let filled = j < lv;
            let sz = 7.0 * ns * v.scale;
            let c = v.p(q);
            quad4(SHAPE, [c + vec2(0.0, -sz), c + vec2(sz, 0.0), c + vec2(0.0, sz), c + vec2(-sz, 0.0)], if filled { col } else { PAPER.alpha(0.25) });
        }
    }

    // The bank.
    let shown = approach(ui.shown as f32, sv.bank as f32, 8.0, f.dt) as f64;
    let shown = if (shown - sv.bank).abs() < 1.0 { sv.bank } else { shown };
    TREE.with(|t| t.borrow_mut().shown = shown);
    let be = ease_out_expo((e - 0.2) / 0.5);
    let br = if por { Rect::new(480.0 + (1.0 - be) * 600.0, vis.y + 300.0, 560.0, 110.0) } else { Rect::new(1330.0 + (1.0 - be) * 600.0, 110.0, 540.0, 100.0) };
    slab(SHAPE, v.r(Rect::new(br.x + 10.0, br.y + 9.0, br.w, br.h)), 16.0 * v.scale, GOLD);
    slab(SHAPE, v.r(br), 16.0 * v.scale, INK);
    text(ctx, v, vec2(br.x + 34.0, br.y + 30.0), Txt::new(TEXT, k.anton, 24.0, PAPER.alpha(0.7)).anchor(0.0, 0.5), "INK IN THE BANK");
    text(ctx, v, vec2(br.x + br.w - 30.0, br.y + br.h * 0.58), Txt::new(TEXT, k.abril, 66.0, GOLD).anchor(1.0, 0.5).rot(-0.03), &fmt(shown));
    let meta = if sv.days == 0 {
        "NO DAYS LIVED YET".to_string()
    } else {
        format!("{} DAYS LIVED  //  BEST RANK {}", sv.days, rank_name(sv.best))
    };
    text(ctx, v, vec2(br.x + 30.0, br.y + br.h + 26.0), Txt::new(TEXT, k.monob, if por { 20.0 } else { 15.0 }, CYAN), &meta);

    // The next day.
    let nr = if por { Rect::new(60.0, vis.y + 1890.0 - scroll, 960.0, 120.0) } else { Rect::new(1460.0, 968.0, 410.0, 84.0) };
    let label = format!("BEGIN DAY {}  [L]", sv.days + 1);
    if button(ctx, f, nr, &label, if por { 46.0 } else { 32.0 }, true, None, (SHAPE, TEXT)) {
        begin(ctx);
        go(ctx, MENU, f.pointer);
    }

    // Forgetting everything takes a long press.
    if sv.days > 0 || sv.levels.iter().skip(1).any(|l| *l > 0) {
        let rr = if por { Rect::new(60.0, nr.y + 170.0, 700.0, 50.0) } else { Rect::new(64.0, 1018.0, 470.0, 40.0) };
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

    // What the selected skill does.
    if sel >= 0 {
        tooltip(ctx, f, sel as usize, at(sel as usize), node_r(sel as usize), &sv);
    }

    if por {
        scroll_page(ctx, f, nr.y + 300.0 + scroll - vis.y - vis.h);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.bloom_x = approach(s.bloom_x, core.x, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, core.y, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, if gates_done { 340.0 } else { 220.0 }, 4.0, f.dt);
}

fn tooltip_rect(v: &View) -> Rect {
    let vis = v.vis();
    Rect::new(40.0, vis.y + vis.h - 400.0, 1000.0, 360.0)
}

fn tooltip(ctx: &mut Ctx, f: &Frame, i: usize, p: Vec2, r: f32, sv: &Save) {
    let v = &f.view;
    let k = kit();
    let s = &SKILLS[i];
    let por = v.portrait;
    let w = if por { 1000.0 } else { 470.0 };
    let pr = if por {
        tooltip_rect(v)
    } else {
        let x = if p.x > 1250.0 { p.x - r - 40.0 - w } else { p.x + r + 40.0 };
        Rect::new(x, (p.y - 110.0).clamp(240.0, 760.0), w, 250.0)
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
        text(ctx, v, vec2(pr.x + pr.w - 30.0, pr.y + 30.0), lt, &format!("LV {lv} / {max}"));
    }
    let dt = Txt::new(OVERTEXT, k.body, if por { 32.0 } else { 22.0 }, PAPER.alpha(0.9));
    let dh = paragraph(ctx, v, vec2(pr.x + 34.0, pr.y + if por { 90.0 } else { 72.0 }), pr.w - 68.0, dt, s.desc, 1.25);
    let gates_done = GATES.iter().all(|g| sv.levels[*g] > 0);
    let (msg, ok) = if i == K_CORE {
        if sv.broken {
            ("BROKEN. THE DAYS GO ON FOR FUN.".to_string(), true)
        } else if !gates_done {
            ("LOCKED: LEARN ALL-OUT, PARADOX AND GOLD RUSH".to_string(), false)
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
            deny("MASTER THE THREE PATHS");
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
