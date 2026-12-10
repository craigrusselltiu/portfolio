// The photo, inked: posterised into ink, red, cyan and paper, with halftone in the mid
// tones, dark edge lines, and a torn, slanted frame.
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

// The photo is taken from above, looking up; turned over, the subject faces the viewer.
fn photo(uv: vec2<f32>) -> vec3<f32> {
    return textureSample(image, image_sampler, clamp(vec2<f32>(1.0) - uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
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
    let c = photo(uv);
    // The subject stays bright; the arcade around it falls back into the ink.
    let away = smoothstep(0.1, 0.32, length(uv - focus - drift));
    let l = luma(c) * params.rows[2].w * (1.0 - 0.4 * away);
    let lx = luma(photo(uv + vec2<f32>(px.x * 1.5, 0.0)));
    let ly = luma(photo(uv + vec2<f32>(0.0, px.y * 1.5)));
    let edge = smoothstep(0.1, 0.26, abs(luma(c) - lx) + abs(luma(c) - ly)) * params.rows[2].z * (1.0 - away * 0.6);

    let ink = vec3<f32>(0.035, 0.035, 0.05);
    let red = vec3<f32>(1.0, 0.11, 0.26);
    let cyan = vec3<f32>(0.21, 0.83, 0.80);
    let paper = vec3<f32>(0.96, 0.94, 0.89);

    // Two halftone ramps: ink into red, then red into paper (or cyan where the photo is cool).
    let hs = params.rows[1].w;
    let cell = fract(mat2x2<f32>(0.866, 0.5, -0.5, 0.866) * (uv0 * hs)) - 0.5;
    let cell2 = fract(mat2x2<f32>(0.707, 0.707, -0.707, 0.707) * (uv0 * hs * 1.3)) - 0.5;
    let light = select(paper, cyan, c.b > c.r + 0.04);
    var col = mix(ink, red, halftone(cell, (l - 0.15) / 0.13));
    col = mix(col, light, halftone(cell2, (l - 0.36) / 0.18));
    col = mix(col, ink, edge);
    col = mix(col, c, params.rows[0].w);

    // Torn slanted frame: a parallelogram with a noisy rim, revealed from the left.
    let lean = params.rows[2].x;
    let jag = params.rows[2].y;
    let x = uv0.x - lean * (0.5 - uv0.y);
    let n1 = h21(vec2<f32>(floor(uv0.y * 26.0), 7.0)) * jag;
    let n2 = h21(vec2<f32>(floor(uv0.y * 31.0), 9.0)) * jag;
    let n3 = h21(vec2<f32>(floor(uv0.x * 23.0), 4.0)) * jag;
    let n4 = h21(vec2<f32>(floor(uv0.x * 19.0), 5.0)) * jag;
    let inside = step(0.04 + n1, x) * step(x, 0.96 - n2) * step(0.03 + n3, uv0.y) * step(uv0.y, 0.97 - n4);
    let sweep = step(uv0.x + uv0.y * 0.3, reveal * 1.4);
    let a = inside * sweep;
    return vec4<f32>(col, a);
}
