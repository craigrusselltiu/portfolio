//! The pages. Each draws itself in design units from the frame's view.

use crate::content::{self, Art};
use crate::gfx::*;
use crate::*;
use std::cell::Cell;

thread_local! {
    static WORK_CHANGED: Cell<f32> = const { Cell::new(-10.0) };
    static LAST_WORK: Cell<i32> = const { Cell::new(-1) };
    static LAST_HOVER: Cell<i32> = const { Cell::new(-1) };
    static PRESET_LINE: std::cell::RefCell<(String, String, f32)> = std::cell::RefCell::new((String::from("CYAN"), String::from("let teal = vec3<f32>(0.21, 0.83, 0.80);"), -10.0));
    static INTRO_SEEN: Cell<i32> = const { Cell::new(-1) };
    static CARD_TILT: std::cell::RefCell<[Vec2; 3]> = const { std::cell::RefCell::new([Vec2::ZERO; 3]) };
}

fn plate_colors(i: usize, seed: f32) -> (Option<Color>, Color) {
    match ((hash(i as f32 * 3.7 + seed) * 5.0) as usize).min(4) {
        0 => (Some(PAPER), INK),
        1 => (Some(INK), PAPER),
        2 => (Some(RED), PAPER),
        3 => (None, PAPER),
        _ => (Some(PAPER), RED),
    }
}

/// Ransom-note lettering: each letter its own font, plate, size and angle. Letters land one
/// after another from `start` (site seconds relative to `now`). Returns the width drawn.
#[allow(clippy::too_many_arguments)]
pub fn ransom(
    ctx: &mut Ctx,
    v: &View,
    at: Vec2,
    s: &str,
    size: f32,
    seed: f32,
    age: f32,
    layers: (Layer, Layer),
    on_land: bool,
) -> f32 {
    let k = kit();
    let fonts = [k.abril, k.anton, k.archivo, k.dm, k.dmi, k.monob, k.abril, k.anton];
    let clock = ctx.world.res::<Site>().clock;
    let mut x = 0.0;
    let mut landed = 0;
    for (i, ch) in s.chars().enumerate() {
        if ch == ' ' {
            x += size * 0.38;
            continue;
        }
        let h = hash(i as f32 * 1.91 + seed);
        let font = fonts[(h * fonts.len() as f32) as usize % fonts.len()];
        let sz = size * (0.86 + 0.34 * hash(i as f32 * 2.3 + seed + 0.5));
        let rot = (hash(i as f32 * 4.1 + seed) - 0.5) * 0.28;
        let dy = (hash(i as f32 * 5.9 + seed) - 0.5) * size * 0.16;
        let t = Txt::new(layers.1, font, sz, PAPER);
        let letter = ch.to_string();
        let box_size = text_size(ctx, v, &t, &letter);
        let appear = (age - i as f32 * 0.045) / 0.2;
        if appear > 0.0 {
            landed += 1;
        }
        let pop = if appear <= 0.0 { 0.0 } else { 1.0 + (1.0 - ease_out_back(appear)) * 1.6 };
        let center = at + vec2(x + box_size.x * 0.5 + size * 0.06, dy);
        if pop > 0.0 {
            // Each cutout is a card of its own, tilted in 3D, fluttering, and flipped as it lands.
            let flip = (1.0 - ease_out_back(appear.min(1.0))) * 2.4;
            let ph = clock * 1.3 + i as f32 * 0.9 + seed;
            let yaw = (hash(i as f32 * 6.7 + seed) - 0.5) * 0.9 + ph.sin() * 0.1;
            let pitch = (hash(i as f32 * 8.3 + seed) - 0.5) * 0.7 + (ph * 0.8).cos() * 0.08 + flip;
            let p = Persp::new(center, yaw, pitch, rot);
            let (plate, ink) = plate_colors(i, seed);
            if let Some(pc) = plate {
                let pad = vec2(size * 0.1, size * 0.04);
                let b = (box_size + pad * 2.0) * pop;
                let back = Persp { roll: rot * 0.8, ..p };
                quad4(layers.0, back.slab(v, Rect::new(-b.x * 0.5, -b.y * 0.5, b.x, b.y), size * 0.05, 0.0), pc);
            }
            pglyph(ctx, v, &p, Vec3::ZERO, &t.color(ink).scale(pop), &letter);
        }
        x += box_size.x + size * 0.16;
    }
    if on_land {
        let seen = INTRO_SEEN.with(|s| s.get());
        if landed > seen {
            INTRO_SEEN.with(|s| s.set(landed));
            if landed > 0 {
                sfx("tick");
            }
        }
    }
    x
}

/// A slanted button. Returns true when it is clicked this frame.
#[allow(clippy::too_many_arguments)]
pub fn button(ctx: &mut Ctx, f: &Frame, r: Rect, label: &str, size: f32, active: bool, link: Option<&str>, layers: (Layer, Layer)) -> bool {
    let k = kit();
    let v = &f.view;
    let hot = f.present && r.contains(f.pointer);
    let lean = r.h * 0.22;
    let jig = if hot { (f.t * 40.0).sin() * 1.5 } else { 0.0 };
    let back = if active || hot { RED } else { PAPER };
    let fore = if active || hot { PAPER } else { INK };
    // A card that tilts toward the pointer while it is over it, its shadow plate set back in depth.
    let c = r.center();
    let d = if hot { ((f.pointer - c) / (r.size() * 0.5)).clamp(Vec2::splat(-1.0), Vec2::splat(1.0)) } else { Vec2::ZERO };
    let mut p = Persp::new(c, -d.x * 0.32, d.y * 0.45, 0.0);
    p.focal = 900.0;
    let local = Rect::new(-r.w * 0.5 + jig, -r.h * 0.5, r.w, r.h);
    quad4(layers.0, p.slab(v, Rect::new(local.x + 6.0, local.y + 6.0, r.w, r.h), lean, 18.0), INK);
    quad4(layers.0, p.slab(v, local, lean, if hot { -14.0 } else { 0.0 }), back);
    let label_z = if hot { -14.0 } else { 0.0 };
    ptext(ctx, v, &p, vec3(jig, 0.0, label_z), Txt::new(layers.1, k.anton, size, fore).anchor(0.5, 0.5), label, Vec3::ZERO, 0, INK);
    if hot {
        if let Some(url) = link {
            hover_link(url);
        } else {
            clickable();
        }
        if f.pressed {
            sfx("select");
            return true;
        }
    }
    false
}

fn arrow(layer: Layer, v: &View, at: Vec2, size: f32, color: Color) {
    let p = |x: f32, y: f32| v.p(at + vec2(x, y) * size);
    quad4(layer, [p(-0.5, 0.35), p(0.25, -0.4), p(0.38, -0.27), p(-0.37, 0.48)], color);
    poly(layer, &[p(-0.05, -0.5), p(0.5, -0.5), p(0.5, 0.05)], color);
}

// ---------------------------------------------------------------- intro

pub fn intro(ctx: &mut Ctx, f: &Frame, t: f32) {
    let v = &f.view;
    let vis = v.vis();
    let k = kit();
    let center = vis.center();
    let size = if v.portrait { 120.0 } else { 104.0 };
    // The name lands letter by letter, then slides to the corner the menu keeps it in.
    let width_guess = size * 0.78 * content::NAME.len() as f32;
    let slide = ease_in_out((t - 1.7) / 0.6);
    if t < 2.4 {
        let (lines, start) = if v.portrait {
            (vec!["CRAIG", "RUSSELL", "TIU"], center - vec2(size * 2.6, size * 1.6))
        } else {
            (vec![content::NAME], center - vec2(width_guess * 0.5, size * 0.4))
        };
        let goal = lockup_at(v);
        let mut offset = 0;
        for (row, line) in lines.iter().enumerate() {
            let at0 = start + vec2(0.0, row as f32 * size * 1.25);
            let at = at0.lerp(goal + vec2(0.0, row as f32 * 60.0), slide);
            let sz = size + (lockup_size(v) - size) * slide;
            ransom(ctx, v, at, line, sz, 7.0 + offset as f32, t - 0.25 - offset as f32 * 0.045, (OVER, OVERTEXT), true);
            offset += line.len();
        }
        // The title stamp.
        if t > 1.15 {
            let s = ease_out_back((t - 1.15) / 0.25);
            let fade = 1.0 - slide;
            let at = if v.portrait { center + vec2(0.0, size * 2.6) } else { center + vec2(0.0, size * 1.15) };
            slab_turned(OVER, v.p(at), vec2(560.0, 84.0) * v.scale * s, 14.0 * v.scale, -0.06, RED.alpha(fade));
            text(
                ctx,
                v,
                at,
                Txt::new(OVERTEXT, k.abril, 58.0, PAPER).anchor(0.5, 0.5).rot(-0.06).scale(s).alpha(fade),
                content::TITLE,
            );
        }
        if (1.15..1.18).contains(&t) {
            sfx("slam");
        }
    }
    // A burst of light as the backdrop tears open.
    if t > 1.6 && t < 1.66 {
        let mut site = ctx.world.res_mut::<Site>();
        if site.flash < 0.3 {
            site.flash = 0.7;
            site.shake = 0.8;
            site.aberration = 1.0;
        }
        drop(site);
        sfx("whoosh");
    }
    if t < 0.3 {
        let a = 1.0 - t / 0.3;
        let r = v.visible;
        quad4(TOP, [r.pos(), r.pos() + vec2(r.w, 0.0), r.pos() + r.size(), r.pos() + vec2(0.0, r.h)], INK.alpha(a));
    }
    if t < 1.6 {
        let hint = Txt::new(TOPTEXT, k.mono, 16.0, PAPER.alpha(0.5)).anchor(0.5, 1.0);
        text(ctx, v, vec2(center.x, vis.y + vis.h - 40.0), hint, "CLICK TO SKIP");
    }
}

