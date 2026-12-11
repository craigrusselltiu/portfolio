//! Craig Russell Tiu's portfolio: a Fowlr game that is a website.

mod content;
mod game;
mod gfx;
mod pages;

use fowlr::prelude::*;
use gfx::*;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Reflect, Clone, Copy)]
enum Scene {
    Site,
}

/// Pages, in menu order after the menu itself.
pub const MENU: u32 = 0;
pub const WORKS: u32 = 1;
pub const ENGINE: u32 = 2;
pub const PROFILE: u32 = 3;
pub const ARCHIVE: u32 = 4;
pub const CONTACT: u32 = 5;
pub const LOOP: u32 = 6;
pub const PAGE_NAMES: [&str; 7] = ["MENU", "WORKS", "ENGINE", "PROFILE", "ARCHIVE", "CONTACT", "LOOP"];

/// Everything the site remembers between frames. It lives in the world, so the x-ray can
/// read it and rewinding restores it.
#[derive(Component)]
#[fowlr(default)]
pub struct Site {
    /// Seconds of site time; rewinding winds it back.
    pub clock: f32,
    pub page: u32,
    /// When the current page was entered, in site time.
    pub entered: f32,
    /// When the last transition started; negative when there was none.
    pub turned: f32,
    pub from: u32,
    /// Where the transition was triggered, in design units.
    pub burst_x: f32,
    pub burst_y: f32,
    pub intro: f32,
    pub hover: i32,
    pub focus: i32,
    pub work: i32,
    pub scroll: f32,
    pub scroll_to: f32,
    pub xray: f32,
    pub xray_on: bool,
    pub flash: f32,
    pub shake: f32,
    pub aberration: f32,
    pub bloom_x: f32,
    pub bloom_y: f32,
    pub bloom_r: f32,
    pub bloom_s: f32,
    pub pointer_x: f32,
    pub pointer_y: f32,
    pub preset: u32,
    pub storm: f32,
    pub sound: bool,
}

impl Default for Site {
    fn default() -> Self {
        Site {
            clock: 0.0,
            page: MENU,
            entered: 0.0,
            turned: -10.0,
            from: MENU,
            burst_x: 960.0,
            burst_y: 540.0,
            intro: 0.0,
            hover: -1,
            focus: -1,
            work: 0,
            scroll: 0.0,
            scroll_to: 0.0,
            xray: 0.0,
            xray_on: false,
            flash: 0.0,
            shake: 0.0,
            aberration: 0.0,
            bloom_x: 0.3,
            bloom_y: 0.4,
            bloom_r: 0.0,
            bloom_s: 1.0,
            pointer_x: 960.0,
            pointer_y: 540.0,
            preset: 0,
            storm: 0.0,
            sound: true,
        }
    }
}

/// One of the menu's words. The layout places it; `scale` and `tilt` are the x-ray's to edit.
#[derive(Component, Default, Clone)]
#[fowlr(default)]
pub struct Word {
    pub index: u32,
    pub label: String,
    pub hover: f32,
    pub pop: f32,
    pub pop_v: f32,
    pub scale: f32,
    pub tilt: f32,
}

/// A triangle of the previous page, flying off.
#[derive(Component, Default, Clone, Copy)]
#[fowlr(default)]
pub struct Shard {
    pub center: Vec2,
    pub size: Vec2,
    /// Source rectangle in the frozen frame's pixels.
    pub src: Rect,
    pub a: Vec2,
    pub b: Vec2,
    pub c: Vec2,
    pub vel: Vec2,
    pub spin: f32,
    pub flip: f32,
    pub delay: f32,
    pub age: f32,
}

/// A spark thrown by a click.
#[derive(Component, Default, Clone, Copy)]
#[fowlr(default)]
pub struct Spark {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub age: f32,
    pub size: f32,
    pub red: bool,
}

/// Fonts, shaders and images, loaded once.
#[derive(Clone)]
pub struct Kit {
    pub abril: Font,
    pub dm: Font,
    pub dmi: Font,
    pub anton: Font,
    pub archivo: Font,
    pub mono: Font,
    pub monob: Font,
    pub marker: Font,
    pub body: Font,
    pub bodyb: Font,
    pub bodyi: Font,
    pub bg: Shader,
    pub poly: Shader,
    pub portrait: Shader,
    pub shard: Shader,
    pub post: Shader,
    pub fill: Shader,
    pub face: Image,
    pub mark: Image,
    pub panda_run: Image,
    pub panda_idle: Image,
    pub panda_ref: Image,
    pub images: HashMap<&'static str, Image>,
}

/// Per-frame facts every page reads.
#[derive(Clone, Copy)]
pub struct Frame {
    pub view: View,
    /// The pointer in design units, and whether it is over the page.
    pub pointer: Vec2,
    pub present: bool,
    pub pressed: bool,
    pub released: bool,
    pub down: bool,
    pub t: f32,
    pub dt: f32,
    /// Seconds since the page was entered.
    pub e: f32,
    pub touch_scroll: f32,
}

