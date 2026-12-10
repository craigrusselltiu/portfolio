// The painted backdrop: a cyan wash torn by dark brush strokes, a red ink bloom that follows
// the selection, halftone in the shadows and paper grain.
struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;

// rows[0] = (time, aspect, pointer.x, pointer.y)   pointer in 0..1 of the quad
// rows[1] = (bloom.x, bloom.y, bloom radius, bloom strength)
// rows[2] = (cyan amount, red amount, darkness, page hue shift)
// rows[3] = (flash, storm, grain, px per uv.y)

fn h21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = h21(i);
    let b = h21(i + vec2<f32>(1.0, 0.0));
    let c = h21(i + vec2<f32>(0.0, 1.0));
    let d = h21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var p = p0;
    var s = 0.0;
    var a = 0.5;
    for (var i = 0; i < 5; i++) {
        s += a * vnoise(p);
        p = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * p;
        a *= 0.5;
    }
    return s;
}

fn material(in: MaterialInput) -> vec4<f32> {
    let t = params.rows[0].x;
    let aspect = params.rows[0].y;
    let ptr = params.rows[0].zw;
    let uv = in.uv;
    var p = vec2<f32>(uv.x * aspect, uv.y);
    let storm = params.rows[3].y;

    // Brush direction: long strokes along a rising diagonal.
    let dir = normalize(vec2<f32>(1.0, -0.55));
    let across = vec2<f32>(-dir.y, dir.x);
    let sp = vec2<f32>(dot(p, dir) * 1.2, dot(p, across) * 7.0);

    let warp = vec2<f32>(fbm(p * 2.0 + t * 0.03), fbm(p * 2.0 - t * 0.025 + 7.3));
    let strokes = fbm(sp * 1.6 + warp * (1.5 + storm) + vec2<f32>(t * 0.02, 0.0));
    let blots = fbm(p * 3.0 + warp * 2.0 - t * 0.01);
    let scratches = fbm(vec2<f32>(dot(p, dir) * 3.0, dot(p, across) * 60.0) + warp);

    let ink = vec3<f32>(0.035, 0.035, 0.05);
    let teal_dark = vec3<f32>(0.05, 0.22, 0.24);
    let teal = vec3<f32>(0.21, 0.83, 0.80);
    let teal_hi = vec3<f32>(0.62, 0.98, 0.93);

    var col = ink;
    let wash = smoothstep(0.38, 0.62, strokes + blots * 0.35 - 0.18) * params.rows[2].x;
    col = mix(col, teal_dark, smoothstep(0.2, 0.7, wash + 0.2 * blots));
    col = mix(col, teal, smoothstep(0.45, 0.85, wash * (0.7 + 0.6 * blots)));
    col = mix(col, teal_hi, smoothstep(0.8, 1.0, wash * blots * 1.6) * 0.6);
    // Dark brush scratches dragged through the paint.
    col = mix(col, ink, smoothstep(0.55, 0.72, scratches) * 0.85);

    // The red bloom: an ink splash with a ragged rim and droplets.
    let bc = vec2<f32>(params.rows[1].x * aspect, params.rows[1].y);
    let br = params.rows[1].z;
    let bs = params.rows[1].w * params.rows[2].y;
    let d = p - bc;
    let ang = atan2(d.y, d.x);
    let rim = br * (0.78 + 0.32 * fbm(vec2<f32>(ang * 2.2, t * 0.15) + 3.0) + 0.12 * vnoise(vec2<f32>(ang * 9.0, 1.0)));
    let dist = length(d);
    var red = smoothstep(rim, rim - 0.012, dist);
    // Droplets flung from the rim.
    let cell = floor(p * 18.0);
    let fp = fract(p * 18.0) - 0.5;
    let rnd = h21(cell + 11.0);
    let drop_r = 0.06 + 0.25 * h21(cell + 3.0);
    let near = smoothstep(br * 1.9, br * 0.9, length(cell / 18.0 - bc));
    red = max(red, step(rnd, 0.35 * near) * smoothstep(drop_r, drop_r - 0.05, length(fp)));
    // Drips running down.
    let drip_x = fract(p.x * 9.0 + 0.37);
    let drip_id = floor(p.x * 9.0 + 0.37);
    let drip_len = br * (0.4 + 1.2 * h21(vec2<f32>(drip_id, 2.0)));
    let drip = step(abs(drip_x - 0.5), 0.07 * h21(vec2<f32>(drip_id, 9.0))) * step(0.0, d.y) * step(d.y, drip_len + rim * 0.6) * step(abs(d.x), br * 0.85);
    red = max(red, drip * 0.95);
    red *= bs;
    let red_col = mix(vec3<f32>(0.62, 0.02, 0.12), vec3<f32>(1.0, 0.11, 0.26), smoothstep(0.2, 0.8, fbm(p * 5.0 + 4.0)));
    col = mix(col, red_col, clamp(red, 0.0, 1.0));

    // Halftone in the dark parts, a little tighter near the pointer.
    let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    let hp = p * 120.0;
    let hc = fract(mat2x2<f32>(0.707, 0.707, -0.707, 0.707) * hp) - 0.5;
    let pd = length(p - vec2<f32>(ptr.x * aspect, ptr.y));
    let dot_r = (0.5 - lum) * 0.55 + 0.08 * smoothstep(0.35, 0.0, pd);
    let ht = smoothstep(dot_r, dot_r - 0.08, length(hc));
    col = mix(col, col * 0.55, ht * 0.5 * (1.0 - lum));

    // Darken for pages that need to read, and flash white on impacts.
    col = mix(col, ink * 0.6, params.rows[2].z);
    let grain = h21(uv * 913.0 + fract(t * 7.0)) - 0.5;
    col += grain * params.rows[3].z;
    let vign = smoothstep(1.25, 0.35, length((uv - 0.5) * vec2<f32>(1.3, 1.0)));
    col *= mix(0.55, 1.0, vign);
    col = mix(col, vec3<f32>(1.0, 0.98, 0.95), params.rows[3].x);
    return vec4<f32>(col, 1.0);
}