fn lockup_size(v: &View) -> f32 {
    if v.portrait { 70.0 } else { 44.0 }
}

fn lockup_at(v: &View) -> Vec2 {
    let vis = v.vis();
    if v.portrait {
        vec2(60.0, vis.y + vis.h - 330.0)
    } else {
        vec2(64.0, 1000.0)
    }
}

// ---------------------------------------------------------------- menu

struct WordLayout {
    pos: Vec2,
    size: f32,
    rot: f32,
    font: Font,
    tag: &'static str,
    /// How far the word leans into the page at rest.
    yaw: f32,
    pitch: f32,
}

fn word_layouts(v: &View, k: &Kit) -> [WordLayout; 5] {
    let tags = ["12 PUBLIC PROJECTS", "THIS PAGE RUNS ON IT", "WHO MADE THIS", "OLDER THINGS", "SAY HELLO"];
    if v.portrait {
        let vis = v.vis();
        let top = vis.y + 760.0;
        [
            WordLayout { pos: vec2(70.0, top), size: 190.0, rot: -0.12, font: k.abril, tag: tags[0], yaw: 0.5, pitch: 0.16 },
            WordLayout { pos: vec2(110.0, top + 200.0), size: 165.0, rot: -0.16, font: k.dm, tag: tags[1], yaw: -0.4, pitch: -0.14 },
            WordLayout { pos: vec2(150.0, top + 370.0), size: 145.0, rot: -0.2, font: k.abril, tag: tags[2], yaw: 0.55, pitch: 0.18 },
            WordLayout { pos: vec2(190.0, top + 520.0), size: 120.0, rot: -0.25, font: k.dmi, tag: tags[3], yaw: -0.34, pitch: -0.12 },
            WordLayout { pos: vec2(230.0, top + 650.0), size: 104.0, rot: -0.3, font: k.abril, tag: tags[4], yaw: 0.5, pitch: 0.14 },
        ]
    } else {
        [
            WordLayout { pos: vec2(70.0, 250.0), size: 215.0, rot: -0.13, font: k.abril, tag: tags[0], yaw: 0.5, pitch: 0.16 },
            WordLayout { pos: vec2(190.0, 450.0), size: 172.0, rot: -0.15, font: k.dm, tag: tags[1], yaw: -0.4, pitch: -0.14 },
            WordLayout { pos: vec2(300.0, 615.0), size: 142.0, rot: -0.17, font: k.abril, tag: tags[2], yaw: 0.55, pitch: 0.18 },
            WordLayout { pos: vec2(400.0, 752.0), size: 116.0, rot: -0.19, font: k.dmi, tag: tags[3], yaw: -0.34, pitch: -0.12 },
            WordLayout { pos: vec2(490.0, 868.0), size: 96.0, rot: -0.21, font: k.abril, tag: tags[4], yaw: 0.5, pitch: 0.14 },
        ]
    }
}

