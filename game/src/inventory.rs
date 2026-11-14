
use bevy::prelude::*;
use bevy::window::{CursorGrabMode,CursorOptions,PrimaryWindow};
use sim::items::{item_instance,item_slot_type};
use crate::console::console_state;
use crate::items::{
    item_registry_resource,
    item_spawn_queue,
    world_item,
};
use crate::player_controller::player_update;
use crate::AppState;

const _pickup_distance:f32=3.5;
const _pickup_alignment:f32=0.55;
const _slot_size:f32=160.0;
const _slot_pulse:f32=0.18;

#[derive(Resource)]
pub(crate) struct inventory_state{
    pub _hands:[Option<item_instance>;2],
    pub _main_hand:usize,
    pub _accessories:[Option<item_instance>;12],
}

impl Default for inventory_state{
    fn default()->Self{
        Self{
            _hands:[None,None],
            _main_hand:1,
            _accessories:std::array::from_fn(|_|None),
        }
    }
}

#[derive(Resource,Default)]
pub(crate) struct ui_mode_state{
    pub _enabled:bool,
}

#[derive(Component)]
struct hand_ui_root;

#[derive(Component)]
struct hand_slot_visual{
    _index:usize,
    _last_identity:Option<String>,
    _pulse:f32,
}

#[derive(Component)]
struct hand_slot_icon{
    _index:usize,
    _path:Option<String>,
}

pub struct inventory_plugin;

impl Plugin for inventory_plugin{
    fn build(&self,app:&mut App){
        app.init_resource::<inventory_state>()
            .init_resource::<ui_mode_state>()
            .add_systems(
                OnEnter(AppState::Planet),
                spawn_hand_ui,
            )
            .add_systems(
                Update,
                (
                    toggle_ui_mode,
                    apply_cursor_mode,
                )
                    .chain()
                    .before(player_update)
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                Update,
                (
                    inventory_input,
                    update_hand_ui,
                )
                    .chain()
                    .run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                OnExit(AppState::Planet),
                reset_ui_mode,
            );
    }
}

fn reset_ui_mode(
    mut _ui_mode:ResMut<ui_mode_state>,
){
    _ui_mode._enabled=false;
}

fn toggle_ui_mode(
    _keys:Res<ButtonInput<KeyCode>>,
    mut _ui_mode:ResMut<ui_mode_state>,
    _console:Res<console_state>,
){
    if _console.open||_console.suppress_player_input{
        return;
    }

    if _keys.just_pressed(KeyCode::KeyF){
        _ui_mode._enabled=!_ui_mode._enabled;
    }
}

fn apply_cursor_mode(
    _ui_mode:Res<ui_mode_state>,
    _console:Res<console_state>,
    mut _cursor:Single<&mut CursorOptions,With<PrimaryWindow>>,
){
    if _console.open||_console.suppress_player_input{
        return;
    }

    if _ui_mode._enabled{
        _cursor.visible=true;
        _cursor.grab_mode=CursorGrabMode::None;
    }else{
        _cursor.visible=false;
        _cursor.grab_mode=CursorGrabMode::Locked;
    }
}