thread_local! {
    static KIT: RefCell<Option<Kit>> = const { RefCell::new(None) };
    static FROZEN: RefCell<FrozenFrame> = RefCell::new(FrozenFrame::default());
    static HISTORY: RefCell<(f32, Vec<(f32, Value)>)> = const { RefCell::new((0.0, Vec::new())) };
    static REWIND: RefCell<(bool, f32)> = const { RefCell::new((false, 0.0)) };
    static LINK: RefCell<String> = const { RefCell::new(String::new()) };
    static SOUNDS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    static CLICKABLE: RefCell<bool> = const { RefCell::new(false) };
    static FPS: RefCell<f32> = const { RefCell::new(60.0) };
    static DRAG: RefCell<Option<(f32, f32)>> = const { RefCell::new(None) };
    static XRAY_PICK: RefCell<Option<(Entity, String, String, f64, f32)>> = const { RefCell::new(None) };
    static TRAIL: RefCell<Vec<Vec2>> = const { RefCell::new(Vec::new()) };
    static XRAY_SELECTED: RefCell<Option<Entity>> = const { RefCell::new(None) };
    static SHADER_SOURCE: RefCell<String> = const { RefCell::new(String::new()) };
    static BLOCKED: RefCell<bool> = const { RefCell::new(false) };
}

/// While the game holds the pointer (over a mark, or between days), pages do not see it.
pub fn set_blocked(on: bool) {
    BLOCKED.with(|b| *b.borrow_mut() = on);
}

pub fn clear_history() {
    HISTORY.with(|h| h.borrow_mut().1.clear());
}

pub fn kit() -> Kit {
    KIT.with(|k| k.borrow().clone().expect("kit"))
}

/// Queues a sound for the page to synthesise.
pub fn sfx(name: &'static str) {
    SOUNDS.with(|s| s.borrow_mut().push(name));
}

/// Marks a link under the pointer: a click opens it.
pub fn hover_link(url: &str) {
    LINK.with(|l| *l.borrow_mut() = url.to_string());
    clickable();
}

/// The pointer is over something that responds.
pub fn clickable() {
    CLICKABLE.with(|c| *c.borrow_mut() = true);
}

pub fn rewinding() -> f32 {
    REWIND.with(|r| r.borrow().1)
}

pub fn set_rewind(on: bool) {
    REWIND.with(|r| r.borrow_mut().0 = on);
}

pub fn fps() -> f32 {
    FPS.with(|f| *f.borrow())
}

pub fn frozen() -> FrozenFrame {
    FROZEN.with(|f| f.borrow().clone())
}

fn init(app: &mut App) {
    app.window("Craig Russell Tiu", 1920, 1080);
    for (layer, name) in ALL.iter().zip(["bg", "shape", "text", "over", "overtext", "shards", "top", "toptext"]) {
        app.layer(*layer, name, 1080.0);
    }
    app.resource(Site::default());
    app.resource(game::Loop::default());
    app.screen(Scene::Site)
        .enter(setup)
        .update(tick)
        .update(background)
        .update(game::update)
        .update(page)
        .update(effects)
        .update(hud)
        .update(game::hud)
        .update(cursor)
        .update(finish);
    app.start(Scene::Site);
}

fn setup(ctx: &mut Ctx) {
    let mut images = HashMap::new();
    for p in content::PROJECTS {
        match p.art {
            content::Art::Shot(path) | content::Art::Logo(path) => {
                images.insert(path, ctx.image(path));
            }
            _ => {}
        }
    }
    let kit = Kit {
        abril: ctx.font("fonts/AbrilFatface-Regular.ttf"),
        dm: ctx.font("fonts/DMSerifDisplay-Regular.ttf"),
        dmi: ctx.font("fonts/DMSerifDisplay-Italic.ttf"),
        anton: ctx.font("fonts/Anton-Regular.ttf"),
        archivo: ctx.font("fonts/ArchivoBlack-Regular.ttf"),
        mono: ctx.font("fonts/SpaceMono-Regular.ttf"),
        monob: ctx.font("fonts/SpaceMono-Bold.ttf"),
        marker: ctx.font("fonts/PermanentMarker-Regular.ttf"),
        body: ctx.font("fonts/Barlow-Medium.ttf"),
        bodyb: ctx.font("fonts/Barlow-Bold.ttf"),
        bodyi: ctx.font("fonts/Barlow-MediumItalic.ttf"),
        bg: ctx.shader("shaders/bg.wgsl"),
        poly: ctx.shader("shaders/poly.wgsl"),
        portrait: ctx.shader("shaders/portrait.wgsl"),
        shard: ctx.shader("shaders/shard.wgsl"),
        post: ctx.shader("shaders/post.wgsl"),
        fill: ctx.shader("shaders/fill.wgsl"),
        face: ctx.image("images/portrait.png"),
        mark: ctx.image("images/fowlr_mark.png"),
        panda_run: ctx.image("images/panda_run.png"),
        panda_idle: ctx.image("images/panda_idle.png"),
        panda_ref: ctx.image("images/panda_ref.png"),
        images,
    };
    KIT.with(|k| *k.borrow_mut() = Some(kit));
    game::load();
    if let Some(bytes) = ctx.host.bytes("shaders/bg.wgsl") {
        SHADER_SOURCE.with(|s| *s.borrow_mut() = String::from_utf8_lossy(&bytes).into_owned());
    }
    for (i, label) in ["WORKS", "ENGINE", "PROFILE", "ARCHIVE", "CONTACT"].iter().enumerate() {
        ctx.world.spawn((Word {
            index: i as u32,
            label: label.to_string(),
            scale: 1.0,
            ..Default::default()
        },));
    }
    let skip = web_flag("skipIntro");
    let mut site = ctx.world.res_mut::<Site>();
    if skip {
        site.intro = 10.0;
    }
    if let Some(page) = web_page() {
        site.page = page;
        site.intro = 10.0;
    }
}

