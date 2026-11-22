use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode,CursorOptions,PrimaryWindow};
use sim::glam::DVec3;
use sim::planet::Planet;
use crate::planet_view::planet_res;
use crate::console::console_state;
use crate::inventory::ui_mode_state;
use crate::AppState;

const _eye_height:f64=1.7;
const _ground_offset:f64=0.03;
const _capsule_radius:f64=0.3;
const _camera_smooth_speed:f64=14.0;
const _camera_snap_distance:f64=2.5;
const _camera_smooth_limit:f64=0.6;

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
    pub(crate) _walk_speed:f64,
    pub(crate) _sprint_speed:f64,
    pub(crate) _acceleration:f64,
    pub(crate) _deceleration:f64,
    pub(crate) _gravity:f64,
    pub(crate) _fov_degrees:f32,
    pub(crate) _mouse_sensitivity:f32,
    pub(crate) _ui_mouse_sensitivity:f32,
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
            _mouse_sensitivity:0.001,
            _ui_mouse_sensitivity:0.0002,
        }
    }
}

#[derive(Resource)]
pub(crate) struct player_state{
    pub(crate) _position:DVec3,
    pub(crate) _velocity:DVec3,
    pub(crate) _heading:Vec3,
    pub(crate) _pitch:f32,
    pub(crate) _grounded:bool,
    pub(crate) _freecam:bool,
    pub(crate) _debug:bool,
    pub(crate) _freecam_yaw:f32,
    pub(crate) _freecam_pitch:f32,
    pub(crate) _camera_radius:f64,
}

#[derive(Component)]
pub(crate) struct player_body;

#[derive(Component)]
pub(crate) struct player_camera;

pub struct player_controller_plugin;

impl Plugin for player_controller_plugin{
    fn build(&self,_app:&mut App){
        _app.init_resource::<player_settings>()
            .init_resource::<teleport_request>()
            .add_systems(
                Update,
                player_update.run_if(in_state(AppState::Planet)),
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

fn ground_radius(_planet:&Planet,_direction:DVec3)->f64{
    let _up=_direction.normalize_or_zero();

    if _up==DVec3::ZERO{
        return _planet.radius();
    }

    let _reference=if _up.y.abs()<0.9{
        DVec3::Y
    }else{
        DVec3::X
    };

    let _tangent_x=_reference.cross(_up).normalize_or_zero();
    let _tangent_z=_up.cross(_tangent_x).normalize_or_zero();
    let _step=_capsule_radius/_planet.radius().max(1.0);

    let _diagonal=std::f64::consts::FRAC_1_SQRT_2;

    let _offsets:[(f64,f64);9]=[
        (0.0,0.0),
        (1.0,0.0),
        (-1.0,0.0),
        (0.0,1.0),
        (0.0,-1.0),
        (_diagonal,_diagonal),
        (-_diagonal,_diagonal),
        (_diagonal,-_diagonal),
        (-_diagonal,-_diagonal),
    ];

    let mut _highest=f64::MIN;

    for (_ox,_oz) in _offsets{
        let _sample=(
            _up
            +_tangent_x*_ox*_step
            +_tangent_z*_oz*_step
        ).normalize();

        _highest=_highest.max(_planet.surface_height_at(_sample));
    }

    _planet.radius()+_highest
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

    let _surface_radius=ground_radius(&_res._planet,_up);

    let _position=_up*(_surface_radius+_ground_offset);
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
            fov:_settings._fov_degrees.clamp(30.0,120.0).to_radians(),
            near:0.1,
            far:5000.0,
            ..default()
        }),
        _camera_transform,
        player_camera,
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
        _camera_radius:_position.length(),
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
    mut _projection:Single<&mut Projection,With<player_camera>>,
    _console:Res<console_state>,
    mut _teleport:ResMut<teleport_request>,
){
    if let Projection::Perspective(_perspective)=&mut **_projection{
        _perspective.fov=_settings._fov_degrees
            .clamp(30.0,120.0)
            .to_radians();
    }

    if let Some(_target)=_teleport.position.take(){
        let _distance=_target.length();

        if _target.is_finite()&&_distance>0.001{
            let _up_d=_target.normalize();

            let _minimum=ground_radius(&_res._planet,_up_d)
                +_ground_offset;

            _state._position=if _distance<_minimum{
                _up_d*_minimum
            }else{
                _target
            };

            _state._velocity=DVec3::ZERO;
            _state._grounded=_distance<=_minimum;
            _state._freecam=false;
            _state._camera_radius=_state._position.length();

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
            _state._camera_radius=_state._position.length();
        }
    }

    if !_res._generated{
        _observer._position=_state._position;
        return;
    }

    let _dt=_time.delta_secs().min(0.05);
    let _mouse_delta=_motion.delta;

    let _mouse_sensitivity_current=if _ui_mode._enabled{
        _settings._ui_mouse_sensitivity
    }else{
        _settings._mouse_sensitivity
    };

    if _state._freecam{
        _state._freecam_yaw+=_mouse_delta.x*_mouse_sensitivity_current;

        _state._freecam_pitch=(
            _state._freecam_pitch-_mouse_delta.y*_mouse_sensitivity_current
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
        -_mouse_delta.x*_mouse_sensitivity_current,
    )*_heading;

    _state._pitch=(
        _state._pitch-_mouse_delta.y*_mouse_sensitivity_current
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

        let _was_grounded=_state._grounded;

    let _carried_radial=if _was_grounded{
        0.0
    }else{
        _radial_speed
    };

    _state._velocity=_horizontal_velocity
        +_up_d*_carried_radial;

    if !_was_grounded{
        _state._velocity-=_up_d
            *_res._surface_gravity
            *_dt as f64;
    }

    let _velocity=_state._velocity;
    _state._position+=_velocity*_dt as f64;

    let _new_up=_state._position.normalize();

    if _new_up.length_squared()>0.001{
        let _ground=ground_radius(&_res._planet,_new_up)
            +_ground_offset;

        let _feet_radius=_state._position.length();
        let _travel=_horizontal_velocity.length()*_dt as f64;
        let _snap_distance=1.0+_travel*6.0;

        let _on_ground=_feet_radius<=_ground
            ||(
                _was_grounded
                &&_feet_radius<=_ground+_snap_distance
            );

        if _on_ground{
            _state._position=_new_up*_ground;

            let _new_radial_speed=_state._velocity.dot(_new_up);
            _state._velocity-=_new_up*_new_radial_speed;

            _state._grounded=true;
        }else{
            _state._grounded=false;
        }
    }

    let _player_up_d=_state._position.normalize();
    let _player_up=to_vec(_player_up_d);
    let _player_position=to_vec(_state._position);

    let _target_radius=_state._position.length();
    let _radius_difference=_target_radius-_state._camera_radius;

    let _smooth=(
        _state._grounded
        &&_radius_difference.abs()<_camera_snap_distance
    )||_radius_difference.abs()<_camera_smooth_limit;

    let _blend=if _smooth{
        1.0-(-_camera_smooth_speed*_dt as f64).exp()
    }else{
        1.0
    };

    _state._camera_radius+=_radius_difference*_blend;

    _body.translation=_player_position;
    _body.rotation=Quat::from_rotation_arc(
        Vec3::Y,
        _player_up,
    );

    _camera.translation=to_vec(_player_up_d*_state._camera_radius)
        +_player_up*_eye_height as f32;

    set_camera_rotation(
        &mut _camera,
        _state._heading,
        _player_up,
        _state._pitch,
    );

    _observer._position=to_dvec(_camera.translation);
}