fn spawn_hand_ui(
    mut _commands:Commands,
    _asset_server:Res<AssetServer>,
){
    let _cell_texture:Handle<Image>=_asset_server.load(
        "textures/ui/cell.png"
    );

    _commands.spawn((
        Node{
            position_type:PositionType::Absolute,
            left:px(0),
            right:px(0),
            bottom:px(24),
            width:percent(100),
            justify_content:JustifyContent::Center,
            align_items:AlignItems::Center,
            flex_direction:FlexDirection::Row,
            column_gap:px(24),
            display:Display::None,
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(10),
        hand_ui_root,
        DespawnOnExit(AppState::Planet),
    )).with_children(|_row|{
        for _index in 0..2{
            _row.spawn((
                Node{
                    width:px(_slot_size),
                    height:px(_slot_size),
                    flex_shrink:0.0,
                    ..default()
                },
                ImageNode::new(_cell_texture.clone()),
                hand_slot_visual{
                    _index,
                    _last_identity:None,
                    _pulse:0.0,
                },
                Pickable::IGNORE,
            )).with_children(|_cell|{
                _cell.spawn((
                    Node{
                        position_type:PositionType::Absolute,
                        left:px(15),
                        right:px(15),
                        top:px(15),
                        bottom:px(15),
                        ..default()
                    },
                    ImageNode::default(),
                    Visibility::Hidden,
                    hand_slot_icon{
                        _index,
                        _path:None,
                    },
                    Pickable::IGNORE,
                ));
            });
        }
    });
}

fn inventory_input(
    _keys:Res<ButtonInput<KeyCode>>,
    _console:Res<console_state>,
    _ui_mode:Res<ui_mode_state>,
    mut _inventory:ResMut<inventory_state>,
    mut _spawn_queue:ResMut<item_spawn_queue>,
    _registry:Res<item_registry_resource>,
    _cameras:Query<(&Camera,&GlobalTransform),With<Camera3d>>,
    _items:Query<(Entity,&GlobalTransform,&world_item)>,
    mut _commands:Commands,
){
    if _console.open||_console.suppress_player_input||_ui_mode._enabled{
        return;
    }

    if _keys.just_pressed(KeyCode::KeyH){
        _inventory._main_hand=1-_inventory._main_hand;
    }

    if _keys.just_pressed(KeyCode::KeyG){
        let _main_hand=_inventory._main_hand;

        if let Some(_instance)=_inventory._hands[_main_hand].take(){
            _spawn_queue.0.push_back(_instance);
        }
    }

    if !_keys.just_pressed(KeyCode::KeyE){
        return;
    }

    let _main=_inventory._main_hand;
    let _other=1-_main;

    let Some((_camera,_camera_transform))=_cameras
        .iter()
        .find(|(_camera,_)|_camera.is_active)
    else{
        return;
    };

    let _origin=_camera_transform.translation();
    let _forward=*_camera_transform.forward();

    let mut _candidate:Option<(Entity,item_instance,f32)>=None;

    for (_entity,_transform,_world_item) in &_items{
        let _offset=_transform.translation()-_origin;
        let _distance=_offset.length();

        if _distance<0.01||_distance>_pickup_distance{
            continue;
        }

        let _alignment=(_offset/_distance).dot(_forward);

        if _alignment<_pickup_alignment{
            continue;
        }

        let Some(_definition)=_registry.0.get(_world_item._instance._id)else{
            continue;
        };

        let _has_space=match _definition._slot_type{
            item_slot_type::hand=>{
                _inventory._hands[_main].is_none()
                    ||_inventory._hands[_other].is_none()
            }
            item_slot_type::accessory=>{
                _inventory._accessories.iter().any(Option::is_none)
            }
        };

        if !_has_space{
            continue;
        }

        let _replace=_candidate
            .as_ref()
            .map(|_current|_distance<_current.2)
            .unwrap_or(true);

        if _replace{
            _candidate=Some((
                _entity,
                _world_item._instance.clone(),
                _distance,
            ));
        }
    }

    let Some((_entity,_instance,_distance))=_candidate else{
        return;
    };

    let Some(_definition)=_registry.0.get(_instance._id)else{
        return;
    };

    match _definition._slot_type{
        item_slot_type::hand=>{
            let _target=if _inventory._hands[_main].is_none(){
                _main
            }else{
                _other
            };

            _inventory._hands[_target]=Some(_instance);
        }
        item_slot_type::accessory=>{
            if let Some(_slot)=_inventory._accessories.iter_mut().find(|_slot|_slot.is_none()){
                *_slot=Some(_instance);
            }
        }
    }

    _commands.entity(_entity).despawn();
}

fn update_hand_ui(
    _time:Res<Time>,
    _ui_mode:Res<ui_mode_state>,
    _inventory:Res<inventory_state>,
    _registry:Res<item_registry_resource>,
    _asset_server:Res<AssetServer>,
    mut _root:Single<
        &mut Node,
        (
            With<hand_ui_root>,
            Without<hand_slot_visual>,
            Without<hand_slot_icon>,
        ),
    >,
    mut _slots:Query<
        (&mut Node,&mut ImageNode,&mut hand_slot_visual),
        (
            Without<hand_slot_icon>,
            Without<hand_ui_root>,
        ),
    >,
    mut _icons:Query<
        (&mut ImageNode,&mut Visibility,&mut hand_slot_icon),
        (
            Without<hand_slot_visual>,
            Without<hand_ui_root>,
        ),
    >,
){
    let _ui_visible=_ui_mode._enabled;

    _root.display=if _ui_visible{
        Display::Flex
    }else{
        Display::None
    };

    let _dt=_time.delta_secs();

    for (mut _node,mut _cell_image,mut _visual) in &mut _slots{
        let _index=_visual._index;
        let _instance=_inventory._hands[_index].as_ref();

        let _identity=_instance.map(|_instance|{
            format!(
                "{}:{}",
                _instance._id._parent,
                _instance._id._sub,
            )
        });

        if _identity!=_visual._last_identity{
            if _identity.is_some(){
                _visual._pulse=_slot_pulse;
            }

            _visual._last_identity=_identity;
        }

        _visual._pulse=(_visual._pulse-_dt).max(0.0);

        let _pulse_factor=(_visual._pulse/_slot_pulse).clamp(0.0,1.0);
        let _size=_slot_size+10.0*_pulse_factor;

        _node.width=px(_size);
        _node.height=px(_size);

        _cell_image.color=if _instance.is_some(){
            Color::WHITE
        }else{
            Color::srgba(0.65,0.67,0.66,0.65)
        };
    }

    for (mut _image,mut _visibility,mut _visual) in &mut _icons{
        let _instance=_inventory._hands[_visual._index].as_ref();

        let _desired_path=_instance
            .and_then(|_instance|_registry.0.get(_instance._id))
            .and_then(|_definition|_definition._icon.clone());

        if _desired_path!=_visual._path{
            if let Some(_path)=_desired_path.as_ref(){
                _image.image=_asset_server.load(_path.clone());
                _image.color=Color::WHITE;
            }else{
                _image.image=Handle::default();
            }

            _visual._path=_desired_path;
        }

        *_visibility=if _ui_visible&&_visual._path.is_some(){
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }
}
