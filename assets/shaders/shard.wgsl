// A shard of the frozen previous page: a triangle cut from its quad, with a bright rim and
// a shade that darkens it as it turns away.
struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// rows[0] = (a.x, a.y, b.x, b.y)  rows[1] = (c.x, c.y, rim, shade)  corners in the quad's uv
// rows[2] = (tint r, g, b, tint amount)

fn edge(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let e = b - a;
    return (p.x - a.x) * e.y - (p.y - a.y) * e.x;
}

fn material(in: MaterialInput) -> vec4<f32> {
    let a = params.rows[0].xy;
    let b = params.rows[0].zw;
    let c = params.rows[1].xy;
    let p = in.uv;
    let col = textureSample(image, image_sampler, clamp(in.image_uv, in.bounds.xy, in.bounds.zw));
    let s = sign(edge(c, a, b));
    let e0 = edge(p, a, b) * s / length(b - a);
    let e1 = edge(p, b, c) * s / length(c - b);
    let e2 = edge(p, c, a) * s / length(a - c);
    let d = min(e0, min(e1, e2));
    let w = fwidth(d);
    let inside = smoothstep(-w, w, d);
    let rim = smoothstep(w * 5.0, 0.0, d) * params.rows[1].z;
    var rgb = col.rgb * params.rows[1].w;
    rgb = mix(rgb, params.rows[2].rgb, params.rows[2].w);
    rgb = mix(rgb, vec3<f32>(1.0, 1.0, 1.0), rim);
    return vec4<f32>(rgb, inside);
}