pub fn menu(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let layouts = word_layouts(v, &k);

    // Keyboard: arrows move the focus; Enter opens it.
    let (mut focus, intro) = {
        let s = ctx.world.res::<Site>();
        (s.focus, s.intro)
    };
    let ready = intro >= 2.2 && !crate::game::modal(ctx);
    if ready {
        if ctx.input.pressed(Key::Down) || ctx.input.pressed(Key::Tab) {
            focus = (focus + 1).rem_euclid(5);
            sfx("tick");
        }
        if ctx.input.pressed(Key::Up) {
            focus = (focus - 1).rem_euclid(5);
            sfx("tick");
        }
    }

    // The portrait, the emblem and their guide rings.
    let (pc, psize) = if v.portrait {
        (vec2(560.0, vis.y + 360.0), 700.0)
    } else {
        (vec2(1400.0, 490.0), 840.0)
    };
    let reveal = ease_out_cubic((e - 0.1) / 0.9);
    let (ptr_x, ptr_y) = {
        let s = ctx.world.res::<Site>();
        (s.pointer_x, s.pointer_y)
    };
    let par = (vec2(ptr_x, ptr_y) - vec2(960.0, 540.0)) * 0.012;
    let spin = f.t * 0.05;
    for (i, (r, a)) in [(psize * 0.56, 0.35), (psize * 0.43, 0.22), (psize * 0.62, 0.12)].iter().enumerate() {
        let c = v.p(pc + par * (1.0 + i as f32));
        ring(SHAPE, c, r * v.scale * reveal.max(0.01), 2.0 * v.scale, PAPER.alpha(*a), 96);
        let ang = spin * (1.0 + i as f32) + i as f32 * 2.0;
        disc(SHAPE, c + vec2(ang.cos(), ang.sin()) * r * v.scale * reveal, 6.0 * v.scale, if i == 0 { RED } else { PAPER }, 12);
    }
    let mut m = Material::new(k.portrait);
    let glitch = (1.0 - ease_out_cubic(e / 0.6)) + if (f.t * 0.7).sin() > 0.985 { 0.6 } else { 0.0 };
    m.params[0] = [f.t, reveal, glitch, 0.0];
    m.params[1] = [ptr_x / 1920.0, ptr_y / 1080.0, 1.55, 85.0];
    m.params[3] = [0.5, 0.38, 0.0, 0.0];
    m.params[2] = [0.16, 0.04, 1.0, 1.0];
    let pr = Rect::new(pc.x - psize * 0.5 - par.x * 2.0, pc.y - psize * 0.5 - par.y * 2.0, psize, psize);
    ctx.draw.image(SHAPE, k.face, v.r(pr)).material(m).z(1.0);
    // The emblem, cut off at the corner as a crest.
    let mark_at = if v.portrait { vec2(900.0, vis.y + 120.0) } else { vec2(1750.0, 150.0) };
    let ms = if v.portrait { 300.0 } else { 380.0 };
    let wob = (f.t * 0.8).sin() * 0.03;
    ctx.draw
        .image(SHAPE, k.mark, v.r(Rect::new(mark_at.x - par.x * 3.0, mark_at.y - par.y * 3.0, ms * reveal, ms * reveal)))
        .anchor(0.5, 0.5)
        .rot(0.16 + wob)
        .tint(PAPER.alpha(0.95))
        .z(2.0);
    if !v.portrait {
        text(
            ctx,
            v,
            vec2(1885.0, 690.0),
            Txt::new(TEXT, k.abril, 40.0, PAPER.alpha(0.9 * reveal)).anchor(0.5, 0.5).rot(-std::f32::consts::FRAC_PI_2),
            "PORTFOLIO  MMXXVI",
        );
    }

    // The words.
    let mut words: Vec<(Entity, Word)> = ctx
        .world
        .query::<&Word>()
        .iter()
        .map(|(e, w)| (e, w.clone()))
        .collect();
    words.sort_by_key(|(_, w)| w.index);
    let mut hovered = -1;
    let mut boxes = Vec::new();
    // Each word is a card in 3D: it leans back into the page, flips in edge-on, swings round
    // to face you when chosen, and the whole stack tilts toward the pointer.
    let tilt_ptr = vec2(ptr_x, ptr_y);
    let persp_of = |w: &Word, l: &WordLayout, rot: f32, t: f32| -> Persp {
        let i = w.index as f32;
        let enter = ease_out_expo((e - 0.15 - i * 0.07) / 0.5);
        let fly = (1.0 - enter) * 1400.0;
        let sway = vec2(0.0, (t * 1.1 + i * 1.7).sin() * 5.0 * (1.0 - w.hover));
        let at = l.pos + rotate(vec2(fly, 0.0), rot) + sway;
        let rest = l.yaw + (t * 0.7 + i * 2.1).sin() * 0.05;
        let yaw = rest * (1.0 - w.hover) + w.pop * 0.35 + (1.0 - enter) * 1.25;
        let pitch = l.pitch * (1.0 - w.hover) + (t * 0.9 + i).cos() * 0.03;
        Persp::new(at, yaw, pitch, rot).toward(tilt_ptr, vec2(960.0, 540.0), 960.0, 0.22)
    };
    for (_, w) in &words {
        let l = &layouts[w.index as usize];
        let size = l.size * w.scale.max(0.1);
        let t = Txt::new(TEXT, l.font, size, PAPER);
        let sz = text_size(ctx, v, &t, &w.label);
        let rot = l.rot + w.tilt;
        let p = persp_of(w, l, rot, f.t);
        let inside = f.present && ready && p.hit(Rect::new(-20.0, -sz.y * 0.42, sz.x + 40.0, sz.y * 0.84), f.pointer);
        if inside {
            hovered = w.index as i32;
        }
        boxes.push((sz, rot, size));
    }
    if hovered >= 0 {
        focus = hovered;
        // With the x-ray open, the inspector follows the word under the pointer.
        if ctx.world.res::<Site>().xray_on {
            if let Some((ent, _)) = words.iter().find(|(_, w)| w.index as i32 == hovered) {
                crate::XRAY_SELECTED.with(|s| *s.borrow_mut() = Some(*ent));
            }
        }
    }
    let last = LAST_HOVER.with(|h| h.get());
    if focus != last {
        LAST_HOVER.with(|h| h.set(focus));
        if focus >= 0 {
            sfx("tick");
        }
    }
    let mut clicked = None;
    for (idx, (ent, w)) in words.iter().enumerate() {
        let l = &layouts[w.index as usize];
        let (sz, rot, size) = boxes[idx];
        let on = focus == w.index as i32;
        // Springs live on the entity, so the x-ray shows them moving.
        let (mut hover, mut pop, mut pop_v) = (w.hover, w.pop, w.pop_v);
        hover = approach(hover, if on { 1.0 } else { 0.0 }, 14.0, f.dt);
        if on && w.hover < 0.05 {
            pop_v += 9.0;
        }
        (pop, pop_v) = spring(pop, pop_v, 0.0, 260.0, 14.0, f.dt);
        if let Some(mut wm) = ctx.world.get_mut::<Word>(*ent) {
            wm.hover = hover;
            wm.pop = pop;
            wm.pop_v = pop_v;
        }
        // Entrance: each word whips in from the right, edge-on, one after another.
        let enter = ease_out_expo((e - 0.15 - w.index as f32 * 0.07) / 0.5);
        if enter <= 0.0 {
            continue;
        }
        let mut live = w.clone();
        (live.hover, live.pop) = (hover, pop);
        let p = persp_of(&live, l, rot, f.t);
        let pos = p.at;
        let scale = 1.0 + hover * 0.1 + pop * 0.08;
        let dir = rotate(vec2(1.0, 0.0), rot);
        // The red slash behind the chosen word, with a black wedge for weight, on its plane.
        if hover > 0.01 {
            let cx = sz.x * 0.5 * scale;
            let grow = ease_out_back(hover);
            let (sw, sh) = (sz.x * 1.18 * grow + 60.0, size * 0.72 * scale);
            quad4(SHAPE, p.slab(v, Rect::new(cx - sw * 0.5, size * 0.06 - sh * 0.5, sw, sh), size * 0.18, 30.0), RED);
            let wedge = [
                vec3(cx - sz.x * 0.75 * grow, size * 0.5, 40.0),
                vec3(cx + sz.x * 0.62 * grow, size * 0.32, 40.0),
                vec3(cx + sz.x * 0.7 * grow, size * 0.52, 40.0),
            ];
            poly(SHAPE, &wedge.map(|q| v.p(p.project3(q))), INK);
            // The tag beneath it.
            let tag_at = vec2(sz.x * 0.62 * scale, size * 0.86);
            let tt = Txt::new(OVERTEXT, k.anton, if v.portrait { 40.0 } else { 30.0 }, PAPER).anchor(0.5, 0.5).scale(grow);
            let tsz = text_size(ctx, v, &tt, l.tag) * grow;
            quad4(OVER, p.slab(v, Rect::new(tag_at.x - tsz.x * 0.5 - 18.0, tag_at.y - tsz.y * 0.5 - 5.0, tsz.x + 36.0, tsz.y + 10.0), 8.0, -10.0), INK);
            ptext(ctx, v, &p, tag_at.extend(-10.0), tt, l.tag, Vec3::ZERO, 0, INK);
        }
        let color = PAPER.lerp(INK, hover);
        // Solid block letters: an extruded body, then the face, letter by letter so it ripples.
        let base = Txt::new(TEXT, l.font, size, color);
        let (ls, _) = letters(ctx, v, &base, &w.label);
        let deep = if hover > 0.5 { DEEP } else { Color::hex(0x2a2a33) };
        let depth = vec3(size * 0.012, size * 0.016, size * 0.05);
        let steps = 7;
        for (i, (letter, x, _)) in ls.iter().enumerate() {
            let wave = (pop * 3.0 - i as f32 * 0.25).sin().max(0.0) * pop.abs().min(1.0);
            let c = vec3(x * scale, -wave * size * 0.12, -wave * size * 0.4);
            let face = base.scale(scale * (1.0 + wave * 0.12)).z(2.0);
            for s in (1..=steps).rev() {
                let shade = deep.lerp(INK, 0.6 * s as f32 / steps as f32).alpha(deep.a);
                pglyph(ctx, v, &p, c + depth * s as f32, &face.color(shade).z(-1.0), letter);
            }
            pglyph(ctx, v, &p, c, &face, letter);
        }
        if on && ready {
            clickable();
            let activate = (f.pressed && hovered == w.index as i32) || ctx.input.pressed(Key::Enter) || ctx.input.pressed(Key::Space);
            if activate {
                clicked = Some((w.index + 1, if hovered >= 0 { f.pointer } else { pos + dir * sz.x * 0.5 }));
            }
        }
        let _ = ent;
    }

    // The bloom follows the chosen word.
    {
        let mut s = ctx.world.res_mut::<Site>();
        s.focus = focus;
        s.hover = hovered;
        let (target, r) = if focus >= 0 {
            let l = &layouts[focus as usize];
            let (sz, rot, _) = boxes.get(focus as usize).copied().unwrap_or((Vec2::ZERO, 0.0, 0.0));
            (l.pos + rotate(vec2(sz.x * 0.5, 0.0), rot), if v.portrait { 300.0 } else { 330.0 })
        } else if v.portrait {
            (vec2(420.0, vis.y + 1100.0), 330.0)
        } else {
            (vec2(560.0, 520.0), 300.0)
        };
        s.bloom_x = approach(s.bloom_x, target.x, 9.0, f.dt);
        s.bloom_y = approach(s.bloom_y, target.y, 9.0, f.dt);
        let grow = if intro < 1.6 { 0.0 } else { ease_out_expo((intro - 1.6) / 0.8) };
        s.bloom_r = approach(s.bloom_r, r * grow, 6.0, f.dt);
        s.bloom_s = 1.0;
    }

    // The name in the corner.
    if intro >= 2.4 {
        let at = lockup_at(v);
        if v.portrait {
            let mut off = 0;
            for (row, line) in ["CRAIG", "RUSSELL", "TIU"].iter().enumerate() {
                ransom(ctx, v, at + vec2(0.0, row as f32 * 60.0), line, lockup_size(v), 7.0 + off as f32, 99.0, (SHAPE, TEXT), false);
                off += line.len();
            }
        } else {
            ransom(ctx, v, at, content::NAME, lockup_size(v), 7.0, 99.0, (SHAPE, TEXT), false);
        }
        let tag = format!("{}  //  {}", content::TITLE, content::PLACE);
        let ty = if v.portrait { at.y + 200.0 } else { at.y + 52.0 };
        let tt = Txt::new(TEXT, k.monob, if v.portrait { 26.0 } else { 17.0 }, CYAN);
        text(ctx, v, vec2(at.x + 6.0, ty), tt, &tag);
    }

    // Counters, like a status screen.
    if !v.portrait {
        let count = ease_out_cubic((e - 0.5) / 1.2);
        for (i, (label, value)) in [("PROJECTS", format!("{}", (34.0 * count) as u32)), ("FIRST GAME", format!("AGE {}", (12.0 * count) as u32))].iter().enumerate() {
            let enter = ease_out_expo((e - 0.3 - i as f32 * 0.1) / 0.5);
            let r = Rect::new(1290.0 + i as f32 * 60.0 + (1.0 - enter) * 700.0, 925.0 + i as f32 * 74.0, 560.0 - i as f32 * 40.0, 62.0);
            // Status plates on a plane that recedes to the right, like a stats screen.
            let p = Persp::new(vec2(r.x, r.y + r.h * 0.5), 0.36 + (1.0 - enter) * 1.2, -0.12, 0.0).toward(vec2(ptr_x, ptr_y), vec2(960.0, 540.0), 960.0, 0.1);
            quad4(SHAPE, p.slab(v, Rect::new(-14.0, -r.h * 0.5 + 8.0, r.w, r.h), 16.0, 24.0), INK);
            quad4(SHAPE, p.slab(v, Rect::new(0.0, -r.h * 0.5, r.w, r.h), 16.0, 0.0), PAPER);
            ptext(ctx, v, &p, vec3(30.0, 0.0, 0.0), Txt::new(TEXT, k.anton, 22.0, INK).anchor(0.0, 0.5), label, Vec3::ZERO, 0, INK);
            ptext(ctx, v, &p, vec3(250.0, 0.0, 0.0), Txt::new(TEXT, k.abril, 40.0, INK).anchor(0.0, 0.5), value, Vec3::ZERO, 0, INK);
        }
    }
    // Key hints.
    let hints: &[(&str, &str)] = if v.portrait {
        &[]
    } else {
        &[("CLICK", "SELECT"), ("X", "X-RAY"), ("R", "REWIND")]
    };
    let mut hx = 64.0;
    let hy = if v.portrait { vis.y + 60.0 } else { 52.0 };
    let hs = if v.portrait { 26.0 } else { 17.0 };
    for (key, what) in hints {
        let kt = Txt::new(TEXT, k.monob, hs, INK).anchor(0.5, 0.5);
        let ks = text_size(ctx, v, &kt, key);
        disc(SHAPE, v.p(vec2(hx + ks.x * 0.5 + 10.0, hy)), (ks.x * 0.5 + 14.0) * v.scale, PAPER, 24);
        text(ctx, v, vec2(hx + ks.x * 0.5 + 10.0, hy), kt, key);
        let wt = Txt::new(TEXT, k.anton, hs * 1.3, PAPER).anchor(0.0, 0.5);
        let w = text(ctx, v, vec2(hx + ks.x + 34.0, hy), wt, what);
        hx += ks.x + w.x + 70.0;
    }

    if let Some((page, at)) = clicked {
        throw_sparks(ctx, at, 18, true);
        go(ctx, page, at);
    }
}

