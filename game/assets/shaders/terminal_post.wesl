import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct terminal_shader_settings {
    _blur_offset: f32,
    _number: f32,
    _speed_lines: f32,
    _time: f32,
    _color: vec4<f32>,
}

@group(0) @binding(2) var<uniform> settings: terminal_shader_settings;

fn clamp_uv(_uv: vec2<f32>) -> vec2<f32> {
    return clamp(_uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
}

@fragment
fn fragment(_in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let _uv = _in.uv;
    let _size = vec2<f32>(textureDimensions(screen_texture));
    let _texel = 1.0 / max(_size, vec2<f32>(1.0, 1.0));
    let _blur = max(settings._blur_offset, 0.0);
    let _drift = settings._time * settings._speed_lines;

    let _center = textureSample(screen_texture, texture_sampler, clamp_uv(_uv)).rgb;
    let _red_sample = textureSample(
        screen_texture,
        texture_sampler,
        clamp_uv(_uv + vec2<f32>(_blur, _drift * _texel.y))
    ).r;
    let _blue_sample = textureSample(
        screen_texture,
        texture_sampler,
        clamp_uv(_uv - vec2<f32>(_blur * 4.0, _drift * _texel.y))
    ).b;

    var _color = vec3<f32>(
        (_center.r + _red_sample) * 0.5,
        _center.g,
        (_center.b + _blue_sample) * 0.5
    );

    _color *= settings._color.rgb;

    let _frequency = max(settings._number, 1.0);
    let _line_phase = fract(_uv.y * _frequency + _drift * _frequency);
    let _checker = select(0.2, 0.7, _line_phase >= 0.5);
    let _checker_mix = mix(1.0, _checker, 0.15);
    _color *= _checker_mix;

    return vec4<f32>(_color, 1.0);
}
