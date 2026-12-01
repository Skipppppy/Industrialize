use bevy::core_pipeline::Core2d;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::upscaling::upscaling;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::shader::ShaderRef;
use bevy::ui::widget::TextShadow;
use bevy::ui_render::ui_pass;
use bevy::window::{PresentMode, PrimaryWindow};

use crate::AppState;
use crate::main_menu::terminalroot;

#[derive(Resource, Clone)]
pub(crate) struct graphics_options {
    _fps_mode: usize,
    _antialiasing: usize,
    _resolution: usize,
    _pixel_scale: usize,
    _color_depth: usize,
    _scanlines: usize,
    _vignette: usize,
}

impl Default for graphics_options {
    fn default() -> Self {
        Self {
            _fps_mode: 1,
            _antialiasing: 2,
            _resolution: 0,
            _pixel_scale: 1,
            _color_depth: 2,
            _scanlines: 1,
            _vignette: 1,
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct bios_menu_state {
    pub(crate) _open: bool,
    _selected: usize,
    _editing: bool,
    _just_opened: bool,
}

impl bios_menu_state {
    pub(crate) fn open(&mut self) {
        self._open = true;
        self._selected = 0;
        self._editing = false;
        self._just_opened = true;
    }
}

#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct pixel_post_settings {
    _pixel_size: f32,
    _color_levels: f32,
    _scanline_strength: f32,
    _vignette_strength: f32,
}

impl Default for pixel_post_settings {
    fn default() -> Self {
        Self {
            _pixel_size: 2.0,
            _color_levels: 32.0,
            _scanline_strength: 0.08,
            _vignette_strength: 0.12,
        }
    }
}

impl FullscreenMaterial for pixel_post_settings {
    fn fragment_shader() -> ShaderRef {
        "shaders/pixel_post.wesl".into()
    }
}

#[derive(Component, Clone, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct terminal_shader_settings {
    _number: f32,
    _speed_lines: f32,
    _time: f32,
    _color: Vec4,
    _bloom_strength: f32,
    _bloom_threshold: f32,
    _bloom_radius: f32,
}

impl Default for terminal_shader_settings {
    fn default() -> Self {
        Self {
            _number: 200.0,
            _speed_lines: 0.001,
            _time: 0.0,
            _color: Vec4::ONE,
            _bloom_strength: 4.5,
            _bloom_threshold: 0.24,
            _bloom_radius: 1.0,
        }
    }
}

impl FullscreenMaterial for terminal_shader_settings {
    fn fragment_shader() -> ShaderRef {
        "shaders/terminal_post.wesl".into()
    }

    fn schedule() -> impl bevy::ecs::schedule::ScheduleLabel + Clone {
        Core2d
    }

    fn schedule_configs(
        _system: bevy::ecs::schedule::ScheduleConfigs<
            Box<dyn bevy::ecs::system::System<Out = (), In = ()>>,
        >,
    ) -> bevy::ecs::schedule::ScheduleConfigs<Box<dyn bevy::ecs::system::System<Out = (), In = ()>>>
    {
        _system.after(ui_pass).before(upscaling)
    }
}

fn update_terminal_shader_time(
    _time: Res<Time>,
    mut _effects: Query<&mut terminal_shader_settings>,
) {
    for mut _effect in &mut _effects {
        _effect._time = _time.elapsed_secs();
    }
}

#[derive(Component)]
struct bios_root;

#[derive(Component)]
struct bios_text;

pub(crate) struct graphics_plugin;

impl Plugin for graphics_plugin {
    fn build(&self, _app: &mut App) {
        _app.add_plugins((
            FullscreenMaterialPlugin::<pixel_post_settings>::default(),
            FullscreenMaterialPlugin::<terminal_shader_settings>::default(),
        ))
        .init_resource::<graphics_options>()
        .init_resource::<bios_menu_state>()
        .add_systems(OnEnter(AppState::Menu), spawn_bios_menu)
        .add_systems(Update, update_terminal_shader_time)
        .add_systems(
            Update,
            (
                handle_bios_keyboard,
                update_bios_visibility,
                update_bios_text,
                apply_graphics_settings,
            )
                .chain(),
        );
    }
}

fn spawn_bios_menu(
    mut _commands: Commands,
    _asset_server: Res<AssetServer>,
    mut _menu: ResMut<bios_menu_state>,
) {
    _menu._open = false;
    _menu._selected = 0;
    _menu._editing = false;
    _menu._just_opened = false;

    let _font: Handle<Font> = _asset_server.load("fonts/Terminus.ttf");

    _commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.0, 0.0, 0.0)),
            Visibility::Hidden,
            GlobalZIndex(10000),
            Pickable::IGNORE,
            bios_root,
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|_root| {
            _root
                .spawn((
                    Node {
                        width: Val::Auto,
                        height: Val::Auto,
                        max_width: percent(95),
                        max_height: percent(90),
                        padding: UiRect::all(px(10)),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(Color::BLACK),
                    Pickable::IGNORE,
                ))
                .with_children(|_panel| {
                    _panel.spawn((
                        Text::new(""),
                        TextFont {
                            font: FontSource::Handle(_font),
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::LinearRgba(LinearRgba::new(0.28, 1.65, 0.4, 1.0))),
                        TextShadow {
                            offset: Vec2::new(1.0, 0.5),
                            color: Color::srgba(0.08, 1.0, 0.16, 0.75),
                        },
                        TextLayout::no_wrap(),
                        Pickable::IGNORE,
                        bios_text,
                    ));
                });
        });
}

