use std::collections::{HashMap,HashSet};
use bevy::image::{ImageAddressMode,ImageLoaderSettings};
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use sim::glam::DVec3;
use sim::planet::{ChunkKey,FlattenMode,Planet,PlanetParams};
use crate::planet_mesh;
use crate::AppState;

const EYE_HEIGHT:f32=1.7;
const MOUSE_SENS:f32=0.003;
const WALK_SPEED:f64=5.0;
const SPRINT_SPEED:f64=9.0;
const JUMP_SPEED:f64=7.0;
const GRAVITY:f64=22.0;
const ACCELERATION:f64=18.0;
const DECELERATION:f64=25.0;

#[derive(Resource)]
pub struct PlanetRes{
    pub planet:Planet,
    pub material:Handle<StandardMaterial>,
    pub loaded:HashMap<ChunkKey,(Entity,Handle<Mesh>)>,
    initial_chunks:HashSet<ChunkKey>,
    pub generated:bool,
}

#[derive(Resource)]
pub struct StreamSettings{
    pub view_distance:f64,
    pub budget:usize,
}

impl Default for StreamSettings{
    fn default()->Self{
        Self{view_distance:300.0,budget:4}
    }
}

#[derive(Resource)]
pub struct FlattenTool{
    pub radius:f64,
    pub margin:f64,
    pub mode:FlattenMode,
}

impl Default for FlattenTool{
    fn default()->Self{
        Self{radius:15.0,margin:10.0,mode:FlattenMode::Plane}
    }
}

#[derive(Resource)]
struct ControllerState{
    position:DVec3,
    velocity:DVec3,
    heading:Vec3,
    pitch:f32,
    grounded:bool,
    freecam:bool,
    debug:bool,
    freecam_yaw:f32,
    freecam_pitch:f32,
}

#[derive(Component)]
struct PlanetCam;

#[derive(Component)]
struct Hud;

pub struct PlanetPlugin;

impl Plugin for PlanetPlugin{
    fn build(&self,app:&mut App){
        app.init_resource::<FlattenTool>()
            .init_resource::<StreamSettings>()
            .add_systems(OnEnter(AppState::Planet),spawn_planet)
            .add_systems(
                Update,
                (
                    cam_update,
                    stream_chunks,
                    tool_hotkeys,
                    flatten_click,
                    update_hud,
                ).chain().run_if(in_state(AppState::Planet)),
            );
    }
}

fn to_dvec(_v:Vec3)->DVec3{
    DVec3::new(_v.x as f64,_v.y as f64,_v.z as f64)
}

fn to_vec(_v:DVec3)->Vec3{
    Vec3::new(_v.x as f32,_v.y as f32,_v.z as f32)
}

