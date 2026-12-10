// Text fill: the glyph's coverage with diagonal stripes or halftone instead of a flat colour.
struct Params { rows: array<vec4<f32>, 4>, }
@group(1) @binding(0) var<uniform> params: Params;
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// rows[0] = second colour (rgba); rows[1] = (mode, scale, time, mix)
fn material(in: MaterialInput) -> vec4<f32> {
    let cover = textureSample(image, image_sampler, clamp(in.image_uv, in.bounds.xy, in.bounds.zw)).a;
    let p = in.uv / max(params.rows[1].y, 0.001);
    var k = 0.0;
    if (params.rows[1].x < 0.5) {
        k = step(0.5, fract((p.x + p.y) * 0.5 - params.rows[1].z));
    } else {
        let cell = fract(mat2x2<f32>(0.707, 0.707, -0.707, 0.707) * p) - 0.5;
        k = smoothstep(0.32, 0.26, length(cell));
    }
    let c = mix(vec4<f32>(1.0, 1.0, 1.0, 1.0), params.rows[0], k * params.rows[1].w);
    return vec4<f32>(c.rgb, c.a * cover);
}
