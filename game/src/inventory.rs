use crate::AppState;
use crate::console::console_state;
use crate::items::{item_registry_resource, item_spawn_queue, world_item};
use crate::player_controller::{player_body, player_update};
use crate::ui_window;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::ui_widgets::ScrollArea;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use sim::items::{item_instance, item_slot_type};

const _pickup_distance: f32 = 4.0;
const _pickup_alignment: f32 = 0.55;
const _slot_size: f32 = 80.0;
const _slot_pulse: f32 = 0.18;
const _drag_preview_size: f32 = 64.0;
const _nearby_radius: f32 = 30.0;
const _nearby_refresh_interval: f32 = 0.2;
const _nearby_panel_width: f32 = 440.0;
const _nearby_panel_height: f32 = 360.0;

#[derive(Resource)]
pub(crate) struct inventory_state {
    pub _hands: [Option<item_instance>; 2],
    pub _main_hand: usize,
    pub _accessories: [Option<item_instance>; 12],
}

impl Default for inventory_state {
    fn default() -> Self {
        Self {
            _hands: [None, None],
            _main_hand: 1,
            _accessories: std::array::from_fn(|_| None),
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct ui_mode_state {
    pub _enabled: bool,
}

#[derive(Resource, Default)]
pub(crate) struct inventory_drag_state {
    pub _item: Option<item_instance>,
    pub _source: Option<usize>,
    pub _world_entity: Option<Entity>,
}

#[derive(Resource, Default)]
struct nearby_items_state {
    _open: bool,
    _dirty: bool,
}

#[derive(Component)]
struct hand_ui_root;

#[derive(Component)]
struct hand_slot_visual {
    _index: usize,
    _last_identity: Option<String>,
    _pulse: f32,
}

#[derive(Component)]
struct hand_slot_icon {
    _index: usize,
    _path: Option<String>,
}

#[derive(Component)]
struct hand_drag_preview {
    _path: Option<String>,
}

#[derive(Component)]
struct nearby_items_window;

#[derive(Component)]
struct nearby_items_list;

#[derive(Component)]
struct nearby_item_row {
    _entity: Entity,
    _instance: item_instance,
}

pub struct inventory_plugin;

impl Plugin for inventory_plugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<inventory_state>()
            .init_resource::<ui_mode_state>()
            .init_resource::<inventory_drag_state>()
            .init_resource::<nearby_items_state>()
            .add_systems(OnEnter(AppState::Planet), spawn_hand_ui)
            .add_systems(
                Update,
                (toggle_ui_mode, nearby_items_input, ui_window::drag_windows)
                    .chain()
                    .before(player_update)
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                Update,
                apply_cursor_mode
                    .after(player_update)
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                Update,
                (
                    inventory_input,
                    inventory_mouse_drag,
                    update_drag_preview,
                    update_nearby_items,
                    update_hand_ui,
                )
                    .chain()
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(OnExit(AppState::Planet), reset_ui_mode);
    }
}

fn reset_ui_mode(
    mut _ui_mode: ResMut<ui_mode_state>,
    mut _inventory: ResMut<inventory_state>,
    mut _drag: ResMut<inventory_drag_state>,
    mut _nearby: ResMut<nearby_items_state>,
) {
    _ui_mode._enabled = false;
    _nearby._open = false;
    _nearby._dirty = true;

    if let Some(_item) = _drag._item.take() {
        if let Some(_source) = _drag._source.take() {
            _inventory._hands[_source] = Some(_item);
        }
    }

    _drag._source = None;
    _drag._world_entity = None;
}

fn toggle_ui_mode(
    _keys: Res<ButtonInput<KeyCode>>,
    mut _ui_mode: ResMut<ui_mode_state>,
    _console: Res<console_state>,
) {
    if _console.open || _console.suppress_player_input {
        return;
    }

    if _keys.just_pressed(KeyCode::KeyF) {
        _ui_mode._enabled = !_ui_mode._enabled;
    }
}

fn nearby_items_input(
    _keys: Res<ButtonInput<KeyCode>>,
    _ui_mode: Res<ui_mode_state>,
    _console: Res<console_state>,
    mut _nearby: ResMut<nearby_items_state>,
) {
    if !_ui_mode._enabled {
        if _nearby._open {
            _nearby._open = false;
            _nearby._dirty = true;
        }

        return;
    }

    if _console.open || _console.suppress_player_input {
        return;
    }

    if _keys.just_pressed(KeyCode::KeyT) {
        _nearby._open = !_nearby._open;
        _nearby._dirty = true;
    }
}

fn apply_cursor_mode(
    _ui_mode: Res<ui_mode_state>,
    _console: Res<console_state>,
    mut _cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let _visible = _ui_mode._enabled || _console.open || _console.suppress_player_input;

    let _grab_mode = if _visible {
        CursorGrabMode::None
    } else {
        CursorGrabMode::Locked
    };

    if _cursor.visible != _visible {
        _cursor.visible = _visible;
    }

    if _cursor.grab_mode != _grab_mode {
        _cursor.grab_mode = _grab_mode;
    }
}

fn spawn_hand_ui(
    mut _commands: Commands,
    _asset_server: Res<AssetServer>,
    _windows: Query<&Window, With<PrimaryWindow>>,
) {
    let _cell_texture: Handle<Image> = _asset_server.load("textures/ui/cell.png");

    _commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(48),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Row,
                column_gap: px(38),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(10),
            hand_ui_root,
            DespawnOnExit(AppState::Planet),
        ))
        .with_children(|_row| {
            for _index in 0..2 {
                _row.spawn((
                    Node {
                        width: px(_slot_size),
                        height: px(_slot_size),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    ImageNode::new(_cell_texture.clone()),
                    RelativeCursorPosition::default(),
                    hand_slot_visual {
                        _index,
                        _last_identity: None,
                        _pulse: 0.0,
                    },
                ))
                .with_children(|_cell| {
                    _cell.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(15),
                            right: px(15),
                            top: px(15),
                            bottom: px(15),
                            ..default()
                        },
                        ImageNode::default(),
                        Visibility::Hidden,
                        hand_slot_icon {
                            _index,
                            _path: None,
                        },
                        Pickable::IGNORE,
                    ));
                });
            }
        });

    _commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(_drag_preview_size),
            height: px(_drag_preview_size),
            display: Display::None,
            ..default()
        },
        ImageNode::default(),
        hand_drag_preview { _path: None },
        GlobalZIndex(30),
        Pickable::IGNORE,
        DespawnOnExit(AppState::Planet),
    ));

    let _screen_size = _windows
        .iter()
        .next()
        .map(|_window| Vec2::new(_window.width(), _window.height()))
        .unwrap_or(Vec2::new(1280.0, 720.0));

    let _window_position = Vec2::new(
        (_screen_size.x - _nearby_panel_width) * 0.5,
        (_screen_size.y - _nearby_panel_height) * 0.5,
    );

    let (_window, _content) = ui_window::spawn_window(
        &mut _commands,
        _window_position,
        Vec2::new(_nearby_panel_width, _nearby_panel_height),
        20,
        false,
    );

    _commands
        .entity(_window)
        .insert((nearby_items_window, DespawnOnExit(AppState::Planet)));

    _commands.entity(_content).with_children(|_body| {
        _body.spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                scrollbar_width: 6.0,
                row_gap: px(3),
                ..default()
            },
            ScrollPosition::default(),
            ScrollArea,
            nearby_items_list,
        ));
    });
}

