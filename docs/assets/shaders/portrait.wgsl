// The photo, inked and cut out: the subject alone, posterised into ink, red, cyan and paper
// with halftone in the mid tones and dark edge lines, ringed in paper and ink, chased by red
// and cyan echoes, with a light sweep and a glint off the glasses. The image's alpha is the cut.
struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// rows[0] = (time, reveal 0..1, glitch, saturation of original 0..1)
// rows[1] = (pointer.x, pointer.y, zoom, halftone scale)
// rows[2] = (mask lean, mask jag, ink edge, exposure)
// rows[3] = (focus.x, focus.y) in the photo's uv, then the quad's width over height (0 = square)

fn h21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.299, 0.587, 0.114));
}

fn photo(uv: vec2<f32>) -> vec4<f32> {
    return textureSample(image, image_sampler, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0)));
}

// How much of the subject covers uv, and the same grown outward by r.
fn cover(uv: vec2<f32>) -> f32 {
    return smoothstep(0.3, 0.7, photo(uv).a);
}

fn grown(uv: vec2<f32>, r: f32) -> f32 {
    var m = cover(uv);
    for (var i = 0; i < 12; i++) {
        let a = f32(i) * 0.5236;
        m = max(m, cover(uv + vec2<f32>(cos(a), sin(a)) * r));
    }
    return m;
}

fn halftone(cell: vec2<f32>, t: f32) -> f32 {
    let r = 0.74 * sqrt(clamp(t, 0.0, 1.0));
    return smoothstep(r + 0.04, r - 0.04, length(cell)) * step(0.001, t);
}

fn material(in: MaterialInput) -> vec4<f32> {
    let t = params.rows[0].x;
    let reveal = params.rows[0].y;
    let glitch = params.rows[0].z;
    let zoom = params.rows[1].z;
    let focus = params.rows[3].xy;
    let uv0 = in.uv;
    // Parallax: the photo drifts against the frame with the pointer.
    let drift = (params.rows[1].xy - 0.5) * 0.03;
    let aspect = select(1.0, params.rows[3].z, params.rows[3].z > 0.0);
    var uv = (uv0 - 0.5) * vec2<f32>(aspect, 1.0) / zoom + focus + drift;
    // Horizontal tearing while glitching.
    let band = floor(uv0.y * 40.0 + t * 30.0);
    uv.x += (h21(vec2<f32>(band, floor(t * 20.0))) - 0.5) * 0.08 * glitch * step(0.7, h21(vec2<f32>(band, 3.0)));
    let size = vec2<f32>(textureDimensions(image));
    let px = 1.0 / size;
    let c4 = photo(uv);
    let c = c4.rgb;
    let l = luma(c) * params.rows[2].w;
    let lx = luma(photo(uv + vec2<f32>(px.x * 1.5, 0.0)).rgb);
    let ly = luma(photo(uv + vec2<f32>(0.0, px.y * 1.5)).rgb);
    let edge = smoothstep(0.1, 0.26, abs(luma(c) - lx) + abs(luma(c) - ly)) * params.rows[2].z;

    let ink = vec3<f32>(0.035, 0.035, 0.05);
    let red = vec3<f32>(1.0, 0.11, 0.26);
    let cyan = vec3<f32>(0.21, 0.83, 0.80);
    let paper = vec3<f32>(0.96, 0.94, 0.89);

    // Two halftone ramps: ink into red, then red into paper (or cyan where the photo is cool).
    let hs = params.rows[1].w;
    let cell = fract(mat2x2<f32>(0.866, 0.5, -0.5, 0.866) * (uv0 * hs)) - 0.5;
    let cell2 = fract(mat2x2<f32>(0.707, 0.707, -0.707, 0.707) * (uv0 * hs * 1.3)) - 0.5;
    let light = select(paper, cyan, c.b > c.r + 0.04);
    var fig = mix(ink, red, halftone(cell, (l - 0.15) / 0.13));
    fig = mix(fig, light, halftone(cell2, (l - 0.36) / 0.18));
    fig = mix(fig, ink, edge);
    fig = mix(fig, c, params.rows[0].w);
    // A bright slash of light crosses the figure every few seconds.
    let sweep_at = fract(t * 0.22) * 2.6 - 0.6;
    let sweep = smoothstep(0.05, 0.0, abs(uv.x + uv.y * 0.45 - sweep_at - 0.2)) * 0.55;
    fig = mix(fig, paper, sweep * step(0.3, l));

    // Behind the figure: a red echo and a cyan echo, offset and swaying, then ink and paper rims.
    let sway = vec2<f32>(sin(t * 1.7), cos(t * 1.3)) * 0.008;
    let echo_r = grown(uv - vec2<f32>(0.05, 0.03) - sway, 0.018);
    let echo_c = grown(uv + vec2<f32>(0.045, -0.018) + sway, 0.01) * 0.9;
    let rim_ink = grown(uv, 0.022);
    let rim_paper = grown(uv, 0.011);
    let m = cover(uv);
    var col = cyan;
    var a = echo_c;
    col = mix(col, red, echo_r);
    a = max(a, echo_r);
    col = mix(col, ink, rim_ink);
    a = max(a, rim_ink);
    col = mix(col, paper, rim_paper);
    col = mix(col, fig, m);

    // A star of light glints off the glasses now and then.
    let d = uv - vec2<f32>(0.615, 0.352);
    let pulse = pow(max(0.0, sin(t * 1.1)), 24.0);
    let spoke = exp(-abs(d.y) * 420.0) * exp(-abs(d.x) * 22.0) + exp(-abs(d.x) * 420.0) * exp(-abs(d.y) * 22.0);
    let glint = clamp((spoke + exp(-length(d) * 90.0)) * pulse, 0.0, 1.0);
    col = mix(col, paper, glint);
    a = max(a, glint);

    // A torn bottom edge where the photo ends, and the whole cut-out revealed from the left.
    let n4 = h21(vec2<f32>(floor(uv0.x * 19.0), 5.0)) * params.rows[2].y;
    let bottom = step(uv0.y, 0.985 - n4);
    let reveal_mask = step(uv0.x + uv0.y * 0.3, reveal * 1.4);
    return vec4<f32>(col, a * bottom * reveal_mask);
}
