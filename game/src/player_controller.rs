use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode,CursorOptions,PrimaryWindow};
use sim::glam::DVec3;
use crate::planet_view::planet_res;
use crate::console::console_state;
use crate::inventory::ui_mode_state;
use crate::AppState;

const _eye_height:f64=1.7;
const _mouse_sensitivity:f32=0.001;

#[derive(Resource)]
pub struct player_observer{
    pub _position:DVec3,
}

#[derive(Resource,Default)]
pub(crate) struct teleport_request{
    pub(crate) position:Option<DVec3>,
}

#[derive(Resource)]
pub(crate) struct player_settings{
    _walk_speed:f64,
    _sprint_speed:f64,
    _acceleration:f64,
    _deceleration:f64,
    _gravity:f64,
    pub _fov_degrees:f32,
}

impl Default for player_settings{
    fn default()->Self{
        Self{
            _walk_speed:5.0,
            _sprint_speed:9.0,
            _acceleration:35.0,
            _deceleration:50.0,
            _gravity:9.0,
            _fov_degrees:90.0,
        }
    }
}

#[derive(Resource)]
pub(crate) struct player_state{
    _position:DVec3,
    _velocity:DVec3,
    _heading:Vec3,
    _pitch:f32,
    _grounded:bool,
    _freecam:bool,
    _debug:bool,
    _freecam_yaw:f32,
    _freecam_pitch:f32,
}

#[derive(Component)]
pub(crate) struct player_body;

#[derive(Component)]
pub(crate) struct player_camera;

#[derive(Component)]
pub(crate) struct debug_hud;

pub struct player_controller_plugin;

impl Plugin for player_controller_plugin{
    fn build(&self,app:&mut App){
        app.init_resource::<player_settings>()
            .init_resource::<teleport_request>()
            .add_systems(
                Update,
                (
                    player_update,
                    update_debug,
                ).chain().run_if(in_state(AppState::Planet)),
            )
            .add_systems(
                OnExit(AppState::Planet),
                unlock_cursor,
            );
    }
}

fn to_vec(_v:DVec3)->Vec3{
    Vec3::new(
        _v.x as f32,
        _v.y as f32,
        _v.z as f32,
    )
}

fn to_dvec(_v:Vec3)->DVec3{
    DVec3::new(
        _v.x as f64,
        _v.y as f64,
        _v.z as f64,
    )
}

fn tangent_forward(_forward:Vec3,_up:Vec3)->Vec3{
    let mut _result=_forward-_up*_forward.dot(_up);

    if _result.length_squared()<0.0001{
        _result=Vec3::NEG_Z-_up*Vec3::NEG_Z.dot(_up);
    }

    if _result.length_squared()<0.0001{
        _result=Vec3::X-_up*Vec3::X.dot(_up);
    }

    _result.normalize_or_zero()
}

fn approach_vec(_current:DVec3,_target:DVec3,_max_delta:f64)->DVec3{
    let _difference=_target-_current;
    let _length=_difference.length();

    if _length<=_max_delta||_length<=0.0001{
        _target
    }else{
        _current+_difference/_length*_max_delta
    }
}

fn set_camera_rotation(
    _camera:&mut Transform,
    _heading:Vec3,
    _up:Vec3,
    _pitch:f32,
){
    let _forward=(
        _heading*_pitch.cos()
        +_up*_pitch.sin()
    ).normalize_or_zero();

    let _right=_heading.cross(_up).normalize_or_zero();
    let _camera_up=_right.cross(_forward).normalize_or_zero();

    if _right!=Vec3::ZERO
        &&_camera_up!=Vec3::ZERO
        &&_forward!=Vec3::ZERO
    {
        _camera.rotation=Quat::from_mat3(
            &Mat3::from_cols(
                _right,
                _camera_up,
                -_forward,
            )
        );
    }
}