fn inventory_input(
    _keys: Res<ButtonInput<KeyCode>>,
    _console: Res<console_state>,
    _ui_mode: Res<ui_mode_state>,
    mut _inventory: ResMut<inventory_state>,
    mut _spawn_queue: ResMut<item_spawn_queue>,
    _registry: Res<item_registry_resource>,
    _cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    _items: Query<(Entity, &GlobalTransform, &world_item)>,
    mut _commands: Commands,
) {
    if _console.open || _console.suppress_player_input || _ui_mode._enabled {
        return;
    }

    if _keys.just_pressed(KeyCode::KeyH) {
        _inventory._main_hand = 1 - _inventory._main_hand;
    }

    if _keys.just_pressed(KeyCode::KeyG) {
        let _main_hand = _inventory._main_hand;

        if let Some(_instance) = _inventory._hands[_main_hand].take() {
            _spawn_queue.0.push_back(_instance);
        }
    }

    if !_keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    let _main = _inventory._main_hand;
    let _other = 1 - _main;

    let Some((_camera, _camera_transform)) = _cameras.iter().find(|(_camera, _)| _camera.is_active)
    else {
        return;
    };

    let _origin = _camera_transform.translation();
    let _forward = *_camera_transform.forward();

    let mut _candidate: Option<(Entity, item_instance, f32)> = None;

    for (_entity, _transform, _world_item) in &_items {
        let _offset = _transform.translation() - _origin;
        let _distance = _offset.length();

        if _distance < 0.01 || _distance > _pickup_distance {
            continue;
        }

        let _alignment = (_offset / _distance).dot(_forward);

        if _alignment < _pickup_alignment {
            continue;
        }

        let Some(_definition) = _registry.0.get(_world_item._instance._id) else {
            continue;
        };

        let _has_space = match _definition._slot_type {
            item_slot_type::hand => {
                _inventory._hands[_main].is_none() || _inventory._hands[_other].is_none()
            }
            item_slot_type::accessory => _inventory._accessories.iter().any(Option::is_none),
        };

        if !_has_space {
            continue;
        }

        let _replace = _candidate
            .as_ref()
            .map(|_current| _distance < _current.2)
            .unwrap_or(true);

        if _replace {
            _candidate = Some((_entity, _world_item._instance.clone(), _distance));
        }
    }

    let Some((_entity, _instance, _distance)) = _candidate else {
        return;
    };

    let Some(_definition) = _registry.0.get(_instance._id) else {
        return;
    };

    match _definition._slot_type {
        item_slot_type::hand => {
            let _target = if _inventory._hands[_main].is_none() {
                _main
            } else {
                _other
            };

            _inventory._hands[_target] = Some(_instance);
        }
        item_slot_type::accessory => {
            if let Some(_slot) = _inventory
                ._accessories
                .iter_mut()
                .find(|_slot| _slot.is_none())
            {
                *_slot = Some(_instance);
            }
        }
    }

    _commands.entity(_entity).despawn();
}