/// Builds this frame's shared facts, without the pointer while the game holds it.
pub fn frame(ctx: &Ctx) -> Frame {
    let mut f = frame_raw(ctx);
    if BLOCKED.with(|b| *b.borrow()) {
        f.present = false;
        f.pressed = false;
        f.released = false;
        f.down = false;
    }
    f
}

/// This frame's facts with the pointer as it is.
pub fn frame_raw(ctx: &Ctx) -> Frame {
    let site = ctx.world.res::<Site>();
    let view = View::of(ctx);
    let pointer = view.d(ctx.cursor(BG));
    let touch = DRAG.with(|d| d.borrow().map_or(0.0, |(_, v)| v));
    Frame {
        view,
        pointer,
        present: !ctx.input.cursor_left,
        pressed: ctx.input.mouse_pressed(Mouse::Left),
        released: ctx.input.mouse_released(Mouse::Left),
        down: ctx.input.mouse_down(Mouse::Left),
        t: site.clock,
        dt: ctx.dt,
        e: site.clock - site.entered,
        touch_scroll: touch,
    }
}

/// Starts a transition to `to`, shattering what is on screen from `at` (design units).
pub fn go(ctx: &mut Ctx, to: u32, at: Vec2) {
    let view = View::of(ctx);
    {
        let site = ctx.world.res::<Site>();
        if site.page == to || site.clock - site.turned < 0.25 {
            return;
        }
    }
    sfx("slam");
    let handle = FrozenFrame::default();
    ctx.draw.freeze(&handle);
    FROZEN.with(|f| *f.borrow_mut() = handle);
    // Clear the old shards and cut new ones from the visible window.
    let old: Vec<Entity> = ctx
        .world
        .query::<&Shard>()
        .iter()
        .map(|(e, _)| e)
        .collect();
    for e in old {
        ctx.world.despawn(e);
    }
    let (cols, rows) = if view.portrait { (5, 8) } else { (8, 5) };
    let vis = view.visible;
    let win = view.window;
    let seed = ctx.world.res::<Site>().clock;
    let jitter = |i: usize, j: usize| -> Vec2 {
        let edge_x = i == 0 || i == cols;
        let edge_y = j == 0 || j == rows;
        let jx = if edge_x { 0.0 } else { (hash2(i as f32 + seed, j as f32) - 0.5) * 0.7 };
        let jy = if edge_y { 0.0 } else { (hash2(j as f32 - seed, i as f32 * 3.1) - 0.5) * 0.7 };
        vec2(
            vis.x + (i as f32 + jx) / cols as f32 * vis.w,
            vis.y + (j as f32 + jy) / rows as f32 * vis.h,
        )
    };
    let burst = view.p(at);
    for i in 0..cols {
        for j in 0..rows {
            let q = [jitter(i, j), jitter(i + 1, j), jitter(i + 1, j + 1), jitter(i, j + 1)];
            let tris = if (i + j) % 2 == 0 {
                [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]
            } else {
                [[q[0], q[1], q[3]], [q[1], q[2], q[3]]]
            };
            for tri in tris {
                let min = tri[0].min(tri[1]).min(tri[2]);
                let max = tri[0].max(tri[1]).max(tri[2]);
                let size = (max - min).max(Vec2::splat(1.0));
                let center = (min + max) * 0.5;
                let to_px = |p: Vec2| (p - vis.pos()) / vis.size() * win;
                let (pmin, pmax) = (to_px(min), to_px(max));
                let uv = |p: Vec2| (p - min) / size;
                let away = (tri[0] + tri[1] + tri[2]) / 3.0 - burst;
                let dist = away.length();
                let dir = away / dist.max(1.0);
                let k = hash2(i as f32 * 7.0 + seed, j as f32 * 3.0 + tri[0].x);
                ctx.world.spawn((Shard {
                    center,
                    size,
                    src: Rect::new(pmin.x, pmin.y, pmax.x - pmin.x, pmax.y - pmin.y),
                    a: uv(tri[0]),
                    b: uv(tri[1]),
                    c: uv(tri[2]),
                    vel: dir * (700.0 + 900.0 * k) + vec2(0.0, -250.0),
                    spin: (k - 0.5) * 7.0,
                    flip: 2.0 + 5.0 * hash(k * 9.1),
                    delay: dist / 4000.0,
                    age: 0.0,
                },));
            }
        }
    }
    let mut site = ctx.world.res_mut::<Site>();
    site.from = site.page;
    site.page = to;
    site.turned = site.clock;
    site.entered = site.clock;
    site.burst_x = at.x;
    site.burst_y = at.y;
    site.flash = 0.55;
    site.shake = 1.0;
    site.aberration = 1.0;
    site.hover = -1;
    site.focus = -1;
    site.scroll = 0.0;
    site.scroll_to = 0.0;
    web_set_page(to);
}

pub fn throw_sparks(ctx: &mut Ctx, at: Vec2, n: usize, red: bool) {
    let t = ctx.world.res::<Site>().clock;
    for i in 0..n {
        let a = hash(t * 13.0 + i as f32) * std::f32::consts::TAU;
        let s = 300.0 + 900.0 * hash(t + i as f32 * 2.7);
        ctx.world.spawn((Spark {
            pos: at,
            vel: vec2(a.cos(), a.sin()) * s,
            life: 0.35 + 0.4 * hash(i as f32 + t * 3.0),
            age: 0.0,
            size: 10.0 + 26.0 * hash(i as f32 * 5.3 + t),
            red: red && i % 3 != 0,
        },));
    }
}