// ---------------------------------------------------------------- works

pub fn header(ctx: &mut Ctx, f: &Frame, title: &str, sub: &str) -> f32 {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let enter = ease_out_expo((e - 0.2) / 0.5);
    let (at, size) = if v.portrait { (vec2(50.0, vis.y + 250.0), 150.0) } else { (vec2(64.0, 120.0), 140.0) };
    let scroll = if v.portrait { ctx.world.res::<Site>().scroll } else { 0.0 };
    let at = at + vec2((1.0 - enter) * -600.0, -scroll);
    // The title swings in edge-on and settles leaning back into the page, a solid red-backed
    // block that turns a little toward the pointer.
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    let yaw = 0.38 + (1.0 - enter) * 1.3 + (f.t * 0.6).sin() * 0.04;
    let p = Persp::new(at, yaw, 0.1, -0.05).toward(ptr, vec2(960.0, 540.0), 960.0, 0.14);
    let t = Txt::new(TEXT, k.abril, size, PAPER).anchor(0.0, 0.5).shear(-0.12);
    ptext(ctx, v, &p, Vec3::ZERO, t, title, vec3(size * 0.01, size * 0.012, size * 0.045), 8, RED);
    let st = Txt::new(TEXT, k.monob, if v.portrait { 26.0 } else { 18.0 }, CYAN).anchor(0.0, 0.5);
    ptext(ctx, v, &p, vec3(12.0, size * 0.6, 0.0), st, sub, Vec3::ZERO, 0, INK);
    if v.portrait { vis.y + 380.0 } else { 0.0 }
}