fn inventory_mouse_drag(
    _mouse: Res<ButtonInput<MouseButton>>,
    _ui_mode: Res<ui_mode_state>,
    _console: Res<console_state>,
    mut _inventory: ResMut<inventory_state>,
    mut _drag: ResMut<inventory_drag_state>,
    mut _spawn_queue: ResMut<item_spawn_queue>,
    _registry: Res<item_registry_resource>,
    _slots: Query<(&RelativeCursorPosition, &hand_slot_visual)>,
    _rows: Query<(&RelativeCursorPosition, &nearby_item_row)>,
    mut _commands: Commands,
) {
    if !_ui_mode._enabled || _console.open || _console.suppress_player_input {
        if let Some(_item) = _drag._item.take() {
            if let Some(_source) = _drag._source.take() {
                _inventory._hands[_source] = Some(_item);
            }
        }

        _drag._source = None;
        _drag._world_entity = None;
        return;
    }

    let _slot_target = _slots
        .iter()
        .find_map(|(_cursor, _visual)| _cursor.cursor_over.then_some(_visual._index));

    let _row_target = _rows
        .iter()
        .find_map(|(_cursor, _row)| _cursor.cursor_over.then_some(_row));

    if _mouse.just_pressed(MouseButton::Left) && _drag._item.is_none() {
        if let Some(_target) = _slot_target {
            if let Some(_item) = _inventory._hands[_target].take() {
                _drag._item = Some(_item);
                _drag._source = Some(_target);
                _drag._world_entity = None;
            }
        } else if let Some(_row) = _row_target {
            _drag._item = Some(_row._instance.clone());
            _drag._source = None;
            _drag._world_entity = Some(_row._entity);
        }
    }

    if _mouse.just_released(MouseButton::Left) {
        if let Some(_item) = _drag._item.take() {
            let _source = _drag._source.take();
            let _world_entity = _drag._world_entity.take();

            if let Some(_entity) = _world_entity {
                if let Some(_definition) = _registry.0.get(_item._id) {
                    match _definition._slot_type {
                        item_slot_type::hand => {
                            if let Some(_target) = _slot_target {
                                if let Some(_previous) = _inventory._hands[_target].replace(_item) {
                                    _spawn_queue.0.push_back(_previous);
                                }

                                _commands.entity(_entity).despawn();
                            }
                        }
                        item_slot_type::accessory => {
                            if let Some(_slot) = _inventory
                                ._accessories
                                .iter_mut()
                                .find(|_slot| _slot.is_none())
                            {
                                *_slot = Some(_item);
                                _commands.entity(_entity).despawn();
                            }
                        }
                    }
                }
            } else if let Some(_source) = _source {
                if let Some(_target) = _slot_target {
                    if let Some(_previous) = _inventory._hands[_target].replace(_item) {
                        if _source != _target {
                            if let Some(_displaced) = _inventory._hands[_source].replace(_previous)
                            {
                                _spawn_queue.0.push_back(_displaced);
                            }
                        } else {
                            _spawn_queue.0.push_back(_previous);
                        }
                    }
                } else {
                    _spawn_queue.0.push_back(_item);
                }
            }
        }

        _drag._source = None;
        _drag._world_entity = None;
    }
}