fn tick(ctx: &mut Ctx) {
    let dt = ctx.dt;
    // Rewind: hold R, or the engine page's button.
    let held = ctx.input.down(Key::R) && !ctx.input.down(Key::Ctrl);
    // The page's buttons ask again every frame they are held.
    let asked = REWIND.with(|r| std::mem::replace(&mut r.borrow_mut().0, false));
    let want = (held || asked) && !game::modal(ctx) && game::rewind_ok(ctx);
    let amount = REWIND.with(|r| {
        let mut r = r.borrow_mut();
        r.1 = approach(r.1, if want { 1.0 } else { 0.0 }, 10.0, dt);
        r.1
    });
    // History is kept on its own clock, about sixty snapshots a second whatever the frame
    // rate; rewinding runs that clock backward at double speed.
    if want {
        sfx("rewind");
        let snap = HISTORY.with(|h| {
            let mut h = h.borrow_mut();
            h.0 -= dt * 2.0;
            let mut last = None;
            while h.1.last().is_some_and(|e| e.0 > h.0) {
                last = h.1.pop();
            }
            if h.1.is_empty() && last.is_none() {
                h.0 = 0.0;
            }
            last.map(|e| e.1)
        });
        if let Some(snap) = snap {
            let ink = game::ink_now(ctx);
            let t = game::day_now(ctx);
            if ctx.world.restore(&snap).is_err() {
                HISTORY.with(|h| h.borrow_mut().1.clear());
            } else {
                game::on_rewind(ctx, ink, t);
            }
        }
    } else {
        let due = HISTORY.with(|h| {
            let mut h = h.borrow_mut();
            h.0 += dt;
            h.1.last().is_none_or(|e| h.0 - e.0 >= 1.0 / 60.0)
        });
        if due {
            let snap = ctx.world.snapshot();
            HISTORY.with(|h| {
                let mut h = h.borrow_mut();
                let at = h.0;
                h.1.push((at, snap));
                if h.1.len() > 1200 {
                    h.1.drain(..120);
                }
            });
        }
    }
    let _ = amount;
    FPS.with(|f| {
        let mut f = f.borrow_mut();
        if dt > 0.0 {
            *f = *f * 0.95 + (1.0 / dt) * 0.05;
        }
    });
    LINK.with(|l| l.borrow_mut().clear());
    CLICKABLE.with(|c| *c.borrow_mut() = false);

    let view = View::of(ctx);
    let pointer = view.d(ctx.cursor(BG));
    // Touch and mouse drags scroll pages.
    let down = ctx.input.mouse_down(Mouse::Left);
    DRAG.with(|d| {
        let mut d = d.borrow_mut();
        *d = if down && !ctx.input.cursor_left {
            match *d {
                Some((y, _)) => Some((pointer.y, pointer.y - y)),
                None => Some((pointer.y, 0.0)),
            }
        } else {
            None
        };
    });
    let xray_key = ctx.input.pressed(Key::X);
    let mut site = ctx.world.res_mut::<Site>();
    if !want {
        site.clock += dt;
        site.intro += dt;
    }
    if xray_key {
        site.xray_on = !site.xray_on;
        sfx("tick");
    }
    let target = if site.xray_on { 1.0 } else { 0.0 };
    site.xray = approach(site.xray, target, 9.0, dt);
    site.flash = approach(site.flash, 0.0, 7.0, dt);
    site.shake = approach(site.shake, 0.0, 6.0, dt);
    site.aberration = approach(site.aberration, 0.0, 4.0, dt);
    site.pointer_x = approach(site.pointer_x, pointer.x, 8.0, dt);
    site.pointer_y = approach(site.pointer_y, pointer.y, 8.0, dt);
    site.scroll = approach(site.scroll, site.scroll_to, 14.0, dt);
    let preset_storm = if site.preset == 2 { 1.0 } else { 0.0 };
    site.storm = approach(site.storm, preset_storm, 2.0, dt);
    let skip_intro = site.intro < 3.2
        && (ctx.input.mouse_pressed(Mouse::Left) || ctx.input.pressed(Key::Escape) || ctx.input.pressed(Key::Enter) || ctx.input.pressed(Key::Space));
    if skip_intro && site.intro > 0.3 {
        site.intro = 3.2;
        site.entered = site.clock - 0.6;
    }
    let page = site.page;
    let intro_done = site.intro >= 3.2;
    drop(site);
    if intro_done
        && page != MENU
        && !game::modal(ctx)
        && (ctx.input.pressed(Key::Escape) || ctx.input.pressed(Key::Backspace) || ctx.input.mouse_pressed(Mouse::Right))
    {
        go(ctx, MENU, pointer);
    }
}

