import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct pixel_post_settings {
    _pixel_size: f32,
    _color_levels: f32,
    _scanline_strength: f32,
    _vignette_strength: f32,
}

@group(0) @binding(2) var<uniform> settings: pixel_post_settings;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let dimensions = vec2<f32>(textureDimensions(screen_texture));
    let pixel_size = max(settings._pixel_size, 1.0);
    let pixel_origin = floor(in.uv * dimensions / pixel_size) * pixel_size;
    let snapped_uv = (pixel_origin + vec2<f32>(0.5, 0.5)) / dimensions;
    let sample_uv = clamp(snapped_uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    var color = textureSample(screen_texture, texture_sampler, sample_uv).rgb;

    if settings._color_levels > 1.0 {
        color = floor(color * settings._color_levels + vec3<f32>(0.5, 0.5, 0.5)) / settings._color_levels;
    }

    let scanline = 0.5 + 0.5 * cos(in.uv.y * dimensions.y * 3.14159265);
    let scanline_factor = 1.0 - settings._scanline_strength * (1.0 - scanline);
    color = color * scanline_factor;

    let centered_uv = (in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let vignette_distance = dot(centered_uv, centered_uv);
    let vignette = smoothstep(0.24, 1.25, vignette_distance) * settings._vignette_strength;
    color = color * (1.0 - vignette);

    return vec4<f32>(color, 1.0);
}