pub fn works(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let projects = content::PROJECTS;
    let n = projects.len() as i32;
    let top = header(ctx, f, "WORKS", "PUBLIC  //  SHIPPED  //  HOVER ONE");
    let (mut work, scroll) = {
        let s = ctx.world.res::<Site>();
        (s.work.clamp(0, n - 1), s.scroll)
    };
    let keys = !crate::game::modal(ctx);
    if keys && ctx.input.pressed(Key::Down) {
        work = (work + 1).min(n - 1);
        sfx("tick");
    }
    if keys && ctx.input.pressed(Key::Up) {
        work = (work - 1).max(0);
        sfx("tick");
    }
    // The list.
    let (x0, y0, row_h, row_w) = if v.portrait {
        (40.0, top + 20.0 - scroll, 86.0, 1000.0)
    } else {
        (56.0, 260.0, 60.0, 660.0)
    };
    let mut over = None;
    // The list is one plane leaning back to the right; the chosen row lifts off it toward you.
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    let lp = if v.portrait {
        Persp::new(vec2(x0, y0), 0.1, 0.0, 0.0)
    } else {
        Persp::new(vec2(x0, y0), 0.3 + (f.t * 0.5).sin() * 0.02, -0.05, 0.0).toward(ptr, vec2(960.0, 540.0), 960.0, 0.08)
    };
    for (i, p) in projects.iter().enumerate() {
        let enter = ease_out_expo((e - 0.15 - i as f32 * 0.035) / 0.45);
        let sel = i as i32 == work;
        let drift = if v.portrait { 0.0 } else { i as f32 * 7.0 };
        let r = Rect::new(drift + (1.0 - enter) * -800.0, i as f32 * row_h, row_w, row_h - 10.0);
        let hot = f.present && lp.hit(r, f.pointer);
        if hot {
            over = Some(i as i32);
            clickable();
        }
        let push = if sel { 34.0 } else { 0.0 };
        let z = if sel { -60.0 } else if hot { -20.0 } else { 0.0 };
        let rr = Rect::new(r.x + push, r.y, r.w, r.h);
        if sel {
            quad4(SHAPE, lp.slab(v, Rect::new(rr.x + 10.0, rr.y + 7.0, rr.w + 40.0, rr.h), 14.0, z + 30.0), RED);
            quad4(SHAPE, lp.slab(v, Rect::new(rr.x, rr.y, rr.w + 40.0, rr.h), 14.0, z), PAPER);
            let tip = [vec3(rr.x - 34.0, rr.y + rr.h * 0.5, z), vec3(rr.x - 6.0, rr.y + 4.0, z), vec3(rr.x - 6.0, rr.y + rr.h - 4.0, z)];
            poly(SHAPE, &tip.map(|q| v.p(lp.project3(q))), RED);
        } else {
            quad4(SHAPE, lp.slab(v, rr, 14.0, z), INK.alpha(0.78));
        }
        let fs = if v.portrait { 42.0 } else { 30.0 };
        let fg = if sel { INK } else if hot { RED } else { PAPER };
        let cy = rr.y + rr.h * 0.5;
        ptext(ctx, v, &lp, vec3(rr.x + 24.0, cy, z), Txt::new(TEXT, k.abril, fs, if sel { RED } else { RED.alpha(0.9) }).anchor(0.0, 0.5), &format!("{:02}", i + 1), Vec3::ZERO, 0, INK);
        ptext(ctx, v, &lp, vec3(rr.x + 24.0 + fs * 1.7, rr.y + rr.h * 0.52, z), Txt::new(TEXT, k.anton, fs, fg).anchor(0.0, 0.5), p.name, Vec3::ZERO, 0, INK);
        let kx = rr.x + rr.w + if sel { 20.0 } else { -16.0 };
        ptext(ctx, v, &lp, vec3(kx, cy, z), Txt::new(TEXT, k.mono, fs * 0.45, if sel { INK } else { PAPER.alpha(0.55) }).anchor(1.0, 0.5), p.kind, Vec3::ZERO, 0, INK);
    }
    let mut jump = false;
    if let Some(i) = over {
        if i != work && (!v.portrait || f.pressed) {
            work = i;
            jump = v.portrait;
            sfx("tick");
        }
    }
    let changed_at = if LAST_WORK.with(|l| l.get()) != work {
        LAST_WORK.with(|l| l.set(work));
        WORK_CHANGED.with(|c| c.set(f.t));
        f.t
    } else {
        WORK_CHANGED.with(|c| c.get())
    };
    let p = &projects[work as usize];
    let ce = f.t - changed_at;
    // The detail card.
    let (dx, dy, dw) = if v.portrait {
        (40.0, y0 + n as f32 * row_h + 60.0, 1000.0)
    } else {
        (830.0, 150.0, 1030.0)
    };
    let art_h = if v.portrait { 560.0 } else { 470.0 };
    let slide = ease_out_back(ce / 0.4) * ease_out_expo((e - 0.3) / 0.5);
    let art = Rect::new(dx + (1.0 - slide) * 300.0, dy, dw, art_h);
    draw_art(ctx, f, p.art, art, ce, slide);
    let mut y = dy + art_h + 34.0;
    let nt = Txt::new(TEXT, k.abril, if v.portrait { 92.0 } else { 74.0 }, PAPER).shear(-0.1);
    let nsz = text_size(ctx, v, &nt, p.name);
    let fit = (dw / nsz.x).min(1.0);
    let nt = nt.scale(fit);
    let name_at = vec2(dx + (1.0 - slide) * 120.0, y);
    // The name swings round like a turned card each time the project changes.
    let swing = (1.0 - ease_out_back((ce / 0.45).min(1.0))) * 1.4;
    let np = Persp::new(name_at + vec2(0.0, nsz.y * fit * 0.5), 0.22 + swing + (f.t * 0.8).sin() * 0.03, 0.06, -0.02);
    ptext(ctx, v, &np, Vec3::ZERO, nt.anchor(0.0, 0.5), p.name, vec3(0.8, 1.0, 3.5), 7, RED);
    y += nsz.y * fit + 4.0;
    let tagt = Txt::new(TEXT, k.dmi, if v.portrait { 40.0 } else { 31.0 }, CYAN);
    text(ctx, v, vec2(dx + 4.0, y), tagt, p.tag);
    y += if v.portrait { 64.0 } else { 50.0 };
    let body = Txt::new(TEXT, k.body, if v.portrait { 32.0 } else { 23.0 }, PAPER.alpha(0.92));
    let bsz = paragraph(ctx, v, vec2(dx + 4.0, y), dw - 20.0, body, p.blurb, 1.32);
    y += bsz.y + 26.0;
    // Stack chips, then the links.
    let mut cx = dx + 4.0;
    let ct = Txt::new(TEXT, k.monob, if v.portrait { 22.0 } else { 15.0 }, PAPER).anchor(0.5, 0.5);
    let chip_h = if v.portrait { 44.0 } else { 32.0 };
    for s in p.stack {
        let w = text_size(ctx, v, &ct, s).x + 28.0;
        slab(SHAPE, v.r(Rect::new(cx, y, w, chip_h)), 6.0, INK);
        outline(SHAPE, &slab_points(v, Rect::new(cx, y, w, chip_h), 6.0), 1.5 * v.scale, CYAN.alpha(0.6));
        text(ctx, v, vec2(cx + w * 0.5, y + chip_h * 0.5), ct, s);
        cx += w + 12.0;
    }
    let by = if v.portrait { y + chip_h + 30.0 } else { y - 6.0 };
    let bw = if v.portrait { 300.0 } else { 170.0 };
    let bh = if v.portrait { 76.0 } else { 46.0 };
    let bx = if v.portrait { dx } else { dx + dw - bw * 2.0 - 30.0 };
    let bs = if v.portrait { 36.0 } else { 26.0 };
    if button(ctx, f, Rect::new(bx, by, bw, bh), "SOURCE", bs, false, Some(p.repo), (SHAPE, TEXT)) {
        throw_sparks(ctx, f.pointer, 10, true);
    }
    arrow(OVER, v, vec2(bx + bw - 26.0, by + bh * 0.5), bh * 0.32, RED);
    if let Some(live) = p.live {
        if button(ctx, f, Rect::new(bx + bw + 24.0, by, bw, bh), "LIVE", bs, true, Some(live), (SHAPE, TEXT)) {
            throw_sparks(ctx, f.pointer, 10, true);
        }
        arrow(OVER, v, vec2(bx + bw * 2.0 - 2.0, by + bh * 0.5), bh * 0.32, PAPER);
    }
    if keys && ctx.input.pressed(Key::Enter) && rewinding() < 0.5 {
        hover_link(p.repo);
    }
    // Portrait pages scroll.
    if v.portrait {
        let content_h = by + bh + 120.0 + scroll - vis.y;
        scroll_page(ctx, f, content_h - vis.h);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.work = work;
    // On a phone the card sits below the list, so a tap scrolls down to it.
    if jump {
        s.scroll_to = (dy + scroll - vis.y - 140.0).max(0.0);
    }
    s.bloom_x = approach(s.bloom_x, art.x + art.w * 0.7, 6.0, f.dt);
    s.bloom_y = approach(s.bloom_y, art.y + art.h * 0.5, 6.0, f.dt);
    s.bloom_r = approach(s.bloom_r, 380.0, 4.0, f.dt);
}

fn slab_points(v: &View, r: Rect, lean: f32) -> [Vec2; 4] {
    let r = v.r(r);
    let lean = lean * v.scale;
    [
        vec2(r.x + lean, r.y),
        vec2(r.x + r.w + lean, r.y),
        vec2(r.x + r.w - lean, r.y + r.h),
        vec2(r.x - lean, r.y + r.h),
    ]
}

pub fn scroll_page(ctx: &mut Ctx, f: &Frame, max: f32) {
    let wheel = ctx.input.scroll;
    let mut s = ctx.world.res_mut::<Site>();
    let mut to = s.scroll_to - wheel * 120.0 - f.touch_scroll;
    to = to.clamp(0.0, max.max(0.0));
    s.scroll_to = to;
    if f.touch_scroll != 0.0 {
        s.scroll = to;
    }
}

fn draw_art(ctx: &mut Ctx, f: &Frame, art: Art, r: Rect, ce: f32, slide: f32) {
    let v = &f.view;
    let k = kit();
    let c = r.center();
    let flash = 1.0 - ease_out_cubic(ce / 0.25);
    // A red burst behind everything, offset for depth.
    burst(SHAPE, v.p(c + vec2(40.0, 10.0)), r.h * 0.38 * slide, r.h * 0.62 * slide, 14, 3.0 + ce.floor(), f.t * 0.05, RED);
    match art {
        Art::Shot(path) => {
            let img = k.images.get(path).copied().unwrap_or(Image::NONE);
            let isz = ctx.host.image_size(img);
            let aspect = if isz.y > 0.0 { isz.x / isz.y } else { 16.0 / 9.0 };
            let h = r.h * 0.86;
            let w = (h * aspect).min(r.w * 0.94);
            let h = w / aspect;
            let ir = Rect::new(c.x - w * 0.5, c.y - h * 0.5, w, h);
            let rot = -0.035;
            slab_turned(SHAPE, v.p(ir.center() + vec2(18.0, 18.0)), (ir.size() + vec2(20.0, 20.0)) * v.scale, 0.0, rot, INK);
            slab_turned(SHAPE, v.p(ir.center()), (ir.size() + vec2(20.0, 20.0)) * v.scale, 0.0, rot, PAPER);
            ctx.draw.image(SHAPE, img, v.r(Rect::new(ir.center().x, ir.center().y, w, h))).anchor(0.5, 0.5).rot(rot).z(1.0);
        }
        Art::Logo(path) => {
            let img = k.images.get(path).copied().unwrap_or(Image::NONE);
            let isz = ctx.host.image_size(img);
            let aspect = if isz.y > 0.0 { isz.x / isz.y } else { 4.0 };
            slab_turned(SHAPE, v.p(c), vec2(r.w * 0.84, r.h * 0.5) * v.scale, 30.0 * v.scale, -0.05, INK);
            let w = (r.w * 0.7).min(r.h * 0.4 * aspect);
            ctx.draw.image(SHAPE, img, v.r(Rect::new(c.x, c.y, w, w / aspect))).anchor(0.5, 0.5).rot(-0.05).z(1.0);
        }
        Art::Panda => {
            slab_turned(SHAPE, v.p(c), vec2(r.w * 0.9, r.h * 0.74) * v.scale, 40.0 * v.scale, -0.04, PAPER);
            let frame = ((f.t * 12.0) as u32) % 8;
            let cell = 192.0;
            let size = r.h * 0.62;
            ctx.draw
                .image(SHAPE, k.panda_run, v.r(Rect::new(c.x + r.w * 0.16, c.y + 6.0, size, size)))
                .src(Rect::new(frame as f32 * cell, 0.0, cell, cell))
                .anchor(0.5, 0.5)
                .sampling(Sampling::Nearest)
                .z(1.0);
            let iframe = ((f.t * 2.0) as u32) % 8;
            ctx.draw
                .image(SHAPE, k.panda_idle, v.r(Rect::new(c.x + r.w * 0.38, c.y + 40.0, size * 0.55, size * 0.55)))
                .src(Rect::new(iframe as f32 * cell, 0.0, cell, cell))
                .anchor(0.5, 0.5)
                .sampling(Sampling::Nearest)
                .z(1.0);
            let rs = ctx.host.image_size(k.panda_ref);
            let rh = r.h * 0.6;
            let rw = if rs.y > 0.0 { rh * rs.x / rs.y } else { rh * 0.75 };
            ctx.draw
                .image(SHAPE, k.panda_ref, v.r(Rect::new(c.x - r.w * 0.24, c.y, rw, rh)))
                .anchor(0.5, 0.5)
                .rot(-0.06)
                .z(1.0);
            let lt = Txt::new(TEXT, k.marker, 30.0, INK).anchor(0.5, 0.5).rot(-0.08);
            text(ctx, v, vec2(c.x - r.w * 0.24, c.y + r.h * 0.4), lt, "the drawing");
            text(ctx, v, vec2(c.x + r.w * 0.22, c.y + r.h * 0.4), lt, "what came out");
            arrow(OVER, v, vec2(c.x - r.w * 0.02, c.y), 60.0, RED);
        }
        Art::Glyph(g) => {
            let t = Txt::new(TEXT, k.abril, r.h * 0.78, INK).anchor(0.5, 0.5).rot(-0.08).shear(-0.15);
            text(ctx, v, c + vec2(14.0, 14.0), t.color(PAPER).z(-1.0), g);
            text(ctx, v, c, t, g);
        }
    }
    if flash > 0.0 {
        slab_turned(OVER, v.p(c), vec2(r.w, r.h) * v.scale, 40.0 * v.scale, -0.05, PAPER.alpha(flash * 0.8));
    }
}

// ---------------------------------------------------------------- engine

pub fn engine(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let scroll = ctx.world.res::<Site>().scroll;
    let top = header(ctx, f, "FOWLR", "THE ENGINE UNDER THIS PAGE");
    let (lx, ly, lw) = if v.portrait { (50.0, top + 10.0 - scroll, 980.0) } else { (64.0, 250.0, 820.0) };
    let enter = ease_out_expo((e - 0.25) / 0.5);
    let ms = if v.portrait { 220.0 } else { 150.0 };
    let mark_at = if v.portrait { vec2(880.0, vis.y + 120.0) } else { vec2(700.0, 100.0) };
    ctx.draw
        .image(TEXT, k.mark, v.r(Rect::new(mark_at.x, mark_at.y, ms * enter, ms * enter)))
        .anchor(0.5, 0.5)
        .rot(0.1 + (f.t * 1.3).sin() * 0.05)
        .tint(RED);
    let body = Txt::new(TEXT, k.body, if v.portrait { 33.0 } else { 25.0 }, PAPER.alpha(0.94));
    let intro_text = "Nothing on this page is HTML. Every pixel is drawn by Fowlr, the Rust game engine I am building, compiled to WebAssembly and drawing through WebGPU. The page is a Fowlr game: plain Rust systems over an ECS world, the same world its desktop editor inspects and hot-reloads.";
    let h = paragraph(ctx, v, vec2(lx + (1.0 - enter) * -300.0, ly), lw, body, intro_text, 1.36);
    let mut y = ly + h.y + 30.0;
    let facts = [
        ("LIVE RELOAD", "Edit code, data, shaders or images while the game runs. A failed build keeps the last good code."),
        ("ONE EDITOR", "Assets, previews and the live game in one desktop window."),
        ("AGENT FIT", "A small, stable API, measured on agent task suites against Bevy."),
        ("PROVEN", "World storage and reload checked with Miri, Kani and protocol models."),
    ];
    for (i, (head, line)) in facts.iter().enumerate() {
        let fe = ease_out_expo((e - 0.4 - i as f32 * 0.08) / 0.5);
        let x = lx + (1.0 - fe) * -400.0;
        burst(SHAPE, v.p(vec2(x + 14.0, y + 18.0)), 7.0 * v.scale, 16.0 * v.scale, 5, i as f32, f.t, RED);
        let ht = Txt::new(TEXT, k.anton, if v.portrait { 36.0 } else { 28.0 }, PAPER);
        text(ctx, v, vec2(x + 40.0, y), ht, head);
        let lt = Txt::new(TEXT, k.body, if v.portrait { 28.0 } else { 21.0 }, PAPER.alpha(0.75));
        let lh = paragraph(ctx, v, vec2(x + 40.0, y + if v.portrait { 44.0 } else { 36.0 }), lw - 40.0, lt, line, 1.25);
        y += lh.y + if v.portrait { 70.0 } else { 54.0 };
    }
    let status = Txt::new(TEXT, k.monob, if v.portrait { 22.0 } else { 16.0 }, GOLD);
    text(ctx, v, vec2(lx, y + 4.0), status, "IN DEVELOPMENT  //  NOT PUBLIC YET");
    y += 60.0;

    // The demos.
    let (cx, mut cy, cw) = if v.portrait { (50.0, y + 20.0, 980.0) } else { (950.0, 230.0, 900.0) };
    let card_h = if v.portrait { 330.0 } else { 214.0 };
    let (xray_on, preset) = {
        let s = ctx.world.res::<Site>();
        (s.xray_on, s.preset)
    };
    let cards = [
        ("X-RAY", "See the world the page is made of: every entity and component, live. Select one and drag its numbers."),
        ("REWIND", "Fowlr snapshots the whole world every frame. Hold to play this page backwards, clicks and all."),
        ("LIVE SHADER", "Pick a palette. The page rewrites the backdrop's WGSL and the runtime hot-reloads it, as it does a file you save."),
    ];
    for (i, (title, desc)) in cards.iter().enumerate() {
        let ce = ease_out_back((e - 0.35 - i as f32 * 0.1) / 0.45);
        if ce <= 0.0 {
            cy += card_h + 24.0;
            continue;
        }
        // Each card is a panel in 3D: it swings in, leans back, and turns toward the pointer
        // while it is over it. Its controls ride on the plane.
        let r0 = Rect::new(cx + (1.0 - ce) * 500.0, cy, cw, card_h);
        let hot_card = f.present && r0.contains(f.pointer);
        let lean_in = CARD_TILT.with(|t| {
            let mut t = t.borrow_mut();
            let goal = if hot_card { ((f.pointer - r0.center()) / (r0.size() * 0.5)).clamp(Vec2::splat(-1.0), Vec2::splat(1.0)) } else { Vec2::ZERO };
            t[i] = t[i] + (goal - t[i]) * (1.0 - (-10.0 * f.dt).exp());
            t[i]
        });
        let mut p = Persp::new(r0.center(), if v.portrait { 0.06 } else { 0.14 } + (1.0 - ce) * 0.9 - lean_in.x * 0.12, 0.03 + lean_in.y * 0.1, 0.0);
        p.focal = 1800.0;
        let r = Rect::new(-cw * 0.5, -card_h * 0.5, cw, card_h);
        let on = |q: Vec2| p.project(q);
        quad4(SHAPE, p.slab(v, Rect::new(r.x + 16.0, r.y + 14.0, r.w, r.h), 24.0, 30.0), RED);
        let face = p.slab(v, r, 24.0, 0.0);
        quad4(SHAPE, face, INK.alpha(0.94));
        outline(SHAPE, &face, 2.0 * v.scale, PAPER.alpha(0.9));
        let num = Txt::new(TEXT, k.abril, if v.portrait { 90.0 } else { 74.0 }, RED.alpha(0.9)).anchor(1.0, 0.0);
        ptext(ctx, v, &p, vec3(r.x + r.w - 30.0, r.y + 8.0, -6.0), num, &format!("0{}", i + 1), vec3(0.8, 1.0, 3.0), 5, DEEP);
        let tt = Txt::new(TEXT, k.anton, if v.portrait { 54.0 } else { 44.0 }, PAPER);
        ptext(ctx, v, &p, vec3(r.x + 40.0, r.y + 22.0, 0.0), tt, title, Vec3::ZERO, 0, INK);
        let dt = Txt::new(TEXT, k.body, if v.portrait { 28.0 } else { 21.0 }, PAPER.alpha(0.82));
        pparagraph(ctx, v, &p, vec3(r.x + 40.0, r.y + if v.portrait { 100.0 } else { 82.0 }, 0.0), r.w - 190.0, dt, desc, 1.25);
        let bh = if v.portrait { 70.0 } else { 46.0 };
        // Controls are laid out flat from where the card's corner lands.
        let corner = on(vec2(-cw * 0.5, -card_h * 0.5));
        let r = Rect::new(corner.x, corner.y, cw, card_h);
        let by = r.y + r.h - bh - 22.0;
        let bs = if v.portrait { 32.0 } else { 24.0 };
        match i {
            0 => {
                let label = if xray_on { "X-RAY ON  [X]" } else { "TURN ON  [X]" };
                if button(ctx, f, Rect::new(r.x + 40.0, by, if v.portrait { 380.0 } else { 260.0 }, bh), label, bs, xray_on, None, (SHAPE, TEXT)) {
                    let mut s = ctx.world.res_mut::<Site>();
                    s.xray_on = !s.xray_on;
                }
            }
            1 => {
                let br = Rect::new(r.x + 40.0, by, if v.portrait { 380.0 } else { 260.0 }, bh);
                let hot = f.present && br.contains(f.pointer);
                let holding = hot && f.down;
                set_rewind(holding);
                button(ctx, f, br, if rewinding() > 0.5 { "REWINDING..." } else { "HOLD  [R]" }, bs, holding || rewinding() > 0.5, None, (SHAPE, TEXT));
                // A tape counter.
                let frames = crate::HISTORY.with(|h| h.borrow().len());
                let ct = Txt::new(TEXT, k.monob, if v.portrait { 24.0 } else { 17.0 }, CYAN).anchor(0.0, 0.5);
                text(ctx, v, vec2(br.x + br.w + 30.0, br.y + bh * 0.5), ct, &format!("{:.1} s of history", frames as f32 / 60.0));
            }
            _ => {
                let names = ["CYAN", "ACID", "STORM", "GOLD"];
                let bw = if v.portrait { 200.0 } else { 140.0 };
                for (j, name) in names.iter().enumerate() {
                    let br = Rect::new(r.x + 40.0 + j as f32 * (bw + 18.0), by, bw, bh);
                    if button(ctx, f, br, name, bs, preset == j as u32, None, (SHAPE, TEXT)) {
                        if let Some((pname, line)) = shader_preset(j as u32) {
                            PRESET_LINE.with(|p| *p.borrow_mut() = (pname, line, f.t));
                        }
                        let mut s = ctx.world.res_mut::<Site>();
                        s.preset = j as u32;
                        s.flash = 0.25;
                    }
                }
            }
        }
        if i == 2 {
            // The line the page just rewrote, as the runtime saw it.
            let (_, line, when) = PRESET_LINE.with(|p| p.borrow().clone());
            let age = f.t - when;
            let lt = Txt::new(TEXT, k.mono, if v.portrait { 22.0 } else { 15.0 }, if age < 1.0 { GOLD } else { CYAN });
            let note = if age < 2.0 { "  // saved: hot-reloading" } else { "" };
            text(ctx, v, vec2(r.x + 40.0, r.y + r.h + 10.0), lt, &format!("shaders/bg.wgsl:  {line}{note}"));
        }
        cy += card_h + if v.portrait { 70.0 } else { 38.0 };
    }
    // Live numbers.
    let entities = ctx.world.entity_count();
    let stat = format!("{:>3.0} FPS   //   {} ENTITIES   //   RUST > WASM > WEBGPU", fps(), entities);
    let st = Txt::new(TEXT, k.monob, if v.portrait { 22.0 } else { 16.0 }, PAPER.alpha(0.7));
    let (sx, sy) = if v.portrait { (50.0, cy + 10.0) } else { (lx, y + 4.0) };
    text(ctx, v, vec2(sx, sy), st, &stat);
    if v.portrait {
        scroll_page(ctx, f, cy + 120.0 + scroll - vis.y - vis.h);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.bloom_x = approach(s.bloom_x, if v.portrait { 900.0 } else { 1500.0 }, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, if v.portrait { vis.y + 300.0 } else { 160.0 }, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, 260.0, 4.0, f.dt);
}

// ---------------------------------------------------------------- profile

pub fn profile(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let scroll = ctx.world.res::<Site>().scroll;
    let off = if v.portrait { -scroll } else { 0.0 };
    // The portrait, large.
    let (pr, rx, ry, rw) = if v.portrait {
        (Rect::new(40.0, vis.y + 120.0 + off, 1000.0, 1000.0), 50.0, vis.y + 1150.0 + off, 980.0)
    } else {
        (Rect::new(-20.0, 90.0, 960.0, 960.0), 930.0, 140.0, 930.0)
    };
    let reveal = ease_out_cubic((e - 0.1) / 0.8);
    let mut m = Material::new(k.portrait);
    m.params[0] = [f.t, reveal, (1.0 - ease_out_cubic(e / 0.5)) * 0.8, 0.0];
    let (px, py) = {
        let s = ctx.world.res::<Site>();
        (s.pointer_x, s.pointer_y)
    };
    m.params[1] = [px / 1920.0, py / 1080.0, 1.3, 100.0];
    m.params[3] = [0.5, 0.42, 0.0, 0.0];
    m.params[2] = [-0.12, 0.05, 1.0, 1.0];
    ctx.draw.image(SHAPE, k.face, v.r(pr)).material(m).z(1.0);
    // Name and title.
    let mut y = ry;
    let nsize = if v.portrait { 76.0 } else { 62.0 };
    if v.portrait {
        ransom(ctx, v, vec2(rx, y + 40.0), "CRAIG RUSSELL", nsize, 3.0, e * 1.5 + 0.2, (SHAPE, TEXT), false);
        ransom(ctx, v, vec2(rx, y + 140.0), "TIU", nsize, 9.0, e * 1.5, (SHAPE, TEXT), false);
        y += 230.0;
    } else {
        ransom(ctx, v, vec2(rx, y + 40.0), content::NAME, nsize, 3.0, e * 1.5 + 0.2, (SHAPE, TEXT), false);
        y += 110.0;
    }
    let tt = Txt::new(TEXT, k.abril, if v.portrait { 48.0 } else { 40.0 }, PAPER).rot(-0.03);
    slab(SHAPE, v.r(Rect::new(rx - 10.0, y - 6.0, if v.portrait { 640.0 } else { 520.0 }, if v.portrait { 70.0 } else { 60.0 })), 12.0, RED);
    text(ctx, v, vec2(rx + 14.0, y), tt, &format!("{}  //  SYDNEY", content::TITLE));
    y += if v.portrait { 110.0 } else { 90.0 };
    let body = Txt::new(TEXT, k.body, if v.portrait { 33.0 } else { 25.0 }, PAPER.alpha(0.94));
    let h = paragraph(ctx, v, vec2(rx, y), rw, body, content::BIO, 1.38);
    y += h.y + 40.0;
    // The stat pentagon.
    let (pc, prad) = if v.portrait { (vec2(330.0, y + 300.0), 220.0) } else { (vec2(rx + 175.0, y + 230.0), 150.0) };
    let grow = ease_out_back((e - 0.4) / 0.7);
    let corner = |i: usize, r: f32| -> Vec2 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 / 5.0 * std::f32::consts::TAU;
        pc + vec2(a.cos(), a.sin()) * r
    };
    let outer: Vec<Vec2> = (0..5).map(|i| v.p(corner(i, prad))).collect();
    poly(SHAPE, &outer, INK.alpha(0.85));
    let stats: Vec<Vec2> = (0..5)
        .map(|i| {
            let wob = 1.0 + (f.t * 2.0 + i as f32).sin() * 0.015;
            v.p(corner(i, prad * content::STATS[i].1 * grow * wob))
        })
        .collect();
    poly(SHAPE, &stats, RED.alpha(0.9));
    for ring_k in [0.25, 0.5, 0.75, 1.0] {
        let pts: Vec<Vec2> = (0..5).map(|i| v.p(corner(i, prad * ring_k))).collect();
        outline(SHAPE, &pts, 1.5 * v.scale, PAPER.alpha(0.3));
    }
    for i in 0..5 {
        line(SHAPE, v.p(pc), v.p(corner(i, prad)), 1.5 * v.scale, PAPER.alpha(0.3));
    }
    outline(SHAPE, &stats, 3.0 * v.scale, GOLD);
    for (i, (name, _, rank)) in content::STATS.iter().enumerate() {
        let p = corner(i, prad + if v.portrait { 70.0 } else { 54.0 });
        let lt = Txt::new(TEXT, k.anton, if v.portrait { 32.0 } else { 24.0 }, PAPER).anchor(0.5, 0.5);
        text(ctx, v, p, lt, name);
        let rt = Txt::new(TEXT, k.dmi, if v.portrait { 24.0 } else { 18.0 }, CYAN).anchor(0.5, 0.5);
        text(ctx, v, p + vec2(0.0, if v.portrait { 32.0 } else { 25.0 }), rt, rank);
    }
    // The timeline.
    let (tx, mut ty, tw) = if v.portrait { (50.0, y + 640.0, 980.0) } else { (rx + 480.0, y + 30.0, 460.0) };
    for (i, (when, what)) in content::TIMELINE.iter().enumerate() {
        let te = ease_out_expo((e - 0.5 - i as f32 * 0.1) / 0.5);
        let x = tx + (1.0 - te) * 400.0;
        let wt = Txt::new(TEXT, k.abril, if v.portrait { 44.0 } else { 34.0 }, RED);
        text(ctx, v, vec2(x, ty), wt, when);
        let lt = Txt::new(TEXT, k.body, if v.portrait { 28.0 } else { 20.0 }, PAPER.alpha(0.85));
        let lh = paragraph(ctx, v, vec2(x + if v.portrait { 200.0 } else { 150.0 }, ty + 6.0), tw - 150.0, lt, what, 1.2);
        ty += lh.y.max(40.0) + if v.portrait { 40.0 } else { 26.0 };
    }
    if v.portrait {
        scroll_page(ctx, f, ty + 120.0 + scroll - vis.y - vis.h);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.bloom_x = approach(s.bloom_x, pr.x + pr.w * 0.45, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, pr.y + pr.h * 0.55, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, 420.0, 4.0, f.dt);
}

// ---------------------------------------------------------------- archive

pub fn archive(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let scroll = ctx.world.res::<Site>().scroll;
    let top = header(ctx, f, "ARCHIVE", "WHERE IT STARTED");
    let (cols, cw, ch, x0, y0) = if v.portrait {
        (1, 980.0, 210.0, 50.0, top + 20.0 - scroll)
    } else {
        (3, 575.0, 215.0, 64.0, 250.0)
    };
    let mut bottom = y0;
    for (i, item) in content::ARCHIVE.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let ce = ease_out_back((e - 0.15 - i as f32 * 0.05) / 0.45);
        let r = Rect::new(x0 + col as f32 * (cw + 30.0) + row as f32 * 10.0, y0 + row as f32 * (ch + 28.0) + (1.0 - ce) * 300.0, cw, ch);
        bottom = r.y + r.h;
        if ce <= 0.0 {
            continue;
        }
        let hot = f.present && r.contains(f.pointer);
        let lift = if hot { -10.0 } else { 0.0 };
        let rr = Rect::new(r.x, r.y + lift, r.w, r.h);
        slab(SHAPE, v.r(Rect::new(rr.x + 12.0, rr.y + 12.0, rr.w, rr.h)), 16.0 * v.scale, if hot { RED } else { INK.alpha(0.6) });
        slab(SHAPE, v.r(rr), 16.0 * v.scale, if hot { PAPER } else { INK.alpha(0.9) });
        outline(SHAPE, &slab_points(v, rr, 16.0), 1.5 * v.scale, PAPER.alpha(0.6));
        let fg = if hot { INK } else { PAPER };
        let yt = Txt::new(TEXT, k.abril, if v.portrait { 46.0 } else { 38.0 }, RED);
        text(ctx, v, vec2(rr.x + 28.0, rr.y + 16.0), yt, item.year);
        let nt = Txt::new(TEXT, k.anton, if v.portrait { 44.0 } else { 34.0 }, fg);
        text(ctx, v, vec2(rr.x + 28.0, rr.y + if v.portrait { 72.0 } else { 64.0 }), nt, item.name);
        let wt = Txt::new(TEXT, k.body, if v.portrait { 27.0 } else { 20.0 }, fg.alpha(0.85));
        paragraph(ctx, v, vec2(rr.x + 28.0, rr.y + if v.portrait { 130.0 } else { 114.0 }), rr.w - 60.0, wt, item.what, 1.2);
        if hot {
            hover_link(item.repo);
            arrow(OVER, v, vec2(rr.x + rr.w - 40.0, rr.y + 36.0), 34.0, RED);
        }
    }
    if v.portrait {
        scroll_page(ctx, f, bottom + 140.0 + scroll - vis.y - vis.h);
    }
    let mut s = ctx.world.res_mut::<Site>();
    s.bloom_x = approach(s.bloom_x, 1500.0, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, 900.0, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, 240.0, 4.0, f.dt);
}

// ---------------------------------------------------------------- contact

pub fn contact(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let e = f.e;
    let lines: [(&str, f32, f32, Font); 3] = if v.portrait {
        [("LET'S MAKE", 150.0, -0.08, k.abril), ("SOMETHING", 150.0, -0.12, k.dm), ("UNREASONABLE.", 100.0, -0.14, k.abril)]
    } else {
        [("LET'S MAKE", 140.0, -0.07, k.abril), ("SOMETHING", 160.0, -0.09, k.dm), ("UNREASONABLE.", 132.0, -0.11, k.abril)]
    };
    let mut y = if v.portrait { vis.y + 300.0 } else { 200.0 };
    let ptr = {
        let s = ctx.world.res::<Site>();
        vec2(s.pointer_x, s.pointer_y)
    };
    // Three solid lines, each leaning its own way in 3D, flipping in as they arrive.
    let yaws = if v.portrait { [0.3, -0.22, 0.3] } else { [0.34, -0.3, 0.36] };
    for (i, (s, size, rot, font)) in lines.iter().enumerate() {
        let le = ease_out_expo((e - 0.15 - i as f32 * 0.12) / 0.5);
        let x = (if v.portrait { 50.0 } else { 90.0 } + i as f32 * 60.0) + (1.0 - le) * 1500.0;
        let yaw = yaws[i] + (1.0 - le) * 1.3 + (f.t * 0.7 + i as f32 * 2.0).sin() * 0.04;
        let p = Persp::new(vec2(x, y), yaw, 0.08 * (i as f32 - 1.0), *rot).toward(ptr, vec2(960.0, 540.0), 960.0, 0.12);
        let t = Txt::new(TEXT, *font, *size, if i == 2 { INK } else { PAPER }).anchor(0.0, 0.5);
        if i == 2 {
            let w = text_size(ctx, v, &t, s);
            quad4(SHAPE, p.slab(v, Rect::new(-40.0, -size * 0.4, w.x + 80.0, size * 0.8), 30.0, 20.0), RED);
            quad4(SHAPE, p.slab(v, Rect::new(-10.0, size * 0.32, w.x + 40.0, size * 0.16), 30.0, 40.0), INK);
        }
        let deep = if i == 2 { DEEP } else { INK.alpha(0.8) };
        ptext(ctx, v, &p, Vec3::ZERO, t, s, vec3(size * 0.012, size * 0.014, size * 0.05), 7, deep);
        y += size * 1.08;
    }
    // The big link, then the live projects beside it.
    let (br, bs) = if v.portrait {
        (Rect::new(60.0, y + 80.0, 960.0, 140.0), 64.0)
    } else {
        (Rect::new(110.0, 760.0, 820.0, 124.0), 58.0)
    };
    let be = ease_out_back((e - 0.5) / 0.5);
    let br = Rect::new(br.x + (1.0 - be) * 600.0, br.y, br.w, br.h);
    if button(ctx, f, br, "GITHUB  /craigrusselltiu", bs * 0.75, true, Some(content::GITHUB), (SHAPE, TEXT)) {
        throw_sparks(ctx, f.pointer, 24, true);
    }
    let (lx0, ly0) = if v.portrait { (br.x, br.y + br.h + 60.0) } else { (1180.0, 560.0) };
    let lt = Txt::new(TEXT, k.monob, if v.portrait { 24.0 } else { 18.0 }, CYAN);
    let mut ly = ly0;
    text(ctx, v, vec2(lx0, ly), lt, "LIVE THINGS TO POKE:");
    ly += 44.0;
    let live: Vec<&content::Project> = content::PROJECTS.iter().filter(|p| p.live.is_some()).collect();
    for (i, p) in live.iter().enumerate() {
        let le = ease_out_expo((e - 0.6 - i as f32 * 0.06) / 0.4);
        let r = Rect::new(lx0 + i as f32 * 14.0 + (1.0 - le) * 500.0, ly, if v.portrait { 900.0 } else { 600.0 }, if v.portrait { 70.0 } else { 52.0 });
        button(ctx, f, r, p.name, if v.portrait { 32.0 } else { 26.0 }, false, p.live, (SHAPE, TEXT));
        ly += r.h + 16.0;
    }
    let ft = Txt::new(TEXT, k.mono, if v.portrait { 22.0 } else { 16.0 }, PAPER.alpha(0.6));
    let fy = if v.portrait { ly + 60.0 } else { 1020.0 };
    text(ctx, v, vec2(if v.portrait { 60.0 } else { 90.0 }, fy), ft, "This page: Rust > Fowlr > WebAssembly > WebGPU. No DOM was harmed.");
    let mut s = ctx.world.res_mut::<Site>();
    s.bloom_x = approach(s.bloom_x, if v.portrait { 500.0 } else { 700.0 }, 4.0, f.dt);
    s.bloom_y = approach(s.bloom_y, if v.portrait { vis.y + 700.0 } else { 520.0 }, 4.0, f.dt);
    s.bloom_r = approach(s.bloom_r, 420.0, 4.0, f.dt);
}

// ---------------------------------------------------------------- hud

pub fn hud(ctx: &mut Ctx, f: &Frame) {
    let v = &f.view;
    let k = kit();
    let vis = v.vis();
    let (page, intro, sound) = {
        let s = ctx.world.res::<Site>();
        (s.page, s.intro, s.sound)
    };
    if intro < 2.4 && page == MENU {
        return;
    }
    if page != MENU {
        let (r, s) = if v.portrait {
            (Rect::new(vis.x + vis.w - 260.0, vis.y + 30.0, 220.0, 76.0), 34.0)
        } else {
            (Rect::new(1700.0, 36.0, 170.0, 52.0), 26.0)
        };
        if button(ctx, f, r, "BACK", s, false, None, (TOP, TOPTEXT)) {
            go(ctx, MENU, f.pointer);
        }
        poly(TOP, &[v.p(vec2(r.x + 18.0, r.y + r.h * 0.5)), v.p(vec2(r.x + 38.0, r.y + r.h * 0.25)), v.p(vec2(r.x + 38.0, r.y + r.h * 0.75))], RED);
    }
    // Sound toggle and the engine badge.
    let st = if v.portrait { 22.0 } else { 15.0 };
    let label = if sound { "SOUND ON" } else { "SOUND OFF" };
    let sr = if v.portrait {
        Rect::new(vis.x + 40.0, vis.y + vis.h - 70.0, 200.0, 44.0)
    } else {
        Rect::new(vis.x + vis.w - 160.0, vis.y + vis.h - 46.0, 140.0, 30.0)
    };
    let hot = f.present && sr.contains(f.pointer);
    if hot {
        clickable();
        if f.pressed {
            let mut s = ctx.world.res_mut::<Site>();
            s.sound = !s.sound;
            drop(s);
            sfx(if sound { "mute" } else { "unmute" });
        }
    }
    text(ctx, v, vec2(sr.x, sr.y + sr.h * 0.5), Txt::new(TOPTEXT, k.monob, st, if hot { RED } else { PAPER.alpha(0.6) }).anchor(0.0, 0.5), label);
    if !v.portrait {
        let badge = format!("FOWLR  //  WEBGPU  //  {:.0} FPS", fps());
        let t = Txt::new(TOPTEXT, k.mono, 14.0, PAPER.alpha(0.45)).anchor(0.5, 0.5).rot(-std::f32::consts::FRAC_PI_2);
        text(ctx, v, vec2(vis.x + 22.0, vis.y + vis.h * 0.5), t, &badge);
    }
    if rewinding() > 0.05 {
        let a = rewinding();
        let t = Txt::new(TOPTEXT, k.monob, if v.portrait { 40.0 } else { 34.0 }, PAPER.alpha(a)).anchor(0.5, 0.5);
        // Drop below the game's day panel while a day is running.
        let running = ctx.world.res::<crate::game::Loop>().phase == crate::game::RUNNING;
        let c = vec2(vis.center().x, vis.y + if running { 180.0 } else { 60.0 });
        poly(TOP, &[v.p(c + vec2(-180.0, 0.0)), v.p(c + vec2(-150.0, -18.0)), v.p(c + vec2(-150.0, 18.0))], RED.alpha(a));
        poly(TOP, &[v.p(c + vec2(-150.0, 0.0)), v.p(c + vec2(-120.0, -18.0)), v.p(c + vec2(-120.0, 18.0))], RED.alpha(a));
        text(ctx, v, c + vec2(30.0, 0.0), t, "REWIND");
    }
}