fn update_drag_preview(
    _drag: Res<inventory_drag_state>,
    _registry: Res<item_registry_resource>,
    _asset_server: Res<AssetServer>,
    _windows: Query<&Window, With<PrimaryWindow>>,
    mut _previews: Query<(&mut Node, &mut ImageNode, &mut hand_drag_preview)>,
) {
    let _cursor = _windows
        .iter()
        .find_map(|_window| _window.cursor_position());

    for (mut _node, mut _image, mut _preview) in &mut _previews {
        let Some(_instance) = _drag._item.as_ref() else {
            _node.display = Display::None;
            continue;
        };

        let Some(_cursor) = _cursor else {
            _node.display = Display::None;
            continue;
        };

        _node.display = Display::Flex;
        _node.left = px(_cursor.x - _drag_preview_size * 0.5);
        _node.top = px(_cursor.y - _drag_preview_size * 0.5);

        let _path = _registry
            .0
            .get(_instance._id)
            .and_then(|_definition| _definition._icon.clone());

        if _path != _preview._path {
            if let Some(_path) = _path.as_ref() {
                _image.image = _asset_server.load(_path.clone());
                _image.color = Color::WHITE;
            } else {
                _image.image = Handle::default();
            }

            _preview._path = _path;
        }
    }
}

fn update_nearby_items(
    _time: Res<Time>,
    _ui_mode: Res<ui_mode_state>,
    _console: Res<console_state>,
    mut _nearby: ResMut<nearby_items_state>,
    _registry: Res<item_registry_resource>,
    _asset_server: Res<AssetServer>,
    _player: Query<&Transform, With<player_body>>,
    _items: Query<(Entity, &Transform, &world_item)>,
    _lists: Query<Entity, With<nearby_items_list>>,
    _old_rows: Query<Entity, With<nearby_item_row>>,
    mut _windows: Query<&mut Node, With<nearby_items_window>>,
    mut _commands: Commands,
    mut _timer: Local<f32>,
) {
    let _visible =
        _nearby._open && _ui_mode._enabled && !_console.open && !_console.suppress_player_input;

    for mut _window in &mut _windows {
        _window.display = if _visible {
            Display::Flex
        } else {
            Display::None
        };
    }

    if !_visible {
        *_timer = 0.0;
        return;
    }

    let Some(_list_entity) = _lists.iter().next() else {
        return;
    };

    let Some(_player_transform) = _player.iter().next() else {
        for _entity in &_old_rows {
            _commands.entity(_entity).despawn();
        }
        return;
    };

    *_timer += _time.delta_secs();

    if !_nearby._dirty && *_timer < _nearby_refresh_interval {
        return;
    }

    *_timer = 0.0;
    _nearby._dirty = false;

    let _player_position = _player_transform.translation;
    let mut _found: Vec<(f32, Entity, item_instance, String, Option<String>)> = Vec::new();

    for (_entity, _transform, _world_item) in &_items {
        let _distance = (_transform.translation - _player_position).length();

        if !_distance.is_finite() || _distance > _nearby_radius {
            continue;
        }

        let _instance = _world_item._instance.clone();
        let _id = _instance._id;

        let (_name, _icon) = _registry
            .0
            .get(_id)
            .map(|_definition| (_definition._name.clone(), _definition._icon.clone()))
            .unwrap_or_else(|| (format!("UNKNOWN {}:{}", _id._parent, _id._sub), None));

        _found.push((_distance, _entity, _instance, _name, _icon));
    }

    _found.sort_by(|_a, _b| _b.0.total_cmp(&_a.0));

    for _entity in &_old_rows {
        _commands.entity(_entity).despawn();
    }

    _commands.entity(_list_entity).with_children(|_list| {
        for (_distance, _entity, _instance, _name, _icon_path) in _found {
            let mut _icon = ImageNode::default();

            if let Some(_path) = _icon_path {
                _icon.image = _asset_server.load(_path);
                _icon.color = Color::WHITE;
            }

            _list
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(40),
                        min_width: px(0),
                        flex_shrink: 0.0,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        padding: UiRect::axes(px(8), px(4)),
                        ..default()
                    },
                    RelativeCursorPosition::default(),
                    nearby_item_row { _entity, _instance },
                ))
                .with_children(|_row| {
                    _row.spawn((
                        Node {
                            width: px(30),
                            height: px(30),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        _icon,
                        Pickable::IGNORE,
                    ));

                    _row.spawn((
                        Node {
                            flex_grow: 1.0,
                            min_width: px(0),
                            overflow: Overflow::clip_x(),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Text::new(_name),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextLayout::no_wrap(),
                        TextColor(Color::srgb(0.72, 0.86, 0.74)),
                        Pickable::IGNORE,
                    ));

                    _row.spawn((
                        Node {
                            width: px(66),
                            flex_shrink: 0.0,
                            justify_content: JustifyContent::End,
                            ..default()
                        },
                        Text::new(format!("{:.1}m", _distance)),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextLayout::new(Justify::Right, LineBreak::NoWrap),
                        TextColor(Color::srgb(0.40, 0.75, 0.46)),
                        Pickable::IGNORE,
                    ));
                });
        }
    });
}