fn handle_bios_keyboard(
    _keys: Res<ButtonInput<KeyCode>>,
    mut _menu: ResMut<bios_menu_state>,
    mut _options: ResMut<graphics_options>,
) {
    if !_menu._open {
        return;
    }

    if _menu._just_opened {
        _menu._just_opened = false;
        return;
    }

    if _keys.just_pressed(KeyCode::Escape) {
        if _menu._editing {
            _menu._editing = false;
        } else {
            _menu._open = false;
        }
        return;
    }

    if _menu._editing {
        if _keys.just_pressed(KeyCode::Enter) || _keys.just_pressed(KeyCode::NumpadEnter) {
            _menu._editing = false;
            return;
        }

        let _direction = if _keys.just_pressed(KeyCode::ArrowRight)
            || _keys.just_pressed(KeyCode::ArrowDown)
        {
            1isize
        } else if _keys.just_pressed(KeyCode::ArrowLeft) || _keys.just_pressed(KeyCode::ArrowUp) {
            -1isize
        } else {
            0isize
        };

        if _direction != 0 {
            match _menu._selected {
                0 => cycle_index(&mut _options._fps_mode, 2, _direction),
                1 => cycle_index(&mut _options._antialiasing, 4, _direction),
                2 => cycle_index(&mut _options._resolution, 4, _direction),
                3 => cycle_index(&mut _options._pixel_scale, 5, _direction),
                4 => cycle_index(&mut _options._color_depth, 5, _direction),
                5 => cycle_index(&mut _options._scanlines, 4, _direction),
                6 => cycle_index(&mut _options._vignette, 4, _direction),
                _ => {}
            }
        }

        return;
    }

    if _keys.just_pressed(KeyCode::ArrowLeft) {
        if _menu._selected % 4 > 0 {
            _menu._selected -= 1;
        }
    }

    if _keys.just_pressed(KeyCode::ArrowRight) {
        if _menu._selected % 4 < 3 && _menu._selected + 1 < 7 {
            _menu._selected += 1;
        }
    }

    if _keys.just_pressed(KeyCode::ArrowUp) {
        if _menu._selected >= 4 {
            _menu._selected -= 4;
        }
    }

    if _keys.just_pressed(KeyCode::ArrowDown) {
        if _menu._selected + 4 < 7 {
            _menu._selected += 4;
        } else if _menu._selected < 4 && _menu._selected + 4 >= 7 {
            _menu._selected = 6;
        }
    }

    if _keys.just_pressed(KeyCode::Enter) || _keys.just_pressed(KeyCode::NumpadEnter) {
        _menu._editing = true;
    }
}

fn cycle_index(_index: &mut usize, _length: usize, _direction: isize) {
    if _direction > 0 {
        *_index = (*_index + 1) % _length;
    } else if _direction < 0 {
        *_index = (*_index + _length - 1) % _length;
    }
}

