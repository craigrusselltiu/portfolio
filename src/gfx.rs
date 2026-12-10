//! Drawing helpers: a design-space view that adapts to the window, polygon batches drawn as
//! game meshes, text blocks, colours, easing and noise.

use fowlr::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

pub const INK: Color = Color::hex(0x0a0a0d);
pub const PAPER: Color = Color::hex(0xf4efe4);
pub const RED: Color = Color::hex(0xff1d43);
pub const DEEP: Color = Color::hex(0x9e0623);
pub const CYAN: Color = Color::hex(0x35d4cc);
pub const GOLD: Color = Color::hex(0xffd23f);

/// Layers, back to front. Every layer is 1080 units tall.
pub const BG: Layer = Layer(1);
pub const SHAPE: Layer = Layer(2);
pub const TEXT: Layer = Layer(3);
pub const OVER: Layer = Layer(4);
pub const OVERTEXT: Layer = Layer(5);
pub const SHARDS: Layer = Layer(6);
pub const TOP: Layer = Layer(7);
pub const TOPTEXT: Layer = Layer(8);
pub const ALL: [Layer; 8] = [BG, SHAPE, TEXT, OVER, OVERTEXT, SHARDS, TOP, TOPTEXT];

/// Where design coordinates land. Landscape designs are 1920 x 1080; portrait designs are
/// 1080 wide and as tall as the window allows.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub portrait: bool,
    /// Design size.
    pub size: Vec2,
    /// Layer units per design unit, and where design (0, 0) sits in layer units.
    pub scale: f32,
    pub origin: Vec2,
    /// Everything the window shows, in layer units.
    pub visible: Rect,
    /// Window pixels per layer unit, and the window pixel of layer (0, 0).
    pub px: f32,
    pub px_origin: Vec2,
    pub window: Vec2,
}

impl View {
    pub fn of(ctx: &Ctx) -> View {
        let window = ctx.input.window.max(Vec2::ONE);
        let lv = ctx
            .input
            .layers
            .iter()
            .find(|l| l.id == BG)
            .copied()
            .expect("layers");
        let visible = Rect::new(
            -lv.offset.x / lv.scale,
            -lv.offset.y / lv.scale,
            window.x / lv.scale,
            window.y / lv.scale,
        );
        let portrait = window.x < window.y * 0.95;
        let (size, scale, origin) = if portrait {
            let scale = visible.w / 1080.0;
            (
                vec2(1080.0, visible.h / scale),
                scale,
                visible.pos(),
            )
        } else {
            (vec2(1920.0, 1080.0), 1.0, Vec2::ZERO)
        };
        View {
            portrait,
            size,
            scale,
            origin,
            visible,
            px: lv.scale,
            px_origin: lv.offset,
            window,
        }
    }

    /// A design point in layer units.
    pub fn p(&self, v: Vec2) -> Vec2 {
        self.origin + v * self.scale
    }

    /// A layer point in design units.
    pub fn d(&self, v: Vec2) -> Vec2 {
        (v - self.origin) / self.scale
    }

    pub fn r(&self, r: Rect) -> Rect {
        let p = self.p(r.pos());
        Rect::new(p.x, p.y, r.w * self.scale, r.h * self.scale)
    }

    /// Everything visible, in design units.
    pub fn vis(&self) -> Rect {
        let a = self.d(self.visible.pos());
        Rect::new(a.x, a.y, self.visible.w / self.scale, self.visible.h / self.scale)
    }

    /// Clip-space matrix for a layer drawn in layer units.
    pub fn clip(&self) -> Mat4 {
        let sx = 2.0 * self.px / self.window.x;
        let sy = -2.0 * self.px / self.window.y;
        let tx = 2.0 * self.px_origin.x / self.window.x - 1.0;
        let ty = 1.0 - 2.0 * self.px_origin.y / self.window.y;
        Mat4::from_cols(
            Vec4::new(sx, 0.0, 0.0, 0.0),
            Vec4::new(0.0, sy, 0.0, 0.0),
            Vec4::new(0.0, 0.0, 0.0, 0.0),
            Vec4::new(tx, ty, 0.5, 1.0),
        )
    }
}

pub use fowlr::glam::{Mat4, Vec4};

