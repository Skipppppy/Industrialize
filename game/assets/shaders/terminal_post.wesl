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

fn sample_screen(_uv: vec2<f32>) -> vec3<f32> {
    return textureSample(screen_texture, texture_sampler, clamp_uv(_uv)).rgb;
}

fn hash_noise(_value: vec2<f32>) -> f32 {
    return fract(sin(dot(_value, vec2<f32>(12.9898, 78.233))) * 43758.5453);
}

@fragment
fn fragment(_in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let _uv = _in.uv;
    let _size = vec2<f32>(textureDimensions(screen_texture));
    let _texel = 1.0 / max(_size, vec2<f32>(1.0, 1.0));
    let _radius = max(settings._blur_offset, _texel.x * 1.5);

    let _red = sample_screen(_uv + vec2<f32>(_texel.x * 0.8, 0.0)).r;
    let _green = sample_screen(_uv).g;
    let _blue = sample_screen(_uv - vec2<f32>(_texel.x * 0.8, 0.0)).b;
    let _sharp = vec3<f32>(_red, _green, _blue);

    var _glow = vec3<f32>(0.0);
    var _total = 0.0;

    for (var _i: i32 = -3; _i <= 3; _i = _i + 1) {
        let _weight = exp(-f32(_i * _i) / 4.5);
        _glow += sample_screen(_uv + vec2<f32>(f32(_i) * _radius, 0.0)) * _weight;
        _total += _weight;
    }

    for (var _j: i32 = -2; _j <= 2; _j = _j + 1) {
        let _weight = exp(-f32(_j * _j) / 2.5);
        _glow += sample_screen(_uv + vec2<f32>(0.0, f32(_j) * _radius * 1.6)) * _weight;
        _total += _weight;
    }

    _glow = _glow / _total;

    var _color = _sharp + _glow * 0.85;
    _color = _color * settings._color.rgb;

    let _lines = select(_size.y * 0.5, settings._number, settings._number >= 8.0);
    let _scan = 0.5 + 0.5 * cos(_uv.y * _lines * 6.28318530);
    _color = _color * (1.0 - 0.16 * (1.0 - _scan));

    let _roll_speed = min(abs(settings._speed_lines), 10.0) * 0.02;
    let _band_position = fract(_uv.y - settings._time * _roll_speed);
    let _band = smoothstep(0.0, 0.12, _band_position) * (1.0 - smoothstep(0.12, 0.3, _band_position));
    _color = _color * (1.0 + _band * 0.06);

    let _flicker = 1.0 + 0.012 * sin(settings._time * 55.0) + 0.008 * sin(settings._time * 13.0);
    _color = _color * _flicker;

    let _grain = hash_noise(_uv * _size + vec2<f32>(settings._time * 37.0, settings._time * 11.0)) - 0.5;
    _color = _color + settings._color.rgb * _grain * 0.018;

    let _centered = (_uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let _distance = dot(_centered, _centered);
    let _vignette = smoothstep(0.35, 1.5, _distance) * 0.45;
    _color = _color * (1.0 - _vignette);

    return vec4<f32>(max(_color, vec3<f32>(0.0)), 1.0);
}