#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
use bevy::mesh::Indices;
use bevy::render::render_resource::PrimitiveTopology;
use bevy::prelude::*;
use bevy::window::PresentMode;
use bevy::input::mouse::MouseMotion;
use bevy::window::{CursorGrabMode, CursorOptions};

fn main() {
    let _config_path = std::env::current_exe()
    .expect("failed to locate game executable")
    .parent()
    .expect("failed to locate game directory")
    .join("config.toml");
    let _config = sim::config::load_config(&_config_path)
    .unwrap_or_else(|_error| panic!("failed to load config: {}", _error));
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Industrialize".to_string(),
                resolution: (_config.graphics.width, _config.graphics.height).into(),
                resizable: true,
                present_mode: PresentMode::Mailbox,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (_spawn_planet, _spawn_camera, _spawn_light))
        .add_systems(Update, _fly_camera)
        .run();
}

fn _create_planet_mesh (_resolution: usize, _radius: f32) -> Mesh {
    let (_vertices, _indexes, _normals) = sim::planet_generator::_generate_planet(_resolution, _radius);

    let mut _mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );

    _mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, _vertices);
    _mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, _normals);
    _mesh.insert_indices(Indices::U32(_indexes));

    _mesh
}

fn _spawn_planet(
    mut _commands: Commands,
    mut _meshes: ResMut<Assets<Mesh>>,
    mut _materials: ResMut<Assets<StandardMaterial>>,
) {
    let _mesh = _create_planet_mesh(32, 5.0);
    let _material = StandardMaterial {
        base_color: Color::srgb(0.1, 0.4, 0.2),
        ..default()
    };

    let _mesh_handle = _meshes.add(_mesh);
    let _material_handle = _materials.add(_material);

    _commands.spawn((
        Mesh3d(_mesh_handle),
        MeshMaterial3d(_material_handle),
    ));
}

fn _spawn_camera(mut _commands: Commands) {
    _commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 0.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn _fly_camera(
    mut _camera: Query<&mut Transform, With<Camera3d>>,
    mut _cursor: Single<&mut CursorOptions, With<Window>>,
    _keyboard: Res<ButtonInput<KeyCode>>,
    _mouse: Res<ButtonInput<MouseButton>>,
    mut _motion: MessageReader<MouseMotion>,
    _time: Res<Time>,
    mut _rotation: Local<Vec2>,
) {
    if _mouse.just_pressed(MouseButton::Right) {
        _cursor.visible = false;
        _cursor.grab_mode = CursorGrabMode::Locked;
    }

    if _mouse.just_released(MouseButton::Right) {
        _cursor.visible = true;
        _cursor.grab_mode = CursorGrabMode::None;
    }

    let mut _delta = Vec2::ZERO;

    for _event in _motion.read() {
        if _mouse.pressed(MouseButton::Right) {
            _delta += _event.delta;
        }
    }

    if _mouse.pressed(MouseButton::Right) {
        _rotation.x -= _delta.x * 0.003;
        _rotation.y -= _delta.y * 0.003;
        _rotation.y = _rotation.y.clamp(-1.54, 1.54);

        for mut _transform in &mut _camera {
            _transform.rotation = Quat::from_euler(
                EulerRot::YXZ,
                _rotation.x,
                _rotation.y,
                0.0,
            );
        }
    }

    for mut _transform in &mut _camera {
        let mut _direction = Vec3::ZERO;
        let _forward = *_transform.forward();
        let _right = *_transform.right();

        if _keyboard.pressed(KeyCode::KeyW) {
            _direction += _forward;
        }
        if _keyboard.pressed(KeyCode::KeyS) {
            _direction -= _forward;
        }
        if _keyboard.pressed(KeyCode::KeyD) {
            _direction += _right;
        }
        if _keyboard.pressed(KeyCode::KeyA) {
            _direction -= _right;
        }
        if _keyboard.pressed(KeyCode::Space) {
            _direction += Vec3::Y;
        }
        if _keyboard.pressed(KeyCode::ControlLeft) {
            _direction -= Vec3::Y;
        }

        let _speed = if _keyboard.pressed(KeyCode::ShiftLeft) {
            30.0
        } else {
            10.0
        };

        if _direction != Vec3::ZERO {
            _transform.translation +=
                _direction.normalize() * _speed * _time.delta_secs();
        }
    }
}

fn _spawn_light(mut _commands: Commands) {
    _commands.spawn((
        PointLight {
            intensity: 1500000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 10.0, 10.0),
    ));
}