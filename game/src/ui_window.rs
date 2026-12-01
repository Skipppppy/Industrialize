use crate::console::console_state;
use crate::inventory::ui_mode_state;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::PrimaryWindow;

#[derive(Component)]
pub(crate) struct ui_window {
    _position: Vec2,
    _size: Vec2,
    _dragging: bool,
    _drag_offset: Vec2,
}

#[derive(Component)]
pub(crate) struct ui_window_header {
    _window: Entity,
}

pub(crate) fn spawn_window(
    _commands: &mut Commands,
    _position: Vec2,
    _size: Vec2,
    _z_index: i32,
    _visible: bool,
) -> (Entity, Entity) {
    let _window = _commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(_position.x),
                top: px(_position.y),
                width: px(_size.x),
                height: px(_size.y),
                flex_direction: FlexDirection::Column,
                display: if _visible {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 1.0)),
            GlobalZIndex(_z_index),
            Pickable::IGNORE,
            ui_window {
                _position,
                _size,
                _dragging: false,
                _drag_offset: Vec2::ZERO,
            },
        ))
        .id();

    let mut _content = Entity::PLACEHOLDER;

    _commands.entity(_window).with_children(|_children| {
        _children.spawn((
            Node {
                width: percent(100),
                height: px(14),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            RelativeCursorPosition::default(),
            ui_window_header { _window },
        ));

        _content = _children
            .spawn((Node {
                width: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(8)),
                ..default()
            },))
            .id();
    });

    (_window, _content)
}

pub(crate) fn drag_windows(
    _mouse: Res<ButtonInput<MouseButton>>,
    _ui_mode: Res<ui_mode_state>,
    _console: Res<console_state>,
    _primary: Query<&Window, With<PrimaryWindow>>,
    _headers: Query<(&RelativeCursorPosition, &ui_window_header)>,
    mut _windows: Query<(&mut Node, &mut ui_window)>,
) {
    let _enabled = _ui_mode._enabled && !_console.open && !_console.suppress_player_input;

    if !_enabled {
        for (_, mut _window) in &mut _windows {
            _window._dragging = false;
        }
        return;
    }

    let _cursor = _primary
        .iter()
        .next()
        .and_then(|_window| _window.cursor_position());

    if _mouse.just_pressed(MouseButton::Left) {
        if let Some(_cursor) = _cursor {
            for (_header, _data) in &_headers {
                if !_header.cursor_over {
                    continue;
                }

                if let Ok((_, mut _window)) = _windows.get_mut(_data._window) {
                    _window._dragging = true;
                    _window._drag_offset = _cursor - _window._position;
                    break;
                }
            }
        }
    }

    if _mouse.pressed(MouseButton::Left) {
        let (Some(_cursor), Some(_primary_window)) = (_cursor, _primary.iter().next()) else {
            return;
        };

        let _window_size = Vec2::new(_primary_window.width(), _primary_window.height());

        for (mut _node, mut _window) in &mut _windows {
            if !_window._dragging {
                continue;
            }

            let _max = (_window_size - _window._size).max(Vec2::ZERO);

            _window._position = (_cursor - _window._drag_offset).clamp(Vec2::ZERO, _max);

            _node.left = px(_window._position.x);
            _node.top = px(_window._position.y);
        }
    }

    if _mouse.just_released(MouseButton::Left) {
        for (_, mut _window) in &mut _windows {
            _window._dragging = false;
        }
    }
}