fn background(ctx: &mut Ctx) {
    let f = frame(ctx);
    let k = kit();
    let site = ctx.world.res::<Site>();
    let vis = f.view.visible;
    let aspect = vis.w / vis.h;
    let mut m = Material::new(k.bg);
    let p = f.view.p(vec2(site.pointer_x, site.pointer_y));
    let ptr = (p - vis.pos()) / vis.size();
    let bloom = (f.view.p(vec2(site.bloom_x, site.bloom_y)) - vis.pos()) / vis.size();
    let intro = site.intro;
    let darkness = match site.page {
        MENU => 0.0,
        WORKS | ARCHIVE => 0.42,
        ENGINE => 0.5,
        LOOP => 0.62,
        _ => 0.3,
    };
    let reveal = if intro < 3.2 { ease_in_out((intro - 1.6) / 1.2) } else { 1.0 };
    m.params[0] = [site.clock, aspect, ptr.x, ptr.y];
    m.params[1] = [bloom.x, bloom.y, site.bloom_r * f.view.scale / vis.h, site.bloom_s];
    m.params[2] = [reveal, 1.0, darkness * reveal + (1.0 - reveal) * 0.98, 0.0];
    m.params[3] = [0.0, site.storm, 0.06, 0.0];
    drop(site);
    ctx.draw.rect(BG, vis, Color::WHITE).material(m);
}

fn page(ctx: &mut Ctx) {
    let f = frame(ctx);
    let (page, intro) = {
        let s = ctx.world.res::<Site>();
        (s.page, s.intro)
    };
    if intro < 3.2 && page == MENU {
        pages::intro(ctx, &f, intro);
        if intro < 2.2 {
            return;
        }
    }
    match page {
        MENU => pages::menu(ctx, &f),
        WORKS => pages::works(ctx, &f),
        ENGINE => pages::engine(ctx, &f),
        PROFILE => pages::profile(ctx, &f),
        ARCHIVE => pages::archive(ctx, &f),
        LOOP => game::tree(ctx, &f),
        _ => pages::contact(ctx, &f),
    }
}

fn effects(ctx: &mut Ctx) {
    let f = frame(ctx);
    let k = kit();
    let dt = if rewinding() > 0.5 { 0.0 } else { f.dt };
    let (turned, clock, burst, from, to) = {
        let s = ctx.world.res::<Site>();
        (s.turned, s.clock, vec2(s.burst_x, s.burst_y), s.from, s.page)
    };
    // The slash: a red band sweeps across while the old page breaks.
    let since = clock - turned;
    if (0.0..0.75).contains(&since) {
        let v = f.view.vis();
        let t = ease_out_expo(since / 0.45);
        let out = ease_in_out((since - 0.4) / 0.35);
        let w = v.w.max(v.h) * 2.2;
        let center = vec2(v.x + v.w * 0.5, v.y + v.h * 0.5);
        let angle = -0.42;
        let dir = rotate(vec2(1.0, 0.0), angle);
        let nrm = vec2(-dir.y, dir.x);
        let thick = v.h * 0.32 * (1.0 - out);
        let off = (t - 1.0) * w * 0.8 + out * w * 0.9;
        let c = center + dir * off;
        let pts = [
            f.view.p(c - dir * w * 0.5 - nrm * thick * 0.5),
            f.view.p(c + dir * w * 0.5 - nrm * thick * 0.65),
            f.view.p(c + dir * w * 0.5 + nrm * thick * 0.5),
            f.view.p(c - dir * w * 0.5 + nrm * thick * 0.6),
        ];
        quad4(OVER, pts, RED);
        let inner = [
            f.view.p(c - dir * w * 0.5 - nrm * thick * 0.18),
            f.view.p(c + dir * w * 0.5 - nrm * thick * 0.25),
            f.view.p(c + dir * w * 0.5 + nrm * thick * 0.12),
            f.view.p(c - dir * w * 0.5 + nrm * thick * 0.2),
        ];
        quad4(OVER, inner, INK);
        let label = PAGE_NAMES[to as usize];
        let size = if f.view.portrait { 200.0 } else { 260.0 };
        let slide = (1.0 - ease_out_expo(since / 0.3)) * 900.0 - out * 1400.0;
        let at = center + dir * slide;
        text(
            ctx,
            &f.view,
            at + vec2(10.0, 10.0),
            Txt::new(OVERTEXT, k.abril, size, RED).anchor(0.5, 0.5).rot(angle).shear(-0.2),
            label,
        );
        text(
            ctx,
            &f.view,
            at,
            Txt::new(OVERTEXT, k.abril, size, PAPER).anchor(0.5, 0.5).rot(angle).shear(-0.2),
            label,
        );
        let _ = from;
    }
    // Shards of the frozen page.
    let frozen = frozen();
    let mut done = Vec::new();
    let mut shards: Vec<(Entity, Shard)> = Vec::new();
    for (e, s) in ctx.world.query::<&mut Shard>().iter() {
        s.age += dt;
        let t = (s.age - s.delay).max(0.0);
        if t > 1.6 {
            done.push(e);
        }
        shards.push((e, *s));
    }
    for e in done {
        ctx.world.despawn(e);
    }
    for (_, s) in shards {
        let t = (s.age - s.delay).max(0.0);
        let pos = s.center + s.vel * t + vec2(0.0, 1400.0) * t * t * 0.5 - (burst - burst);
        let flip = (s.flip * t).cos();
        let scale = 1.0 + t * 0.6;
        let mut m = Material::new(k.shard);
        m.params[0] = [s.a.x, s.a.y, s.b.x, s.b.y];
        m.params[1] = [s.c.x, s.c.y, 0.9 * (1.0 - (t * 2.0).min(1.0)) + 0.15, 0.55 + 0.45 * flip.abs()];
        m.params[2] = [1.0, 0.11, 0.26, (t * 1.5).min(0.6)];
        let alpha = 1.0 - ((t - 1.1) / 0.5).clamp(0.0, 1.0);
        ctx.draw
            .frozen_image(SHARDS, &frozen, Rect::new(pos.x, pos.y, s.size.x * scale * flip.abs().max(0.05), s.size.y * scale))
            .src(s.src)
            .anchor(0.5, 0.5)
            .rot(s.spin * t)
            .tint(Color::WHITE.alpha(alpha))
            .material(m);
    }
    // Sparks.
    let mut dead = Vec::new();
    let mut sparks = Vec::new();
    for (e, s) in ctx.world.query::<&mut Spark>().iter() {
        s.age += dt;
        s.vel *= (-4.0 * dt).exp();
        s.pos += s.vel * dt;
        if s.age > s.life {
            dead.push(e);
        }
        sparks.push(*s);
    }
    for e in dead {
        ctx.world.despawn(e);
    }
    for s in sparks {
        let k = 1.0 - s.age / s.life;
        let p = f.view.p(s.pos);
        let r = s.size * k * f.view.scale;
        let rot = s.age * 9.0 + s.pos.x;
        burst_shape(TOP, p, r * 0.35, r, 4, rot, if s.red { RED } else { PAPER });
    }
}

