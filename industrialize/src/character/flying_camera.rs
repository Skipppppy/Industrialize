use bevy::input::mouse::{MouseButton, MouseMotion};
use bevy::math::EulerRot;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

#[derive(Component)]
pub struct flying_camera {
    _yaw: f32,
    _pitch: f32,
}

pub fn _spawn_flying_camera(mut _commands: Commands) {
    _commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 10.0, 20.0),
        flying_camera {
            _yaw: 0.0,
            _pitch: -0.4,
        },
    ));
}

pub fn _update_cursor(
    _keyboard: Res<ButtonInput<KeyCode>>,
    _mouse: Res<ButtonInput<MouseButton>>,
    mut _cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let Ok(mut _cursor) = _cursor.single_mut() else {
        return;
    };

    if _keyboard.just_pressed(KeyCode::Escape) {
        _cursor.grab_mode = CursorGrabMode::None;
        _cursor.visible = true;
    }

    if _mouse.just_pressed(MouseButton::Left) {
        _cursor.grab_mode = CursorGrabMode::Locked;
        _cursor.visible = false;
    }
}

pub fn _move_flying_camera(
    _keyboard: Res<ButtonInput<KeyCode>>,
    mut _mouse_motion: MessageReader<MouseMotion>,
    _time: Res<Time>,
    _cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut _cameras: Query<(&mut Transform, &mut flying_camera)>,
) {
    let Ok(_cursor) = _cursor.single() else {
        return;
    };

    if _cursor.grab_mode != CursorGrabMode::Locked {
        return;
    }

    let _mouse_delta = _mouse_motion
        .read()
        .fold(Vec2::ZERO, |_total, _event| _total + _event.delta);

    let _delta = _time.delta_secs();

    for (mut _transform, mut _camera) in &mut _cameras {
        _camera._yaw -= _mouse_delta.x * 0.002;
        _camera._pitch -= _mouse_delta.y * 0.002;
        _camera._pitch = _camera._pitch.clamp(-1.55, 1.55);

        _transform.rotation = Quat::from_euler(EulerRot::YXZ, _camera._yaw, _camera._pitch, 0.0);

        let mut _direction = Vec3::ZERO;

        let _forward = _transform.rotation * Vec3::NEG_Z;
        let _right = _transform.rotation * Vec3::X;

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

        if _direction.length_squared() > 0.0 {
            let _speed = if _keyboard.pressed(KeyCode::ShiftLeft) {
                60.0
            } else {
                15.0
            };

            _transform.translation += _direction.normalize() * _speed * _delta;
        }
    }
}