fn spawn_planet(
    mut _commands:Commands,
    mut _materials:ResMut<Assets<StandardMaterial>>,
    _settings:Res<StreamSettings>,
    _asset_server:Res<AssetServer>,
){
    let _planet=Planet::new(PlanetParams{
        radius:3000.0,
        cells_per_face:4096,
        chunk_cells:32,
        seed:1,
        amplitude:40.0,
        wavelength:500.0,
    });

    let _up=DVec3::Y;
    let _surface=_planet.surface_height_at(_up);
    let _feet=_up*(_planet.radius()+_surface+0.03);
    let _eye=to_vec(_feet)+Vec3::Y*EYE_HEIGHT;

    let _camera_transform=Transform::from_translation(_eye)
        .looking_at(_eye+Vec3::NEG_Z,Vec3::Y);

    let _initial_dir=to_dvec(_camera_transform.translation).normalize();

    let _initial_chunks:HashSet<ChunkKey>=_planet.chunks_near(
        _initial_dir,
        _settings.view_distance/_planet.radius(),
    ).into_iter().map(|(_key,_)|_key).collect();

    let _grass=_asset_server
        .load_builder()
        .with_settings(|_settings:&mut ImageLoaderSettings|{
            _settings.sampler
                .get_or_init_descriptor()
                .set_address_mode(ImageAddressMode::Repeat);
        })
        .load("textures/grass.jpeg");

    let _material=_materials.add(StandardMaterial{
        base_color:Color::WHITE,
        base_color_texture:Some(_grass),
        perceptual_roughness:1.0,
        ..default()
    });

    _commands.spawn((
        DirectionalLight{
            shadow_maps_enabled:true,
            ..default()
        },
        Transform::from_xyz(300.0,1500.0,200.0)
            .looking_at(Vec3::ZERO,Vec3::Y),
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        Camera3d::default(),
        _camera_transform,
        PlanetCam,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.spawn((
        Text::new("GENERATING PLANET\nF5: DEBUG"),
        TextColor(Color::srgb(0.1,1.0,0.2)),
        Node{
            position_type:PositionType::Absolute,
            top:px(10),
            left:px(12),
            ..default()
        },
        Hud,
        DespawnOnExit(AppState::Planet),
    ));

    _commands.insert_resource(ControllerState{
        position:_feet,
        velocity:DVec3::ZERO,
        heading:Vec3::NEG_Z,
        pitch:0.0,
        grounded:true,
        freecam:false,
        debug:false,
        freecam_yaw:0.0,
        freecam_pitch:0.0,
    });

    _commands.insert_resource(PlanetRes{
        planet:_planet,
        material:_material,
        loaded:HashMap::new(),
        initial_chunks:_initial_chunks,
        generated:false,
    });
}

fn cam_update(
    _time:Res<Time>,
    _keys:Res<ButtonInput<KeyCode>>,
    _mouse:Res<ButtonInput<MouseButton>>,
    _motion:Res<AccumulatedMouseMotion>,
    _res:Res<PlanetRes>,
    mut _controller:ResMut<ControllerState>,
    mut _cam:Single<&mut Transform,With<PlanetCam>>,
){
    if _keys.just_pressed(KeyCode::F5){
        _controller.debug=!_controller.debug;
    }

    if _keys.just_pressed(KeyCode::F4)&&_res.generated{
        _controller.freecam=!_controller.freecam;

        if _controller.freecam{
            let _forward=*_cam.forward();
            _controller.freecam_yaw=_forward.x.atan2(-_forward.z);
            _controller.freecam_pitch=_forward.y.clamp(-1.0,1.0).asin();
        }
    }

    if !_res.generated{
        return;
    }

    let _dt=_time.delta_secs().min(0.05);

    if _controller.freecam{
        if _mouse.pressed(MouseButton::Right){
            _controller.freecam_yaw+=_motion.delta.x*MOUSE_SENS;
            _controller.freecam_pitch=(
                _controller.freecam_pitch-_motion.delta.y*MOUSE_SENS
            ).clamp(-1.54,1.54);
        }

        let _cos_pitch=_controller.freecam_pitch.cos();

        let _forward=Vec3::new(
            _controller.freecam_yaw.sin()*_cos_pitch,
            _controller.freecam_pitch.sin(),
            -_controller.freecam_yaw.cos()*_cos_pitch,
        ).normalize_or_zero();

        let _right=Vec3::new(
            _controller.freecam_yaw.cos(),
            0.0,
            _controller.freecam_yaw.sin(),
        ).normalize_or_zero();

        let mut _direction=Vec3::ZERO;

        if _keys.pressed(KeyCode::KeyW){_direction+=_forward;}
        if _keys.pressed(KeyCode::KeyS){_direction-=_forward;}
        if _keys.pressed(KeyCode::KeyD){_direction+=_right;}
        if _keys.pressed(KeyCode::KeyA){_direction-=_right;}
        if _keys.pressed(KeyCode::Space){_direction+=Vec3::Y;}
        if _keys.pressed(KeyCode::ControlLeft){_direction-=Vec3::Y;}

        let _speed=if _keys.pressed(KeyCode::ShiftLeft){
            80.0
        }else{
            20.0
        };

        _cam.translation+=_direction.normalize_or_zero()*_speed*_dt;

        let _look=Transform::from_translation(_cam.translation)
            .looking_at(_cam.translation+_forward,Vec3::Y);

        _cam.rotation=_look.rotation;
        return;
    }

    let _up_d=_controller.position.normalize();
    let _up=to_vec(_up_d);

    let mut _heading=(
        _controller.heading-_up*_controller.heading.dot(_up)
    ).normalize_or_zero();

    if _heading.length_squared()<0.001{
        let _reference=if _up.y.abs()<0.9{
            Vec3::NEG_Z
        }else{
            Vec3::X
        };

        _heading=(
            _reference-_up*_reference.dot(_up)
        ).normalize_or_zero();
    }

    if _mouse.pressed(MouseButton::Right){
        _heading=Quat::from_axis_angle(
            _up,
            -_motion.delta.x*MOUSE_SENS,
        )*_heading;

        _controller.pitch=(
            _controller.pitch-_motion.delta.y*MOUSE_SENS
        ).clamp(-1.54,1.54);
    }

    _controller.heading=_heading;

    let _right=_heading.cross(_up).normalize_or_zero();
    let mut _wish=Vec3::ZERO;

    if _keys.pressed(KeyCode::KeyW){_wish+=_heading;}
    if _keys.pressed(KeyCode::KeyS){_wish-=_heading;}
    if _keys.pressed(KeyCode::KeyD){_wish+=_right;}
    if _keys.pressed(KeyCode::KeyA){_wish-=_right;}

    _wish=_wish.normalize_or_zero();

    let _speed=if _keys.pressed(KeyCode::ShiftLeft){
        SPRINT_SPEED
    }else{
        WALK_SPEED
    };

    let _radial_speed=_controller.velocity.dot(_up_d);
    let mut _horizontal_velocity=_controller.velocity-_up_d*_radial_speed;
    let _target_velocity=to_dvec(_wish)*_speed;
    let _difference=_target_velocity-_horizontal_velocity;

    let _max_change=if _wish.length_squared()>0.001{
        ACCELERATION*_dt as f64
    }else{
        DECELERATION*_dt as f64
    };

    if _difference.length()>_max_change{
        _horizontal_velocity+=_difference.normalize()*_max_change;
    }else{
        _horizontal_velocity=_target_velocity;
    }

    let mut _vertical_speed=_radial_speed;

    if _controller.grounded&&_keys.just_pressed(KeyCode::Space){
        _vertical_speed=JUMP_SPEED;
        _controller.grounded=false;
    }

    _controller.velocity=_horizontal_velocity+_up_d*_vertical_speed;
    _controller.velocity-=_up_d*GRAVITY*_dt as f64;
   let _velocity=_controller.velocity;
_controller.position+=_velocity*_dt as f64;

    let _new_up=_controller.position.normalize();

    if _new_up.length_squared()>0.001{
        let _surface_radius=_res.planet.radius()
            +_res.planet.surface_height_at(_new_up);

        let _feet_radius=_controller.position.length();

        if _feet_radius<=_surface_radius+0.03{
            _controller.position=_new_up*(_surface_radius+0.03);

            let _new_radial_speed=_controller.velocity.dot(_new_up);

            if _new_radial_speed<0.0{
                _controller.velocity-=_new_up*_new_radial_speed;
            }

            _controller.grounded=true;
        }else{
            _controller.grounded=false;
        }
    }

    let _player_up=to_vec(_controller.position.normalize());
    let _eye=to_vec(_controller.position)+_player_up*EYE_HEIGHT;

    let _view_forward=_controller.heading*_controller.pitch.cos()
        +_player_up*_controller.pitch.sin();

    let _look=Transform::from_translation(_eye)
        .looking_at(_eye+_view_forward,_player_up);

    _cam.translation=_eye;
    _cam.rotation=_look.rotation;
}

fn stream_chunks(
    mut _commands:Commands,
    mut _meshes:ResMut<Assets<Mesh>>,
    mut _res:ResMut<PlanetRes>,
    _settings:Res<StreamSettings>,
    _cam:Single<&Transform,With<PlanetCam>>,
){
    let _pos=to_dvec(_cam.translation);

    if _pos.length()<1.0{
        return;
    }

    let _dir=_pos.normalize();
    let _view=_settings.view_distance/_res.planet.radius();
    let _unload=_view*1.15+0.005;
    let _candidates=_res.planet.chunks_near(_dir,_view);

    let _far:Vec<ChunkKey>=_res.loaded.keys().copied()
        .filter(|_key|_res.planet.chunk_gap(*_key,_dir)>_unload)
        .collect();

    for _key in _far{
        if let Some((_entity,_))=_res.loaded.remove(&_key){
            _commands.entity(_entity).despawn();
        }
    }

    let mut _built=0;

    for (_key,_) in _candidates{
        if _built>=_settings.budget{
            break;
        }

        if _res.loaded.contains_key(&_key){
            continue;
        }

        let _handle=_meshes.add(
            planet_mesh::build_chunk_mesh(&_res.planet,_key)
        );

        let _entity=_commands.spawn((
            Mesh3d(_handle.clone()),
            MeshMaterial3d(_res.material.clone()),
            DespawnOnExit(AppState::Planet),
        )).id();

        _res.loaded.insert(_key,(_entity,_handle));
        _built+=1;
    }

    if !_res.generated{
        _res.generated=_res.initial_chunks.iter()
            .all(|_key|_res.loaded.contains_key(_key));
    }
}

fn tool_hotkeys(
    _keys:Res<ButtonInput<KeyCode>>,
    mut _tool:ResMut<FlattenTool>,
){
    if _keys.just_pressed(KeyCode::Tab){
        _tool.mode=_tool.mode.toggled();
    }

    if _keys.just_pressed(KeyCode::BracketRight){
        _tool.radius+=2.5;
    }

    if _keys.just_pressed(KeyCode::BracketLeft){
        _tool.radius=(_tool.radius-2.5).max(2.5);
    }

    if _keys.just_pressed(KeyCode::Equal){
        _tool.margin+=2.5;
    }

    if _keys.just_pressed(KeyCode::Minus){
        _tool.margin=(_tool.margin-2.5).max(0.0);
    }
}

fn flatten_click(
    _mouse:Res<ButtonInput<MouseButton>>,
    _window:Single<&Window,With<PrimaryWindow>>,
    _camera:Single<(&Camera,&GlobalTransform),With<PlanetCam>>,
    _tool:Res<FlattenTool>,
    mut _res:ResMut<PlanetRes>,
    mut _meshes:ResMut<Assets<Mesh>>,
){
    if !_res.generated||!_mouse.just_pressed(MouseButton::Left){
        return;
    }

    let Some(_cursor)=_window.cursor_position() else{
        return;
    };

    let (_camera,_cam_tf)=_camera.into_inner();

    let Ok(_ray)=_camera.viewport_to_world(_cam_tf,_cursor) else{
        return;
    };

    let _origin=to_dvec(_ray.origin);
    let _direction=to_dvec(*_ray.direction);

    let Some(_hit)=_res.planet.raycast(_origin,_direction,10000.0) else{
        return;
    };

    let _report=_res.planet.flatten(
        _hit,
        _tool.radius,
        _tool.margin,
        _tool.mode,
    );

    info!(
        "flattened {} vertices, {} chunks to rebuild",
        _report.vertices,
        _report.dirty.len(),
    );

    remesh(&_res,&_report.dirty,&mut _meshes);
}

fn remesh(
    _res:&PlanetRes,
    _dirty:&[ChunkKey],
    _meshes:&mut Assets<Mesh>,
){
    for &_key in _dirty{
        if let Some((_,_handle))=_res.loaded.get(&_key){
            if let Some(mut _mesh)=_meshes.get_mut(_handle){
                *_mesh=planet_mesh::build_chunk_mesh(&_res.planet,_key);
            }
        }
    }
}

fn update_hud(
    _tool:Res<FlattenTool>,
    _settings:Res<StreamSettings>,
    _res:Res<PlanetRes>,
    _controller:Res<ControllerState>,
    mut _hud:Single<&mut Text,With<Hud>>,
){
    let _done=_res.initial_chunks.iter()
        .filter(|_key|_res.loaded.contains_key(*_key))
        .count();

    let _text=if !_res.generated{
        format!(
            "GENERATING PLANET\nINITIAL CHUNKS: {}/{}\nBUILD BUDGET: {} CHUNKS/FRAME\nF5: DEBUG",
            _done,
            _res.initial_chunks.len(),
            _settings.budget,
        )
    }else if !_controller.debug{
        format!(
            "PLANET TEST\nMODE: {}\nWASD: MOVE   SHIFT: SPRINT\nSPACE: JUMP   RMB: LOOK\nF4: FREE CAMERA   F5: DEBUG\nTAB: FLATTEN MODE   LMB: APPLY\n[ ]: RADIUS   - / =: MARGIN\nFLATTEN: {:?}",
            if _controller.freecam{"FREE CAMERA"}else{"PLAYER"},
            _tool.mode,
        )
    }else{
        let _up=_controller.position.normalize();

        let _height=_controller.position.length()
            -_res.planet.radius()
            -_res.planet.surface_height_at(_up);

        format!(
            "PLANET DEBUG\nMODE: {}\nPOSITION: {:.2} {:.2} {:.2}\nVELOCITY: {:.2} M/S\nHEIGHT: {:.2} M\nGROUNDED: {}\nGRAVITY: {} M/S2\nCHUNKS LOADED: {}\nVIEW DISTANCE: {} M\nEDITED POINTS: {}\nFLATTEN MODE: {:?}\nRADIUS: {:.1} M   MARGIN: {:.1} M\nF4: FREE CAMERA   F5: DEBUG",
            if _controller.freecam{"FREE CAMERA"}else{"PLAYER"},
            _controller.position.x,
            _controller.position.y,
            _controller.position.z,
            _controller.velocity.length(),
            _height,
            _controller.grounded,
            GRAVITY,
            _res.loaded.len(),
            _settings.view_distance,
            _res.planet.edit_count(),
            _tool.mode,
            _tool.radius,
            _tool.margin,
        )
    };

    if _hud.as_str()!=_text{
        _hud.clear();
        _hud.push_str(&_text);
    }
}