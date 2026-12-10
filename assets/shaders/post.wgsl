// The final pass: chromatic split on impacts, film grain, vignette, a white flash, and the
// x-ray view that shows the page as the engine's blueprint.
struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// rows[0] = (time, aberration, flash, grain)
// rows[1] = (xray 0..1, invert, shake.x, shake.y)
// rows[2] = (aspect, rewind 0..1, 0, 0)

fn h21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn material(in: MaterialInput) -> vec4<f32> {
    let t = params.rows[0].x;
    let ab = params.rows[0].y;
    let rewind = params.rows[2].y;
    var uv = in.uv + params.rows[1].zw;
    // Rewind wobbles the picture like a tape.
    uv.x += sin(uv.y * 90.0 + t * 40.0) * 0.002 * rewind;
    uv.x += (h21(vec2<f32>(floor(uv.y * 60.0), floor(t * 24.0))) - 0.5) * 0.012 * rewind * step(0.8, h21(vec2<f32>(floor(uv.y * 13.0), floor(t * 9.0))));
    let dir = (uv - 0.5) * ab;
    let r = textureSample(image, image_sampler, clamp(uv + dir, vec2<f32>(0.0), vec2<f32>(1.0))).r;
    let g = textureSample(image, image_sampler, clamp(uv, vec2<f32>(0.0), vec2<f32>(1.0))).g;
    let b = textureSample(image, image_sampler, clamp(uv - dir, vec2<f32>(0.0), vec2<f32>(1.0))).b;
    var col = vec3<f32>(r, g, b);

    // X-ray: luminance edges as cyan lines on a blueprint grid.
    let xr = params.rows[1].x;
    let size = vec2<f32>(textureDimensions(image));
    let px = 1.0 / size;
    let l0 = dot(col, vec3<f32>(0.299, 0.587, 0.114));
    let l1 = dot(textureSample(image, image_sampler, clamp(uv + vec2<f32>(px.x * 1.5, 0.0), vec2<f32>(0.0), vec2<f32>(1.0))).rgb, vec3<f32>(0.299, 0.587, 0.114));
    let l2 = dot(textureSample(image, image_sampler, clamp(uv + vec2<f32>(0.0, px.y * 1.5), vec2<f32>(0.0), vec2<f32>(1.0))).rgb, vec3<f32>(0.299, 0.587, 0.114));
    let e = smoothstep(0.03, 0.15, abs(l0 - l1) + abs(l0 - l2));
    let gp = uv * vec2<f32>(params.rows[2].x, 1.0) * 24.0;
    let gl = max(step(0.96, fract(gp.x)), step(0.96, fract(gp.y)));
    let gp2 = uv * vec2<f32>(params.rows[2].x, 1.0) * 120.0;
    let gl2 = max(step(0.93, fract(gp2.x)), step(0.93, fract(gp2.y)));
    var bp = vec3<f32>(0.02, 0.06, 0.12) + vec3<f32>(0.05, 0.25, 0.35) * gl * 0.5 + vec3<f32>(0.03, 0.1, 0.15) * gl2 * 0.25;
    bp = mix(bp, vec3<f32>(0.4, 1.0, 0.95), e);
    bp += vec3<f32>(0.1, 0.35, 0.4) * l0 * 0.35;
    let scan = step(0.5, fract(uv.y * size.y * 0.25 + t * 2.0));
    bp *= 0.92 + 0.08 * scan;
    col = mix(col, bp, xr);

    col = mix(col, vec3<f32>(1.0) - col, params.rows[1].y);
    let grain = h21(uv * size + fract(t * 61.0) * 100.0) - 0.5;
    col += grain * params.rows[0].w;
    col = mix(col, vec3<f32>(1.0, 0.98, 0.95), params.rows[0].z);
    // Rewind tints the picture toward tape blue.
    col = mix(col, col * vec3<f32>(0.7, 0.9, 1.15) + vec3<f32>(0.0, 0.02, 0.06), rewind * 0.6);
    return vec4<f32>(col, 1.0);
}