fn update_hand_ui(
    _time: Res<Time>,
    _ui_mode: Res<ui_mode_state>,
    _inventory: Res<inventory_state>,
    _registry: Res<item_registry_resource>,
    _asset_server: Res<AssetServer>,
    mut _root: Single<
        &mut Node,
        (
            With<hand_ui_root>,
            Without<hand_slot_visual>,
            Without<hand_slot_icon>,
        ),
    >,
    mut _slots: Query<
        (&mut Node, &mut ImageNode, &mut hand_slot_visual),
        (Without<hand_slot_icon>, Without<hand_ui_root>),
    >,
    mut _icons: Query<
        (&mut ImageNode, &mut Visibility, &mut hand_slot_icon),
        (Without<hand_slot_visual>, Without<hand_ui_root>),
    >,
) {
    let _ui_visible = _ui_mode._enabled;

    _root.display = if _ui_visible {
        Display::Flex
    } else {
        Display::None
    };

    let _dt = _time.delta_secs();

    for (mut _node, mut _cell_image, mut _visual) in &mut _slots {
        let _index = _visual._index;
        let _instance = _inventory._hands[_index].as_ref();

        let _identity =
            _instance.map(|_instance| format!("{}:{}", _instance._id._parent, _instance._id._sub,));

        if _identity != _visual._last_identity {
            if _identity.is_some() {
                _visual._pulse = _slot_pulse;
            }

            _visual._last_identity = _identity;
        }

        _visual._pulse = (_visual._pulse - _dt).max(0.0);

        let _pulse_factor = (_visual._pulse / _slot_pulse).clamp(0.0, 1.0);
        let _size = _slot_size + 10.0 * _pulse_factor;

        _node.width = px(_size);
        _node.height = px(_size);

        _cell_image.color = if _instance.is_some() {
            Color::WHITE
        } else {
            Color::srgba(0.65, 0.67, 0.66, 0.65)
        };
    }

    for (mut _image, mut _visibility, mut _visual) in &mut _icons {
        let _instance = _inventory._hands[_visual._index].as_ref();

        let _desired_path = _instance
            .and_then(|_instance| _registry.0.get(_instance._id))
            .and_then(|_definition| _definition._icon.clone());

        if _desired_path != _visual._path {
            if let Some(_path) = _desired_path.as_ref() {
                _image.image = _asset_server.load(_path.clone());
                _image.color = Color::WHITE;
            } else {
                _image.image = Handle::default();
            }

            _visual._path = _desired_path;
        }

        *_visibility = if _ui_visible && _visual._path.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