fn burst_shape(layer: Layer, c: Vec2, r_in: f32, r_out: f32, n: usize, rot: f32, color: Color) {
    gfx::burst(layer, c, r_in, r_out, n, 0.0, rot, color);
}

fn hud(ctx: &mut Ctx) {
    let f = frame(ctx);
    pages::hud(ctx, &f);
    xray(ctx, &f);
    let hot = CLICKABLE.with(|c| *c.borrow());
    // A click on nothing still answers: a few sparks, which the x-ray lists as entities.
    if f.pressed && !hot && ctx.world.res::<Site>().intro >= 3.2 {
        throw_sparks(ctx, f.pointer, 7, false);
        ctx.world.res_mut::<Site>().shake += 0.12;
    }
}

/// The cursor: a turning star that blooms over anything clickable.
fn cursor(ctx: &mut Ctx) {
    let f = frame_raw(ctx);
    let k = kit();
    let hot = CLICKABLE.with(|c| *c.borrow());
    if f.present && !web_touch() {
        let t = f.t;
        let p = f.view.p(f.pointer);
        let s = f.view.scale;
        // An ink trail behind the cursor, tapering as it goes.
        let trail = TRAIL.with(|tr| {
            let mut tr = tr.borrow_mut();
            tr.insert(0, f.pointer);
            tr.truncate(12);
            tr.clone()
        });
        for (i, w) in trail.windows(2).enumerate() {
            let fade = 1.0 - i as f32 / 11.0;
            if w[0].distance(w[1]) > 0.5 {
                line(TOP, f.view.p(w[0]), f.view.p(w[1]), 9.0 * s * fade, RED.alpha(0.75 * fade));
            }
        }
        let r = if hot { 30.0 } else { 18.0 } * s;
        let col = if hot { RED } else { PAPER };
        gfx::burst(TOP, p, r * 0.45, r, 5, 1.0, t * 2.0, INK);
        gfx::burst(TOP, p, r * 0.32, r * 0.78, 5, 1.0, t * 2.0, col);
        disc(TOP, p, 3.0 * s, INK, 10);
        if f.down {
            ring(TOP, p, r * 1.5, 3.0 * s, RED, 28);
        }
        let _ = k;
    }
}