pub(crate) fn spawn_player(
    mut _commands:Commands,
    _res:Res<planet_res>,
    _settings:Res<player_settings>,
    mut _cursor:Single<&mut CursorOptions,With<PrimaryWindow>>,
){
    _cursor.visible=false;
    _cursor.grab_mode=CursorGrabMode::Locked;

    let _up=DVec3::Y;

    let _surface_radius=_res._planet.radius()
        +_res._planet.surface_height_at(_up);

    let _position=_up*(_surface_radius+0.03);
    let _position_vec=to_vec(_position);
    let _up_vec=Vec3::Y;
    let _eye=_position_vec+_up_vec*_eye_height as f32;

    let _camera_transform=Transform::from_translation(_eye)
        .looking_at(_eye+Vec3::NEG_Z,_up_vec);

    _commands.spawn((
        Transform::from_translation(_position_vec),
        player_body,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        Projection::Perspective(PerspectiveProjection{
            fov:_settings._fov_degrees.to_radians(),
            near:0.1,
            far:1000.0,
            ..default()
        }),
        _camera_transform,
        player_camera,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        Text::new(""),
        TextFont{
            font_size:FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgb(0.15,1.0,0.25)),
        Node{
            position_type:PositionType::Absolute,
            top:px(12),
            right:px(12),
            max_width:px(520),
            padding:UiRect::all(px(10)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0,0.02,0.0,0.85)),
        Visibility::Hidden,
        debug_hud,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.insert_resource(player_state{
        _position,
        _velocity:DVec3::ZERO,
        _heading:Vec3::NEG_Z,
        _pitch:0.0,
        _grounded:true,
        _freecam:false,
        _debug:false,
        _freecam_yaw:0.0,
        _freecam_pitch:0.0,
    });

    _commands.insert_resource(player_observer{
        _position:_position+_up*_eye_height,
    });
}

fn unlock_cursor(
    mut _cursor:Single<&mut CursorOptions,With<PrimaryWindow>>,
){
    _cursor.visible=true;
    _cursor.grab_mode=CursorGrabMode::None;
}

pub(crate) fn player_update(
    _time:Res<Time>,
    _keys:Res<ButtonInput<KeyCode>>,
    _motion:Res<AccumulatedMouseMotion>,
    _res:Res<planet_res>,
    _settings:Res<player_settings>,
    _ui_mode:Res<ui_mode_state>,
    mut _state:ResMut<player_state>,
    mut _observer:ResMut<player_observer>,
    mut _body:Single<
        &mut Transform,
        (With<player_body>,Without<player_camera>),
    >,
    mut _camera:Single<
        &mut Transform,
        (With<player_camera>,Without<player_body>),
    >,
    mut _debug_visibility:Single<&mut Visibility,With<debug_hud>>,
    _console:Res<console_state>,
    mut _teleport:ResMut<teleport_request>,
){
    if let Some(_target)=_teleport.position.take(){
        let _distance=_target.length();

        if _target.is_finite()&&_distance>0.001{
            let _up_d=_target.normalize();

            let _surface_radius=_res._planet.radius()
                +_res._planet.surface_height_at(_up_d);

            let _minimum=_surface_radius+0.03;

            _state._position=if _distance<_minimum{
                _up_d*_minimum
            }else{
                _target
            };

            _state._velocity=DVec3::ZERO;
            _state._grounded=_distance<=_minimum;
            _state._freecam=false;

            let _player_up=to_vec(_state._position.normalize());

            _state._heading=tangent_forward(
                _state._heading,
                _player_up,
            );

            let _player_position=to_vec(_state._position);

            _body.translation=_player_position;
            _body.rotation=Quat::from_rotation_arc(
                Vec3::Y,
                _player_up,
            );

            _camera.translation=_player_position
                +_player_up*_eye_height as f32;

            set_camera_rotation(
                &mut _camera,
                _state._heading,
                _player_up,
                _state._pitch,
            );

            _observer._position=to_dvec(_camera.translation);
        }
    }

    if _ui_mode._enabled{
        let _up_d=_state._position.normalize();

        if _up_d.length_squared()>0.001{
            let _radial_speed=_state._velocity.dot(_up_d);
            _state._velocity=_up_d*_radial_speed;
        }
    }

    if _console.open||_console.suppress_player_input{
        return;
    }

    if !_ui_mode._enabled&&_keys.just_pressed(KeyCode::F5){
        _state._debug=!_state._debug;

        **_debug_visibility=if _state._debug{
            Visibility::Visible
        }else{
            Visibility::Hidden
        };
    }

    if !_ui_mode._enabled
        &&_keys.just_pressed(KeyCode::F4)
        &&_res._generated
    {
        _state._freecam=!_state._freecam;

        if _state._freecam{
            let _forward=*_camera.forward();

            _state._freecam_yaw=_forward.x.atan2(-_forward.z);
            _state._freecam_pitch=_forward.y.clamp(-1.0,1.0).asin();
        }else{
            let _up=to_vec(_state._position.normalize());
            let _forward=*_camera.forward();

            _state._heading=tangent_forward(_forward,_up);
            _state._pitch=_forward.dot(_up).clamp(-1.0,1.0).asin();
        }
    }

    if !_res._generated{
        _observer._position=_state._position;
        return;
    }

    let _dt=_time.delta_secs().min(0.05);
    let _mouse_delta=if _ui_mode._enabled{
        Vec2::ZERO
    }else{
        _motion.delta
    };

    if _state._freecam{
        _state._freecam_yaw+=_mouse_delta.x*_mouse_sensitivity;

        _state._freecam_pitch=(
            _state._freecam_pitch-_mouse_delta.y*_mouse_sensitivity
        ).clamp(-1.54,1.54);

        let _cos_pitch=_state._freecam_pitch.cos();

        let _forward=Vec3::new(
            _state._freecam_yaw.sin()*_cos_pitch,
            _state._freecam_pitch.sin(),
            -_state._freecam_yaw.cos()*_cos_pitch,
        ).normalize_or_zero();

        let _right=Vec3::new(
            _state._freecam_yaw.cos(),
            0.0,
            _state._freecam_yaw.sin(),
        ).normalize_or_zero();

        let mut _direction=Vec3::ZERO;

        if !_ui_mode._enabled{
            if _keys.pressed(KeyCode::KeyW){_direction+=_forward;}
            if _keys.pressed(KeyCode::KeyS){_direction-=_forward;}
            if _keys.pressed(KeyCode::KeyD){_direction+=_right;}
            if _keys.pressed(KeyCode::KeyA){_direction-=_right;}
            if _keys.pressed(KeyCode::Space){_direction+=Vec3::Y;}
            if _keys.pressed(KeyCode::ControlLeft){_direction-=Vec3::Y;}
        }

        let _speed=if _keys.pressed(KeyCode::ShiftLeft){
            80.0
        }else{
            20.0
        };

        _camera.translation+=_direction.normalize_or_zero()*_speed*_dt;

        let _look=Transform::from_translation(_camera.translation)
            .looking_at(
                _camera.translation+_forward,
                Vec3::Y,
            );

        _camera.rotation=_look.rotation;
        _observer._position=to_dvec(_camera.translation);
        return;
    }

    let _up_d=_state._position.normalize();
    let _up=to_vec(_up_d);

    let mut _heading=tangent_forward(_state._heading,_up);

    _heading=Quat::from_axis_angle(
        _up,
        -_mouse_delta.x*_mouse_sensitivity,
    )*_heading;

    _state._pitch=(
        _state._pitch-_mouse_delta.y*_mouse_sensitivity
    ).clamp(-1.54,1.54);

    _state._heading=_heading;

    let _right=_heading.cross(_up).normalize_or_zero();
    let mut _wish=Vec3::ZERO;

    if !_ui_mode._enabled{
        if _keys.pressed(KeyCode::KeyW){_wish+=_heading;}
        if _keys.pressed(KeyCode::KeyS){_wish-=_heading;}
        if _keys.pressed(KeyCode::KeyD){_wish+=_right;}
        if _keys.pressed(KeyCode::KeyA){_wish-=_right;}
    }

    _wish=_wish.normalize_or_zero();

    let _radial_speed=_state._velocity.dot(_up_d);
    let mut _horizontal_velocity=_state._velocity
        -_up_d*_radial_speed;

    if _ui_mode._enabled{
        _horizontal_velocity=DVec3::ZERO;
    }else{
        let _speed=if _keys.pressed(KeyCode::ShiftLeft)
            ||_keys.pressed(KeyCode::ShiftRight)
        {
            _settings._sprint_speed
        }else{
            _settings._walk_speed
        };

        let _target_velocity=to_dvec(_wish)*_speed;

        let _max_change=if _wish.length_squared()>0.001{
            _settings._acceleration*_dt as f64
        }else{
            _settings._deceleration*_dt as f64
        };

        _horizontal_velocity=approach_vec(
            _horizontal_velocity,
            _target_velocity,
            _max_change,
        );
    }

    _state._velocity=_horizontal_velocity
        +_up_d*_radial_speed;

    _state._velocity-=_up_d
        *_res._surface_gravity
        *_dt as f64;

    let _velocity=_state._velocity;
    _state._position+=_velocity*_dt as f64;

    let _new_up=_state._position.normalize();

    if _new_up.length_squared()>0.001{
        let _surface_radius=_res._planet.radius()
            +_res._planet.surface_height_at(_new_up);

        let _feet_radius=_state._position.length();

        if _feet_radius<=_surface_radius+0.03{
            _state._position=_new_up*(_surface_radius+0.03);

            let _new_radial_speed=_state._velocity.dot(_new_up);

            if _new_radial_speed<0.0{
                _state._velocity-=_new_up*_new_radial_speed;
            }

            _state._grounded=true;
        }else{
            _state._grounded=false;
        }
    }

    let _player_up=to_vec(_state._position.normalize());
    let _player_position=to_vec(_state._position);

    _body.translation=_player_position;
    _body.rotation=Quat::from_rotation_arc(
        Vec3::Y,
        _player_up,
    );

    _camera.translation=_player_position
        +_player_up*_eye_height as f32;

    set_camera_rotation(
        &mut _camera,
        _state._heading,
        _player_up,
        _state._pitch,
    );

    _observer._position=to_dvec(_camera.translation);
}

fn update_debug(
    _time:Res<Time>,
    _res:Res<planet_res>,
    _state:Res<player_state>,
    _observer:Res<player_observer>,
    mut _text:Single<&mut Text,With<debug_hud>>,
    mut _timer:Local<f32>,
    mut _fps:Local<f32>,
){
    if !_state._debug{
        return;
    }

    let _delta=_time.delta_secs().max(0.0001);
    let _instant_fps=1.0/_delta;

    *_fps=if *_fps<=0.0{
        _instant_fps
    }else{
        *_fps*0.85+_instant_fps*0.15
    };

    *_timer+=_delta;

    if *_timer<0.15{
        return;
    }

    *_timer=0.0;

    let _position=if _state._freecam{
        _observer._position
    }else{
        _state._position
    };

    let _up=_position.normalize();

    let _height=_position.length()
        -_res._planet.radius()
        -_res._planet.surface_height_at(_up);

    let _output=format!(
        "PLAYER DEBUG\nFPS: {:.1}\nFRAME: {:.2} MS\nWORLD: {}\nMODE: {}\nPLANET RADIUS: {:.1} M\nPOSITION: {:.2} / {:.2} / {:.2}\nHEIGHT: {:.2} M\nSPEED: {:.2} M/S\nGROUNDED: {}\nGRAVITY: {:.2} M/S2\nLOADED CHUNKS: {}\nF4: FREE CAMERA\nF5: HIDE DEBUG",
        *_fps,
        _delta*1000.0,
        if _res._generated{"READY"}else{"GENERATING"},
        if _state._freecam{"FREE CAMERA"}else{"PLAYER"},
        _res._planet.radius(),
        _position.x,
        _position.y,
        _position.z,
        _height,
        _state._velocity.length(),
        _state._grounded,
        _res._surface_gravity,
        _res._loaded.len(),
    );

    if _text.as_str()!=_output{
        _text.0=_output;
    }
}