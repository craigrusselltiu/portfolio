// Flat polygons from the site's batches. uv.y carries the distance to the outer edge in layer
// units; numbers[0].x is window pixels per layer unit, so the edge fades over one pixel.
fn mesh(in: MeshInput) -> vec4<f32> {
    let px = fowlr_view.numbers[0].x;
    let a = clamp(in.uv.y * px, 0.0, 1.0);
    return vec4<f32>(in.color.rgb, in.color.a * a);
}
