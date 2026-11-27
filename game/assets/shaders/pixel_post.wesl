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

fn bayer_threshold(_cell: vec2<f32>) -> f32 {
    var _matrix = array<f32, 16>(
        0.0, 8.0, 2.0, 10.0,
        12.0, 4.0, 14.0, 6.0,
        3.0, 11.0, 1.0, 9.0,
        15.0, 7.0, 13.0, 5.0
    );

    let _x = u32(_cell.x) % 4u;
    let _y = u32(_cell.y) % 4u;

    return _matrix[_y * 4u + _x] / 16.0 - 0.5;
}

fn cell_color(_uv: vec2<f32>, _texel: vec2<f32>, _spread: f32) -> vec3<f32> {
    let _offset = _texel * _spread;

    var _sum = textureSample(screen_texture, texture_sampler, clamp(_uv, vec2<f32>(0.0), vec2<f32>(1.0))).rgb * 2.0;
    _sum += textureSample(screen_texture, texture_sampler, clamp(_uv + vec2<f32>(_offset.x, _offset.y), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    _sum += textureSample(screen_texture, texture_sampler, clamp(_uv + vec2<f32>(-_offset.x, _offset.y), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    _sum += textureSample(screen_texture, texture_sampler, clamp(_uv + vec2<f32>(_offset.x, -_offset.y), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
    _sum += textureSample(screen_texture, texture_sampler, clamp(_uv + vec2<f32>(-_offset.x, -_offset.y), vec2<f32>(0.0), vec2<f32>(1.0))).rgb;

    return _sum / 6.0;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let _dimensions = vec2<f32>(textureDimensions(screen_texture));
    let _texel = 1.0 / _dimensions;
    let _pixel_size = max(settings._pixel_size, 1.0);

    let _cell = floor(in.uv * _dimensions / _pixel_size);
    let _center_uv = (_cell * _pixel_size + vec2<f32>(_pixel_size * 0.5)) / _dimensions;

    var _color = cell_color(_center_uv, _texel, _pixel_size * 0.35);

    let _luma = dot(_color, vec3<f32>(0.299, 0.587, 0.114));
    _color = mix(vec3<f32>(_luma), _color, 0.72);
    _color = (_color - vec3<f32>(0.5)) * 1.12 + vec3<f32>(0.5);
    _color = max(_color, vec3<f32>(0.0));

    let _levels = max(settings._color_levels, 2.0);
    let _dither = bayer_threshold(_cell) / _levels;
    _color = floor((_color + vec3<f32>(_dither)) * _levels + vec3<f32>(0.5)) / _levels;
    _color = clamp(_color, vec3<f32>(0.0), vec3<f32>(1.0));

    let _row = floor(in.uv.y * _dimensions.y / _pixel_size);
    let _line = select(1.0, 1.0 - settings._scanline_strength, (u32(_row) % 2u) == 1u);
    _color = _color * _line;

    let _centered = (in.uv - vec2<f32>(0.5)) * 2.0;
    let _distance = dot(_centered, _centered);
    let _vignette = smoothstep(0.30, 1.35, _distance) * settings._vignette_strength;
    _color = _color * (1.0 - _vignette);

    return vec4<f32>(_color, 1.0);
}