/// The x-ray overlay: every entity's components, live, with numbers to drag.
fn xray(ctx: &mut Ctx, f: &Frame) {
    let amount = ctx.world.res::<Site>().xray;
    if amount < 0.02 {
        return;
    }
    let k = kit();
    let v = &f.view;
    let vis = v.vis();
    let entities = ctx.world.live_entities();
    let panel_w = if v.portrait { vis.w - 80.0 } else { 560.0 };
    let panel = Rect::new(
        vis.x + vis.w - panel_w - 30.0 + (1.0 - amount) * 700.0,
        vis.y + 110.0,
        panel_w,
        vis.h - 220.0,
    );
    let pr = v.r(panel);
    quad4(TOP, [pr.pos(), pr.pos() + vec2(pr.w, 0.0), pr.pos() + pr.size(), pr.pos() + vec2(0.0, pr.h)], Color::hex(0x04121c).alpha(0.92));
    outline(TOP, &[pr.pos(), pr.pos() + vec2(pr.w, 0.0), pr.pos() + pr.size(), pr.pos() + vec2(0.0, pr.h)], 2.0 * v.scale, CYAN);
    let mono = Txt::new(TOPTEXT, k.mono, 17.0, CYAN);
    text(ctx, v, panel.pos() + vec2(20.0, 16.0), Txt::new(TOPTEXT, k.monob, 22.0, PAPER), "X-RAY // FOWLR WORLD");
    text(
        ctx,
        v,
        panel.pos() + vec2(20.0, 46.0),
        mono,
        &format!("{} entities  ·  click a row  ·  drag a number", entities.len()),
    );
    // Open on something, so the first look already shows live numbers.
    let mut selected = XRAY_SELECTED.with(|s| *s.borrow());
    if selected.is_none_or(|e| !ctx.world.alive(e)) {
        selected = entities.first().copied();
        XRAY_SELECTED.with(|s| *s.borrow_mut() = selected);
    }
    let mut y = panel.y + 84.0;
    let row_h = 26.0;
    let list_end = panel.y + panel.h * 0.42;
    for e in entities.iter().copied() {
        if y > list_end {
            text(ctx, v, vec2(panel.x + 20.0, y), mono, "…");
            break;
        }
        let comps = ctx.world.components(e);
        let names: Vec<&str> = comps.iter().map(|(n, _)| n.rsplit("::").next().unwrap_or(n)).collect();
        let row = Rect::new(panel.x + 10.0, y - 2.0, panel.w - 20.0, row_h);
        let hot = f.present && row.contains(f.pointer);
        if hot {
            clickable();
            if f.pressed {
                XRAY_SELECTED.with(|s| *s.borrow_mut() = Some(e));
                sfx("tick");
            }
        }
        if hot || selected == Some(e) {
            let r = v.r(row);
            quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], CYAN.alpha(if selected == Some(e) { 0.35 } else { 0.18 }));
        }
        text(ctx, v, vec2(panel.x + 20.0, y), mono.color(PAPER), &format!("{:>3}v{}", e.index, e.generation));
        text(ctx, v, vec2(panel.x + 110.0, y), mono, &names.join(" + "));
        y += row_h;
    }
    // The selected entity's components, with numbers that drag.
    let Some(e) = selected.filter(|e| ctx.world.alive(*e)) else {
        text(ctx, v, vec2(panel.x + 20.0, list_end + 30.0), mono.color(GOLD), "Select an entity to inspect it.");
        return;
    };
    let mut y = list_end + 30.0;
    let comps = ctx.world.components(e);
    let picking = XRAY_PICK.with(|p| p.borrow().clone());
    if !f.down {
        XRAY_PICK.with(|p| *p.borrow_mut() = None);
    }
    for (name, value) in comps {
        let short = name.rsplit("::").next().unwrap_or(&name).to_string();
        text(ctx, v, vec2(panel.x + 20.0, y), Txt::new(TOPTEXT, k.monob, 19.0, GOLD), &short);
        y += 28.0;
        let Value::Map(fields) = &value else { continue };
        for (field, fv) in fields {
            if y > panel.y + panel.h - 30.0 {
                break;
            }
            let shown = match fv {
                Value::Float(x) => format!("{x:.2}"),
                Value::Int(i) => format!("{i}"),
                Value::Bool(b) => format!("{b}"),
                Value::Str(s) => format!("\"{}\"", s.chars().take(22).collect::<String>()),
                Value::Map(m) => m
                    .iter()
                    .map(|(k, v)| format!("{k}:{}", v.as_f64().map_or("…".into(), |x| format!("{x:.1}"))))
                    .collect::<Vec<_>>()
                    .join(" "),
                _ => "…".into(),
            };
            text(ctx, v, vec2(panel.x + 36.0, y), mono.color(PAPER.alpha(0.8)), field);
            let vx = panel.x + 230.0;
            let row = Rect::new(vx - 6.0, y - 2.0, panel.w - 250.0, 24.0);
            let numeric = matches!(fv, Value::Float(_) | Value::Int(_) | Value::Bool(_));
            let hot = numeric && f.present && row.contains(f.pointer);
            if hot {
                clickable();
                if f.pressed {
                    match fv {
                        Value::Bool(b) => {
                            let mut nf = fields.clone();
                            if let Some(slot) = nf.iter_mut().find(|(k, _)| k == field) {
                                slot.1 = Value::Bool(!b);
                            }
                            let _ = ctx.world.set_value(e, &name, &Value::Map(nf));
                        }
                        _ => {
                            let start = fv.as_f64().unwrap_or(0.0);
                            XRAY_PICK.with(|p| *p.borrow_mut() = Some((e, name.clone(), field.clone(), start, f.pointer.x)));
                        }
                    }
                }
            }
            let dragging = picking.as_ref().is_some_and(|(pe, pn, pf, _, _)| *pe == e && *pn == name && pf == field);
            if dragging && f.down {
                let (_, _, _, start, x0) = picking.clone().unwrap();
                let delta = (f.pointer.x - x0) as f64;
                let step = if start.abs() > 50.0 { 2.0 } else { 0.01 * (start.abs().max(1.0)) };
                let mut nf = fields.clone();
                if let Some(slot) = nf.iter_mut().find(|(k, _)| k == field) {
                    slot.1 = match fv {
                        Value::Int(_) => Value::Int((start + delta * step / 4.0).round() as i128),
                        _ => Value::Float(start + delta * step),
                    };
                }
                let _ = ctx.world.set_value(e, &name, &Value::Map(nf));
            }
            if hot || dragging {
                let r = v.r(row);
                quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], RED.alpha(0.35));
            }
            text(ctx, v, vec2(vx, y), mono.color(if numeric { CYAN } else { PAPER.alpha(0.6) }), &shown);
            y += 24.0;
        }
        y += 8.0;
    }
}