/// Triangles collected for one layer this frame, drawn under its 2D commands.
#[derive(Default)]
pub struct Batch {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

thread_local! {
    static BATCHES: RefCell<HashMap<u8, Batch>> = RefCell::new(HashMap::new());
    static BLOCKS: RefCell<HashMap<(String, u32, u32), Arc<TextBlock>>> = RefCell::new(HashMap::new());
    static SIZES: RefCell<HashMap<(String, u32, u32), Vec2>> = RefCell::new(HashMap::new());
}

fn colour(c: Color) -> [f32; 4] {
    [c.r, c.g, c.b, c.a]
}

/// A filled polygon, star-shaped about its first point's centroid, in layer units. Its outer
/// edge is anti-aliased by the mesh shader from the distance carried in `uv.y`.
pub fn poly(layer: Layer, points: &[Vec2], color: Color) {
    if points.len() < 3 || color.a <= 0.0 {
        return;
    }
    let center = points.iter().copied().sum::<Vec2>() / points.len() as f32;
    BATCHES.with(|b| {
        let mut b = b.borrow_mut();
        let batch = b.entry(layer.0).or_default();
        let c = colour(color);
        for i in 0..points.len() {
            let a = points[i];
            let bq = points[(i + 1) % points.len()];
            let edge = bq - a;
            let len = edge.length();
            if len < 1e-4 {
                continue;
            }
            let n = vec2(-edge.y, edge.x) / len;
            let dist = (center - a).dot(n).abs();
            let base = batch.vertices.len() as u32;
            batch.vertices.push(MeshVertex {
                pos: [center.x, center.y, 0.0],
                normal: [0.0, 0.0, 1.0],
                uv: [0.0, dist],
                color: c,
            });
            for p in [a, bq] {
                batch.vertices.push(MeshVertex {
                    pos: [p.x, p.y, 0.0],
                    normal: [0.0, 0.0, 1.0],
                    uv: [0.0, 0.0],
                    color: c,
                });
            }
            batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
        }
    });
}

/// A quad given by four corners (convex), in layer units.
pub fn quad4(layer: Layer, p: [Vec2; 4], color: Color) {
    poly(layer, &p, color);
}

/// A straight stroke between two points.
pub fn line(layer: Layer, a: Vec2, b: Vec2, width: f32, color: Color) {
    let d = (b - a).normalize_or_zero();
    let n = vec2(-d.y, d.x) * width * 0.5;
    quad4(layer, [a + n, b + n, b - n, a - n], color);
}

/// A polygon outline as strokes.
pub fn outline(layer: Layer, points: &[Vec2], width: f32, color: Color) {
    for i in 0..points.len() {
        line(layer, points[i], points[(i + 1) % points.len()], width, color);
    }
}

/// A circle or ring of `segments` sides.
pub fn ring(layer: Layer, c: Vec2, r: f32, width: f32, color: Color, segments: usize) {
    for i in 0..segments {
        let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let (o0, o1) = (vec2(a0.cos(), a0.sin()), vec2(a1.cos(), a1.sin()));
        let ri = r - width * 0.5;
        let ro = r + width * 0.5;
        quad4(layer, [c + o0 * ri, c + o0 * ro, c + o1 * ro, c + o1 * ri], color);
    }
}

pub fn disc(layer: Layer, c: Vec2, r: f32, color: Color, segments: usize) {
    let pts: Vec<Vec2> = (0..segments)
        .map(|i| {
            let a = i as f32 / segments as f32 * std::f32::consts::TAU;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    poly(layer, &pts, color);
}

/// A jagged starburst: `spikes` points alternating between two radii, wobbling with `seed`.
pub fn burst(layer: Layer, c: Vec2, r_in: f32, r_out: f32, spikes: usize, seed: f32, rot: f32, color: Color) {
    let n = spikes * 2;
    let pts: Vec<Vec2> = (0..n)
        .map(|i| {
            let a = rot + i as f32 / n as f32 * std::f32::consts::TAU;
            let jitter = 0.75 + 0.5 * hash(seed + i as f32 * 1.37);
            let r = if i % 2 == 0 { r_out * jitter } else { r_in * (0.85 + 0.3 * hash(seed - i as f32)) };
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    poly(layer, &pts, color);
}

/// A slanted bar: a parallelogram whose ends lean by `lean` units, with optional jag.
pub fn slab(layer: Layer, r: Rect, lean: f32, color: Color) {
    quad4(
        layer,
        [
            vec2(r.x + lean, r.y),
            vec2(r.x + r.w + lean, r.y),
            vec2(r.x + r.w - lean, r.y + r.h),
            vec2(r.x - lean, r.y + r.h),
        ],
        color,
    );
}

/// The same shape as `slab`, turned by `rot` about its centre.
pub fn slab_turned(layer: Layer, center: Vec2, size: Vec2, lean: f32, rot: f32, color: Color) {
    let h = size * 0.5;
    let pts = [
        vec2(-h.x + lean, -h.y),
        vec2(h.x + lean, -h.y),
        vec2(h.x - lean, h.y),
        vec2(-h.x - lean, h.y),
    ];
    let (s, c) = rot.sin_cos();
    let pts = pts.map(|p| center + vec2(p.x * c - p.y * s, p.x * s + p.y * c));
    quad4(layer, pts, color);
}

/// Publishes every layer's triangles as meshes and draws them under that layer's 2D.
pub fn flush(ctx: &mut Ctx, view: &View, poly_shader: Shader) {
    let clip = view.clip();
    let batches: Vec<(u8, Batch)> = BATCHES.with(|b| b.borrow_mut().drain().collect());
    for (layer, batch) in batches {
        if batch.indices.is_empty() {
            continue;
        }
        let mesh = ctx
            .host
            .make_mesh(&format!("poly{layer}"), &batch.vertices, &batch.indices);
        let mut cmd = MeshCmd::new(mesh, Mat4::IDENTITY);
        cmd.material = Material::new(poly_shader);
        cmd.blend = fowlr::MeshBlend::Alpha;
        cmd.cull = fowlr::Cull::None;
        cmd.depth_test = false;
        cmd.depth_write = false;
        let v = ctx
            .draw
            .view3(View3::new(Layer(layer), clip, vec3(0.0, 0.0, 1.0)));
        v.numbers.push([view.px, 0.0, 0.0, 0.0]);
        v.meshes.push(cmd);
    }
}

/// A shaped single-run block, cached by text, font and size. Its colour is white; tint it.
pub fn block(text: &str, font: Font, size: f32) -> Arc<TextBlock> {
    let key = (text.to_string(), font.0, (size * 8.0) as u32);
    BLOCKS.with(|b| {
        // Counters make new strings every frame; start over rather than grow forever.
        if b.borrow().len() > 3000 {
            b.borrow_mut().clear();
            SIZES.with(|s| s.borrow_mut().clear());
        }
        b.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let mut block = TextBlock::new(text, font, size, Color::WHITE);
                block.line_height = 1.0;
                Arc::new(block)
            })
            .clone()
    })
}

/// A wrapped paragraph block, cached.
pub fn para(text: &str, font: Font, size: f32, line_height: f32) -> Arc<TextBlock> {
    let key = (format!("{line_height}|{text}"), font.0 | 1 << 31, (size * 8.0) as u32);
    BLOCKS.with(|b| {
        b.borrow_mut()
            .entry(key)
            .or_insert_with(|| {
                let mut block = TextBlock::new(text, font, size, Color::WHITE);
                block.line_height = line_height;
                Arc::new(block)
            })
            .clone()
    })
}

/// Measured size of a single-line block in layer units, cached.
pub fn measure(ctx: &mut Ctx, block: &Arc<TextBlock>) -> Vec2 {
    let run = &block.runs[0];
    let key = (run.text.clone(), run.font.0, (run.size * 8.0) as u32);
    if let Some(s) = SIZES.with(|s| s.borrow().get(&key).copied()) {
        return s;
    }
    let size = ctx.text_size(TEXT, block, f32::INFINITY);
    if size.x > 0.0 {
        SIZES.with(|s| s.borrow_mut().insert(key, size));
    }
    size
}

/// How text is placed.
#[derive(Clone, Copy)]
pub struct Txt {
    pub layer: Layer,
    pub font: Font,
    /// Font size in design units.
    pub size: f32,
    pub color: Color,
    /// Where `at` sits in the text's box: (0,0) top-left, (0.5,0.5) centre.
    pub anchor: Vec2,
    pub rot: f32,
    /// Horizontal shear, as italic type leans.
    pub shear: f32,
    pub scale: f32,
    pub alpha: f32,
    pub z: f32,
}

impl Txt {
    pub fn new(layer: Layer, font: Font, size: f32, color: Color) -> Txt {
        Txt {
            layer,
            font,
            size,
            color,
            anchor: Vec2::ZERO,
            rot: 0.0,
            shear: 0.0,
            scale: 1.0,
            alpha: 1.0,
            z: 0.0,
        }
    }
    pub fn anchor(mut self, x: f32, y: f32) -> Txt {
        self.anchor = vec2(x, y);
        self
    }
    pub fn rot(mut self, r: f32) -> Txt {
        self.rot = r;
        self
    }
    pub fn shear(mut self, s: f32) -> Txt {
        self.shear = s;
        self
    }
    pub fn scale(mut self, s: f32) -> Txt {
        self.scale = s;
        self
    }
    pub fn alpha(mut self, a: f32) -> Txt {
        self.alpha = a;
        self
    }
    pub fn color(mut self, c: Color) -> Txt {
        self.color = c;
        self
    }
    pub fn layer(mut self, l: Layer) -> Txt {
        self.layer = l;
        self
    }
    pub fn z(mut self, z: f32) -> Txt {
        self.z = z;
        self
    }
}

/// Text box size in design units (unscaled by `Txt::scale`).
pub fn text_size(ctx: &mut Ctx, view: &View, t: &Txt, s: &str) -> Vec2 {
    let b = block(s, t.font, t.size * view.scale);
    measure(ctx, &b) / view.scale
}

/// Draws one line of text at a design point; returns its unscaled design size.
pub fn text(ctx: &mut Ctx, view: &View, at: Vec2, t: Txt, s: &str) -> Vec2 {
    if s.is_empty() || t.alpha <= 0.0 {
        return Vec2::ZERO;
    }
    let b = block(s, t.font, t.size * view.scale);
    let size = measure(ctx, &b);
    let pivot = size * t.anchor;
    let pos = view.p(at) - pivot;
    let (sin, cos) = t.rot.sin_cos();
    let k = t.scale;
    // Rotation times shear: [cos -sin; sin cos] * [1 shear; 0 1].
    let m = [cos * k, (cos * t.shear - sin) * k, sin * k, (sin * t.shear + cos) * k];
    let cmd = ctx.draw.block(t.layer, pos, &b);
    cmd.tint(t.color).alpha(t.alpha * t.color.a).z(t.z);
    cmd.matrix = m;
    cmd.pivot = pivot;
    size / view.scale
}

/// A wrapped paragraph at a design point with a design width.
pub fn paragraph(ctx: &mut Ctx, view: &View, at: Vec2, width: f32, t: Txt, s: &str, line_height: f32) -> Vec2 {
    let b = para(s, t.font, t.size * view.scale, line_height);
    let size = ctx.text_size(t.layer, &b, width * view.scale);
    let cmd = ctx.draw.block(t.layer, view.p(at), &b);
    cmd.tint(t.color).alpha(t.alpha).z(t.z).width(width * view.scale);
    size / view.scale
}

/// A plane turned in 3D and seen through a pinhole camera. Local points are design units on
/// the plane (z leaves it, positive away from the viewer); `project` gives design points.
/// Text drawn through it goes letter by letter, each glyph bent by the plane's local Jacobian,
/// so words really recede instead of only rotating.
#[derive(Clone, Copy)]
pub struct Persp {
    /// Where local (0, 0, 0) lands, in design units.
    pub at: Vec2,
    /// Turn about the plane's vertical axis: positive pushes local +x away.
    pub yaw: f32,
    /// Turn about the horizontal axis: positive pushes local +y away.
    pub pitch: f32,
    /// In-screen turn after projection, like `Txt::rot`.
    pub roll: f32,
    /// Camera distance in design units; smaller is more extreme.
    pub focal: f32,
}

impl Persp {
    pub fn new(at: Vec2, yaw: f32, pitch: f32, roll: f32) -> Persp {
        Persp { at, yaw, pitch, roll, focal: 1500.0 }
    }

    pub fn project3(&self, p: Vec3) -> Vec2 {
        let (sy, cy) = self.yaw.sin_cos();
        let (x1, z1) = (p.x * cy - p.z * sy, p.x * sy + p.z * cy);
        let (sp, cp) = self.pitch.sin_cos();
        let (y1, z2) = (p.y * cp - z1 * sp, p.y * sp + z1 * cp);
        let s = self.focal / (self.focal + z2).max(self.focal * 0.15);
        self.at + rotate(vec2(x1, y1) * s, self.roll)
    }

    pub fn project(&self, p: Vec2) -> Vec2 {
        self.project3(p.extend(0.0))
    }

    /// The projection's local linear map at a point: [dx/du, dx/dv, dy/du, dy/dv].
    pub fn jac(&self, p: Vec3) -> [f32; 4] {
        let h = 0.5;
        let du = (self.project3(p + vec3(h, 0.0, 0.0)) - self.project3(p - vec3(h, 0.0, 0.0))) / (2.0 * h);
        let dv = (self.project3(p + vec3(0.0, h, 0.0)) - self.project3(p - vec3(0.0, h, 0.0))) / (2.0 * h);
        [du.x, dv.x, du.y, dv.y]
    }

    /// A local rectangle (leaning like `slab` by `lean`) as four layer-unit corners.
    pub fn slab(&self, v: &View, r: Rect, lean: f32, z: f32) -> [Vec2; 4] {
        [
            vec3(r.x + lean, r.y, z),
            vec3(r.x + r.w + lean, r.y, z),
            vec3(r.x + r.w - lean, r.y + r.h, z),
            vec3(r.x - lean, r.y + r.h, z),
        ]
        .map(|p| v.p(self.project3(p)))
    }

    /// Whether a design point falls inside the projected local rectangle.
    pub fn hit(&self, r: Rect, p: Vec2) -> bool {
        let q = [vec2(r.x, r.y), vec2(r.x + r.w, r.y), vec2(r.x + r.w, r.y + r.h), vec2(r.x, r.y + r.h)].map(|c| self.project(c));
        let mut sign = 0.0;
        for i in 0..4 {
            let (a, b) = (q[i], q[(i + 1) % 4]);
            let c = (b - a).perp_dot(p - a);
            if c * sign < 0.0 {
                return false;
            }
            if c != 0.0 {
                sign = c;
            }
        }
        true
    }

    /// The same plane leaned toward a pointer: `amount` radians at the screen's edge.
    pub fn toward(mut self, pointer: Vec2, center: Vec2, reach: f32, amount: f32) -> Persp {
        let d = ((pointer - center) / reach).clamp(Vec2::splat(-1.0), Vec2::splat(1.0));
        self.yaw -= d.x * amount;
        self.pitch += d.y * amount;
        self
    }
}

/// Lays a line of text out as letters: (letter, centre x, width) in design units, from x = 0.
pub fn letters(ctx: &mut Ctx, v: &View, t: &Txt, s: &str) -> (Vec<(String, f32, f32)>, Vec2) {
    let full = text_size(ctx, v, t, s);
    let mut out = Vec::new();
    let mut prefix = String::new();
    for ch in s.chars() {
        let x0 = if prefix.is_empty() { 0.0 } else { text_size(ctx, v, t, &prefix).x };
        prefix.push(ch);
        if ch == ' ' {
            continue;
        }
        let letter = ch.to_string();
        let w = text_size(ctx, v, t, &letter).x;
        out.push((letter, x0 + w * 0.5, w));
    }
    (out, full)
}

/// One glyph centred on a local 3D point of a plane, scaled by `t.scale`.
pub fn pglyph(ctx: &mut Ctx, v: &View, p: &Persp, center: Vec3, t: &Txt, letter: &str) {
    let b = block(letter, t.font, t.size * v.scale);
    let size = measure(ctx, &b);
    let [a, bb, c, d] = p.jac(center);
    let k = t.scale;
    let m = [a * k, (a * t.shear + bb) * k, c * k, (c * t.shear + d) * k];
    let pivot = size * 0.5;
    let cmd = ctx.draw.block(t.layer, v.p(p.project3(center)) - pivot, &b);
    cmd.tint(t.color).alpha(t.alpha * t.color.a).z(t.z);
    cmd.matrix = m;
    cmd.pivot = pivot;
}

/// A line of text on a plane. `at` is a local point; `t.anchor` places the text around it.
/// `depth` extrudes it backwards in `steps` copies of `deep` colour, each a local step of
/// `depth`, so words read as solid blocks. Returns the unscaled design size.
#[allow(clippy::too_many_arguments)]
pub fn ptext(ctx: &mut Ctx, v: &View, p: &Persp, at: Vec3, t: Txt, s: &str, depth: Vec3, steps: usize, deep: Color) -> Vec2 {
    if s.is_empty() || t.alpha <= 0.0 {
        return Vec2::ZERO;
    }
    let (ls, full) = letters(ctx, v, &t, s);
    let origin = at - (full * t.anchor * t.scale).extend(0.0);
    let cy = full.y * 0.5 * t.scale;
    for i in (1..=steps).rev() {
        // Solid sides that darken toward the back, so the word reads as a block, not a blur.
        let shade = deep.lerp(INK, 0.55 * i as f32 / steps as f32).alpha(deep.a);
        let layer = t.color(shade).alpha(t.alpha).z(t.z - 1.0);
        for (l, x, _) in &ls {
            pglyph(ctx, v, p, origin + vec3(x * t.scale, cy, 0.0) + depth * i as f32, &layer, l);
        }
    }
    for (l, x, _) in &ls {
        pglyph(ctx, v, p, origin + vec3(x * t.scale, cy, 0.0), &t, l);
    }
    full
}

/// A wrapped paragraph on a plane, drawn a word at a time (each word bent by the plane at its
/// centre). `at` is the local top-left. Returns the design size.
#[allow(clippy::too_many_arguments)]
pub fn pparagraph(ctx: &mut Ctx, v: &View, p: &Persp, at: Vec3, width: f32, t: Txt, s: &str, line_height: f32) -> Vec2 {
    let space = text_size(ctx, v, &t, "n n").x - 2.0 * text_size(ctx, v, &t, "n").x;
    let lh = t.size * line_height;
    let (mut x, mut y, mut widest) = (0.0f32, 0.0f32, 0.0f32);
    for word in s.split(' ').filter(|w| !w.is_empty()) {
        let w = text_size(ctx, v, &t, word);
        if x > 0.0 && x + w.x > width {
            x = 0.0;
            y += lh;
        }
        pglyph(ctx, v, p, at + vec3(x + w.x * 0.5, y + lh * 0.5, 0.0), &t, word);
        x += w.x + space;
        widest = widest.max(x - space);
    }
    vec2(widest, y + lh)
}

pub fn hash(x: f32) -> f32 {
    let s = (x * 12.9898 + 78.233).sin() * 43758.547;
    s - s.floor()
}

pub fn hash2(x: f32, y: f32) -> f32 {
    hash(x * 1.618 + y * 31.7)
}

/// Smooth 1D value noise in -1..1.
pub fn noise(x: f32) -> f32 {
    let i = x.floor();
    let f = x - i;
    let u = f * f * (3.0 - 2.0 * f);
    (hash(i) * (1.0 - u) + hash(i + 1.0) * u) * 2.0 - 1.0
}

pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

pub fn ease_out_cubic(t: f32) -> f32 {
    let t = clamp01(t);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_out_expo(t: f32) -> f32 {
    let t = clamp01(t);
    if t >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * t) }
}

pub fn ease_in_out(t: f32) -> f32 {
    let t = clamp01(t);
    t * t * (3.0 - 2.0 * t)
}

/// Overshoots then settles, for things that slam into place.
pub fn ease_out_back(t: f32) -> f32 {
    let t = clamp01(t);
    let c1 = 2.2;
    let c3 = c1 + 1.0;
    1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
}

/// Frame-rate independent approach of `x` to `to`.
pub fn approach(x: f32, to: f32, rate: f32, dt: f32) -> f32 {
    to + (x - to) * (-rate * dt).exp()
}

/// A critically damped-ish spring step. Returns (position, velocity).
pub fn spring(x: f32, v: f32, to: f32, stiffness: f32, damping: f32, dt: f32) -> (f32, f32) {
    let steps = ((dt / 0.004).ceil() as usize).clamp(1, 8);
    let h = dt / steps as f32;
    let (mut x, mut v) = (x, v);
    for _ in 0..steps {
        let a = (to - x) * stiffness - v * damping;
        v += a * h;
        x += v * h;
    }
    (x, v)
}

pub fn rotate(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    vec2(v.x * c - v.y * s, v.x * s + v.y * c)
}