fn update_bios_visibility(
    _menu: Res<bios_menu_state>,
    mut _bios_roots: Query<&mut Visibility, With<bios_root>>,
    mut _terminal_roots: Query<&mut Visibility, (With<terminalroot>, Without<bios_root>)>,
) {
    let _bios_visibility = if _menu._open {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    let _terminal_visibility = if _menu._open {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };

    for mut _root in &mut _bios_roots {
        *_root = _bios_visibility;
    }

    for mut _root in &mut _terminal_roots {
        *_root = _terminal_visibility;
    }
}

fn update_bios_text(
    _menu: Res<bios_menu_state>,
    _options: Res<graphics_options>,
    mut _texts: Query<&mut Text, With<bios_text>>,
) {
    let _fps_values = ["VSYNC", "UNLIMITED"];
    let _aa_values = ["OFF", "2X", "4X", "8X"];
    let _resolution_values = ["1280x720", "1600x900", "1920x1080", "2560x1440"];
    let _pixel_values = ["OFF", "2X", "3X", "4X", "6X"];
    let _depth_values = ["FULL", "64", "32", "16", "8"];
    let _scanline_values = ["OFF", "LOW", "MED", "HIGH"];
    let _vignette_values = ["OFF", "LOW", "MED", "HIGH"];

    let _items = [
        ("FPS", _fps_values[_options._fps_mode]),
        ("ANTI-ALIASING", _aa_values[_options._antialiasing]),
        ("RESOLUTION", _resolution_values[_options._resolution]),
        ("PIXEL SCALE", _pixel_values[_options._pixel_scale]),
        ("COLOR DEPTH", _depth_values[_options._color_depth]),
        ("SCANLINES", _scanline_values[_options._scanlines]),
        ("VIGNETTE", _vignette_values[_options._vignette]),
    ];

    let mut _widths = [0usize; 4];

    for (_index, (_name, _value)) in _items.iter().enumerate() {
        let _content = format!("  {} [{}*]", _name, _value);
        let _column = _index % 4;
        _widths[_column] = _widths[_column].max(_content.chars().count());
    }

    let _row_count = (_items.len() + 3) / 4;
    let _inner_width = _widths.iter().sum::<usize>() + 6;
    let _border = format!("+{}+", "-".repeat(_inner_width));

    let _cell = |_index: usize, _width: usize| -> String {
        if _index >= _items.len() {
            return " ".repeat(_width);
        }

        let (_name, _value) = _items[_index];
        let _marker = if _menu._selected == _index { ">" } else { " " };
        let _value_text = if _menu._selected == _index && _menu._editing {
            format!("[{}*]", _value)
        } else {
            format!("[{}]", _value)
        };

        let _content = format!("{} {} {}", _marker, _name, _value_text);
        let _padding = _width.saturating_sub(_content.chars().count());
        format!("{}{}", _content, " ".repeat(_padding))
    };

    let mut _output = String::new();
    _output.push_str(&_border);
    _output.push('\n');

    for _row in 0.._row_count {
        _output.push('|');

        for _column in 0..4 {
            let _index = _row * 4 + _column;
            _output.push_str(&_cell(_index, _widths[_column]));

            if _column < 3 {
                _output.push_str("  ");
            }
        }

        _output.push('|');
        _output.push('\n');
    }

    _output.push_str(&_border);

    for mut _text in &mut _texts {
        if _text.0 != _output {
            _text.0 = _output.clone();
        }
    }
}

fn apply_graphics_settings(
    mut _commands: Commands,
    _options: Res<graphics_options>,
    mut _window: Single<&mut Window, With<PrimaryWindow>>,
    mut _cameras: Query<
        (Entity, Option<&mut Msaa>, Option<&mut pixel_post_settings>),
        With<Camera3d>,
    >,
    mut _last_resolution: Local<Option<usize>>,
) {
    _window.present_mode = if _options._fps_mode == 0 {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };

    if *_last_resolution != Some(_options._resolution) {
        let (_width, _height) = match _options._resolution {
            0 => (1280.0, 720.0),
            1 => (1600.0, 900.0),
            2 => (1920.0, 1080.0),
            _ => (2560.0, 1440.0),
        };
        _window.resolution.set(_width, _height);
        *_last_resolution = Some(_options._resolution);
    }

    let _msaa = match _options._antialiasing {
        0 => Msaa::Off,
        1 => Msaa::Sample2,
        2 => Msaa::Sample4,
        _ => Msaa::Sample8,
    };

    let _pixel_sizes = [1.0, 2.0, 3.0, 4.0, 6.0];
    let _color_levels = [0.0, 64.0, 32.0, 16.0, 8.0];
    let _scanline_strengths = [0.0, 0.08, 0.16, 0.28];
    let _vignette_strengths = [0.0, 0.12, 0.24, 0.38];

    let _post_settings = pixel_post_settings {
        _pixel_size: _pixel_sizes[_options._pixel_scale],
        _color_levels: _color_levels[_options._color_depth],
        _scanline_strength: _scanline_strengths[_options._scanlines],
        _vignette_strength: _vignette_strengths[_options._vignette],
    };

    for (_entity, _current_msaa, _current_post) in &mut _cameras {
        if let Some(mut _current_msaa) = _current_msaa {
            if *_current_msaa != _msaa {
                *_current_msaa = _msaa;
            }
        } else {
            _commands.entity(_entity).insert(_msaa);
        }

        if let Some(mut _current_post) = _current_post {
            *_current_post = _post_settings;
        } else {
            _commands.entity(_entity).insert(_post_settings);
        }
    }
}