fn finish(ctx: &mut Ctx) {
    let f = frame(ctx);
    let k = kit();
    let site = ctx.world.res::<Site>();
    let mut m = Material::new(k.post);
    let shake = site.shake;
    let sx = (hash(site.clock * 61.0) - 0.5) * 0.012 * shake;
    let sy = (hash(site.clock * 47.0 + 3.0) - 0.5) * 0.012 * shake;
    let vis = f.view.visible;
    let tape = rewinding().max(game::rewind_fx());
    m.params[0] = [site.clock, 0.0018 + site.aberration * 0.02 + tape * 0.01, site.flash, 0.045];
    m.params[1] = [site.xray, 0.0, sx, sy];
    m.params[2] = [vis.w / vis.h, tape, 0.0, 0.0];
    drop(site);
    ctx.draw.post_through(m, SHARDS);
    gfx::flush(ctx, &f.view, k.poly);
    let link = LINK.with(|l| l.borrow().clone());
    let sounds: Vec<&str> = SOUNDS.with(|s| s.borrow_mut().drain(..).collect());
    let hot = CLICKABLE.with(|c| *c.borrow());
    // What the music should be: 0 the site, 1 a day in the loop, 2 the skill board, 3 the finale.
    let page = ctx.world.res::<Site>().page;
    let mood = match game::phase(ctx) {
        game::FINALE => 3,
        _ if page == LOOP => 2,
        game::IDLE => 0,
        _ => 1,
    };
    web_frame(&link, &sounds, hot, mood);
}

/// Rewrites the backdrop shader with a preset and hands it back to the runtime, which
/// reloads it as it would an edited file.
pub fn shader_preset(preset: u32) -> Option<(String, String)> {
    let source = SHADER_SOURCE.with(|s| s.borrow().clone());
    if source.is_empty() {
        return None;
    }
    let (teal, hi, name) = match preset {
        1 => ("vec3<f32>(0.78, 1.0, 0.18)", "vec3<f32>(1.0, 1.0, 0.62)", "ACID"),
        2 => ("vec3<f32>(0.55, 0.32, 1.0)", "vec3<f32>(0.86, 0.75, 1.0)", "STORM"),
        3 => ("vec3<f32>(1.0, 0.72, 0.16)", "vec3<f32>(1.0, 0.93, 0.7)", "GOLD"),
        _ => ("vec3<f32>(0.21, 0.83, 0.80)", "vec3<f32>(0.62, 0.98, 0.93)", "CYAN"),
    };
    let line = format!("let teal = {teal};");
    let new = source
        .replace("let teal = vec3<f32>(0.21, 0.83, 0.80);", &line)
        .replace("let teal_hi = vec3<f32>(0.62, 0.98, 0.93);", &format!("let teal_hi = {hi};"));
    #[cfg(target_arch = "wasm32")]
    fowlr_runtime::web::put_asset("shaders/bg.wgsl", new.into_bytes());
    #[cfg(not(target_arch = "wasm32"))]
    let _ = new;
    Some((name.to_string(), line))
}

fowlr::module!(init);

// ---- The page around the canvas ----

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn put_asset(path: &str, bytes: Vec<u8>) {
        fowlr_runtime::web::put_asset(path, bytes);
    }

    #[wasm_bindgen]
    pub async fn start(canvas: web_sys::HtmlCanvasElement, max_ratio: f64) -> Result<(), JsValue> {
        std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
        let options = fowlr_runtime::web::WebOptions {
            max_pixel_ratio: max_ratio,
            ..Default::default()
        };
        fowlr_runtime::web::start(crate::fowlr_module, canvas, options)
            .await
            .map_err(|e| JsValue::from_str(&e))
    }

    #[wasm_bindgen(inline_js = "
        export function page_frame(link, sounds, hot, mood) { const h = window.__site; if (h) h.frame(link, sounds, hot, mood); }
        export function page_flag(name) { const h = window.__site; return !!(h && h.flags && h.flags[name]); }
        export function page_start() { const h = window.__site; return h && h.page != null ? h.page : -1; }
        export function page_set(p) { const h = window.__site; if (h && h.setPage) h.setPage(p); }
        export function page_touch() { const h = window.__site; return !!(h && h.touch); }
        export function page_save(s) { const h = window.__site; if (h && h.save) h.save(s); }
        export function page_load() { const h = window.__site; return (h && h.load && h.load()) || ''; }
    ")]
    extern "C" {
        pub fn page_frame(link: &str, sounds: Vec<String>, hot: bool, mood: u32);
        pub fn page_flag(name: &str) -> bool;
        pub fn page_start() -> i32;
        pub fn page_set(p: u32);
        pub fn page_touch() -> bool;
        pub fn page_save(s: &str);
        pub fn page_load() -> String;
    }
}

fn web_frame(link: &str, sounds: &[&str], hot: bool, mood: u32) {
    #[cfg(target_arch = "wasm32")]
    web::page_frame(link, sounds.iter().map(|s| s.to_string()).collect(), hot, mood);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (link, sounds, hot, mood);
}

pub fn web_flag(name: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::page_flag(name);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = name;
        false
    }
}

fn web_page() -> Option<u32> {
    #[cfg(target_arch = "wasm32")]
    {
        let p = web::page_start();
        return (0..7).contains(&p).then_some(p as u32);
    }
    #[cfg(not(target_arch = "wasm32"))]
    None
}

fn web_set_page(p: u32) {
    #[cfg(target_arch = "wasm32")]
    web::page_set(p);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = p;
}

pub fn web_touch() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::page_touch();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

pub fn web_save(s: &str) {
    #[cfg(target_arch = "wasm32")]
    web::page_save(s);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = s;
}

pub fn web_load() -> String {
    #[cfg(target_arch = "wasm32")]
    return web::page_load();
    #[cfg(not(target_arch = "wasm32"))]
    String::new()
}
