use std::collections::VecDeque;
use bevy::camera::primitives::Aabb;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot,WorldInstance};
use sim::glam::DVec3;
use sim::items::item_instance;
use crate::items::item_registry_resource;
use crate::planet_view::planet_res;
use crate::AppState;

#[derive(Resource,Default)]
pub(crate) struct item_spawn_queue(pub(crate) VecDeque<item_instance>);

#[derive(Component,Clone,Debug)]
pub struct world_item{
    pub _instance:item_instance,
}

#[derive(Component)]
pub struct item_physics{
    pub _velocity:Vec3,
    pub _angular_velocity:Vec3,
    pub _gravity:f32,
    pub _grounded:bool,
    pub _sleeping:bool,
    pub _sleep_timer:f32,
}

impl item_physics{
    pub fn wake(&mut self){
        self._sleeping=false;
        self._grounded=false;
        self._sleep_timer=0.0;
    }
}

#[derive(Component,Clone,Copy,Debug)]
pub struct item_hitbox{
    pub _radius:f32,
    pub _center:Vec3,
    pub _half_extents:Vec3,
}

#[derive(Component)]
pub(super) struct item_model_pending{
    _frames:u8,
}

pub(super) fn process_spawn_requests(
    mut _commands:Commands,
    mut _queue:ResMut<item_spawn_queue>,
    _registry:Res<item_registry_resource>,
    _asset_server:Res<AssetServer>,
    _cameras:Query<(&Camera,&GlobalTransform),With<Camera3d>>,
){
    let Some((_camera,_camera_transform))=_cameras
        .iter()
        .find(|(_camera,_)|_camera.is_active)
    else{
        return;
    };

    let _spawn_position=
        _camera_transform.translation()+
        *_camera_transform.forward()*3.0;

    while let Some(_instance)=_queue.0.pop_front(){
        let _id=_instance._id;

        let Some(_definition)=_registry.0.get(_id)else{
            error!("item definition not found: {}:{}",_id._parent,_id._sub);
            continue;
        };

        let Some(_model_path)=_definition._model.clone()else{
            error!("item has no model: {}:{}",_id._parent,_id._sub);
            continue;
        };

        if _model_path.trim().is_empty(){
            error!("item has empty model path: {}:{}",_id._parent,_id._sub);
            continue;
        }

        let _model_scale=_definition._model_scale;
        let _fallback_radius=_definition._fallback_hitbox_radius.max(0.05);
        let _name=_definition._name.clone();

        let _scene_handle=_asset_server.load(
            GltfAssetLabel::Scene(0).from_asset(_model_path)
        );

        _commands.spawn((
            WorldAssetRoot(_scene_handle),
            Transform::from_translation(_spawn_position)
                .with_scale(Vec3::splat(_model_scale)),
            world_item{
                _instance,
            },
            item_physics{
                _velocity:Vec3::ZERO,
                _angular_velocity:Vec3::ZERO,
                _gravity:18.0,
                _grounded:false,
                _sleeping:false,
                _sleep_timer:0.0,
            },
            item_hitbox{
                _radius:_fallback_radius,
                _center:Vec3::ZERO,
                _half_extents:Vec3::splat(_fallback_radius),
            },
            item_model_pending{
                _frames:0,
            },
            Name::new(_name),
            DespawnOnExit(AppState::Planet),
        ));
    }
}

pub(super) fn build_item_hitboxes(
    mut _commands:Commands,
    mut _roots:Query<(
        Entity,
        &GlobalTransform,
        &mut item_hitbox,
        &mut item_model_pending,
    ),(
        With<WorldInstance>,
        With<world_item>,
    )>,
    _children:Query<&Children>,
    _mesh_bounds:Query<
        (&Aabb,&GlobalTransform),
        With<Mesh3d>,
    >,
){
    for (
        _root,
        _root_transform,
        mut _hitbox,
        mut _pending,
    ) in &mut _roots{
        let _root_inverse=_root_transform.to_matrix().inverse();
        let mut _min=Vec3::splat(f32::INFINITY);
        let mut _max=Vec3::splat(f32::NEG_INFINITY);
        let mut _found_bounds=false;

        for _child in _children.iter_descendants::<Children>(_root){
            let Ok((_aabb,_mesh_transform))=_mesh_bounds.get(_child)else{
                continue;
            };

            let _aabb_center:Vec3=_aabb.center.into();
            let _aabb_half:Vec3=_aabb.half_extents.into();

            for _x in [-1.0_f32,1.0]{
                for _y in [-1.0_f32,1.0]{
                    for _z in [-1.0_f32,1.0]{
                        let _corner=_aabb_center+_aabb_half*Vec3::new(_x,_y,_z);
                        let _world_corner=_mesh_transform.transform_point(_corner);
                        let _local_corner=_root_inverse.transform_point3(_world_corner);

                        _min=_min.min(_local_corner);
                        _max=_max.max(_local_corner);
                        _found_bounds=true;
                    }
                }
            }
        }

        if _found_bounds{
            _hitbox._center=(_min+_max)*0.5;
            _hitbox._half_extents=((_max-_min)*0.5).max(Vec3::splat(0.025));
            _hitbox._radius=_hitbox._half_extents.length();
            _commands.entity(_root).remove::<item_model_pending>();
            continue;
        }

        _pending._frames=_pending._frames.saturating_add(1);

        if _pending._frames>=10{
            _commands.entity(_root).remove::<item_model_pending>();
        }
    }
}

fn surface_radius(
    _planet:&planet_res,
    _direction:Vec3,
)->f32{
    let _direction=_direction.normalize_or_zero();

    let _direction_d=DVec3::new(
        _direction.x as f64,
        _direction.y as f64,
        _direction.z as f64,
    );

    (
        _planet._planet.radius()+
        _planet._planet.surface_height_at(_direction_d)
    ) as f32
}

fn surface_normal(
    _planet:&planet_res,
    _direction:Vec3,
)->Vec3{
    let _up=_direction.normalize_or_zero();

    if _up==Vec3::ZERO{
        return Vec3::Y;
    }

    let _axis=if _up.y.abs()<0.9{Vec3::Y}else{Vec3::X};
    let _tangent_x=_axis.cross(_up).normalize_or_zero();
    let _tangent_z=_up.cross(_tangent_x).normalize_or_zero();

    let _base_radius=surface_radius(_planet,_up).max(1.0);
    let _epsilon=1.0/_base_radius;

    let _radius_x_plus=surface_radius(_planet,(_up+_tangent_x*_epsilon).normalize());
    let _radius_x_minus=surface_radius(_planet,(_up-_tangent_x*_epsilon).normalize());
    let _radius_z_plus=surface_radius(_planet,(_up+_tangent_z*_epsilon).normalize());
    let _radius_z_minus=surface_radius(_planet,(_up-_tangent_z*_epsilon).normalize());

    let _distance=2.0*_base_radius*_epsilon;

    let _slope_x=(_radius_x_plus-_radius_x_minus)/_distance;
    let _slope_z=(_radius_z_plus-_radius_z_minus)/_distance;

    (_up-_tangent_x*_slope_x-_tangent_z*_slope_z).normalize_or_zero()
}

fn support_points(
    _transform:&Transform,
    _center_local:Vec3,
    _half:Vec3,
    _up:Vec3,
)->[Vec3;4]{
    let _axes=[
        _transform.rotation*Vec3::X,
        _transform.rotation*Vec3::Y,
        _transform.rotation*Vec3::Z,
    ];

    let _halves=[_half.x,_half.y,_half.z];

    let _alignments=[
        _axes[0].dot(_up).abs(),
        _axes[1].dot(_up).abs(),
        _axes[2].dot(_up).abs(),
    ];

    let _support_axis=if _alignments[0]>=_alignments[1]
        &&_alignments[0]>=_alignments[2]
    {
        0
    }else if _alignments[1]>=_alignments[2]{
        1
    }else{
        2
    };

    let _dot=_axes[_support_axis].dot(_up);
    let _support_sign=if _dot>=0.0{-1.0}else{1.0};

    let _center=_transform.translation
        +_transform.rotation*_center_local;

    let _base=_center
        +_axes[_support_axis]*(_support_sign*_halves[_support_axis]);

    let _other_a=(_support_axis+1)%3;
    let _other_b=(_support_axis+2)%3;

    std::array::from_fn(|_index|{
        let _sign_a=if _index&1==0{-1.0}else{1.0};
        let _sign_b=if _index&2==0{-1.0}else{1.0};

        _base
            +_axes[_other_a]*(_halves[_other_a]*_sign_a)
            +_axes[_other_b]*(_halves[_other_b]*_sign_b)
    })
}

fn inverse_inertia_world(
    _rotation:Quat,
    _inverse_inertia:Vec3,
    _vector:Vec3,
)->Vec3{
    let _local=_rotation.inverse()*_vector;
    _rotation*(_local*_inverse_inertia)
}

fn effective_mass(
    _direction:Vec3,
    _lever:Vec3,
    _rotation:Quat,
    _inverse_inertia:Vec3,
    _mass:f32,
)->f32{
    let _angular_delta=inverse_inertia_world(
        _rotation,
        _inverse_inertia,
        _lever.cross(_direction),
    );

    1.0/_mass+_direction.dot(_angular_delta.cross(_lever))
}

fn apply_impulse(
    _physics:&mut item_physics,
    _impulse:Vec3,
    _lever:Vec3,
    _rotation:Quat,
    _inverse_inertia:Vec3,
    _mass:f32,
){
    _physics._velocity+=_impulse/_mass;

    _physics._angular_velocity+=inverse_inertia_world(
        _rotation,
        _inverse_inertia,
        _lever.cross(_impulse),
    );
}

fn rotate_item(
    _transform:&mut Transform,
    _physics:&item_physics,
    _center_local:Vec3,
    _dt:f32,
){
    let _center=_transform.translation
        +_transform.rotation*_center_local;

    let _angular_speed=_physics._angular_velocity.length();

    if _angular_speed<=0.0001{
        return;
    }

    let _rotation=Quat::from_axis_angle(
        _physics._angular_velocity/_angular_speed,
        _angular_speed*_dt,
    );

    _transform.rotation=_rotation*_transform.rotation;

    _transform.translation=_center
        -_transform.rotation*_center_local;
}

pub(super) fn update_item_physics(
    _time:Res<Time>,
    _planet:Option<Res<planet_res>>,
    mut _items:Query<(
        &mut Transform,
        &mut item_physics,
        &item_hitbox,
    ),(
        With<world_item>,
        Without<item_model_pending>,
    )>,
){
    let _dt=_time.delta_secs().min(0.02);
    let _planet=_planet.as_deref();

    for (
        mut _transform,
        mut _physics,
        _hitbox,
    ) in &mut _items{
        if _physics._sleeping{
            continue;
        }

        let _scale=_transform.scale.abs();
        let _center_local=_hitbox._center*_scale;
        let _half=(_hitbox._half_extents*_scale).max(Vec3::splat(0.025));

        let Some(_planet)=_planet else{
            _physics._velocity.y-=_physics._gravity.max(0.0)*_dt;
            _transform.translation+=_physics._velocity*_dt;

            rotate_item(
                &mut _transform,
                &_physics,
                _center_local,
                _dt,
            );

            continue;
        };

        let _center_of_mass=_transform.translation
            +_transform.rotation*_center_local;

        let _up=_center_of_mass.normalize_or_zero();

        if _up==Vec3::ZERO{
            continue;
        }

        let _planet_radius=_planet._planet.radius() as f32;

        let _gravity=(_planet._surface_gravity as f32)
            *(_planet_radius/_center_of_mass.length().max(0.001)).powi(2);

        _physics._velocity-=_up*_gravity*_dt;

        _transform.translation+=_physics._velocity*_dt;

        rotate_item(
            &mut _transform,
            &_physics,
            _center_local,
            _dt,
        );

        let _size=_half*2.0;
        let _mass=(8.0*_half.x*_half.y*_half.z).max(0.05);

        let _inverse_inertia=Vec3::new(
            12.0/(_mass*(_size.y*_size.y+_size.z*_size.z).max(0.0001)),
            12.0/(_mass*(_size.x*_size.x+_size.z*_size.z).max(0.0001)),
            12.0/(_mass*(_size.x*_size.x+_size.y*_size.y).max(0.0001)),
        );

        let mut _contact_count=0u32;
        let mut _support_normal=Vec3::ZERO;

        for _pass in 0..2{
            let _center_of_mass=_transform.translation
                +_transform.rotation*_center_local;

            let _up=_center_of_mass.normalize_or_zero();

            if _up==Vec3::ZERO{
                break;
            }

            let _points=support_points(
                &_transform,
                _center_local,
                _half,
                _up,
            );

            let mut _deepest_penetration=0.0f32;
            let mut _correction_direction=Vec3::ZERO;

            for _point in _points{
                let _distance=_point.length();

                if _distance<0.001{
                    continue;
                }

                let _direction=_point/_distance;
                let _penetration=surface_radius(_planet,_direction)-_distance;

                if _penetration>_deepest_penetration{
                    _deepest_penetration=_penetration;
                    _correction_direction=_direction;
                }
            }

            if _deepest_penetration>0.001{
                _transform.translation+=_correction_direction
                    *(_deepest_penetration+0.001);
            }

            let _center_of_mass=_transform.translation
                +_transform.rotation*_center_local;

            let _up=_center_of_mass.normalize_or_zero();

            let _points=support_points(
                &_transform,
                _center_local,
                _half,
                _up,
            );

            _contact_count=0;
            _support_normal=Vec3::ZERO;

            for _point in _points{
                let _distance=_point.length();

                if _distance<0.001{
                    continue;
                }

                let _direction=_point/_distance;
                let _ground_radius=surface_radius(_planet,_direction);
                let _penetration=_ground_radius-_distance;

                if _penetration< -0.015{
                    continue;
                }

                _contact_count+=1;

                let _normal=surface_normal(_planet,_direction);
                _support_normal+=_normal;

                let _contact_point=_point
                    +_direction*_penetration.max(0.0);

                let _lever=_contact_point-_center_of_mass;

                let _contact_velocity=_physics._velocity
                    +_physics._angular_velocity.cross(_lever);

                let _normal_speed=_contact_velocity.dot(_normal);

                let mut _normal_impulse=0.0;

                if _normal_speed< -0.005{
                    let _normal_mass=effective_mass(
                        _normal,
                        _lever,
                        _transform.rotation,
                        _inverse_inertia,
                        _mass,
                    ).max(0.0001);

                    _normal_impulse=(-_normal_speed/_normal_mass).max(0.0);

                    apply_impulse(
                        &mut _physics,
                        _normal*_normal_impulse,
                        _lever,
                        _transform.rotation,
                        _inverse_inertia,
                        _mass,
                    );
                }

                let _contact_velocity=_physics._velocity
                    +_physics._angular_velocity.cross(_lever);

                let _tangent_velocity=_contact_velocity
                    -_normal*_contact_velocity.dot(_normal);

                let _tangent_speed=_tangent_velocity.length();

                if _tangent_speed>0.001&&_normal_impulse>0.0{
                    let _tangent=_tangent_velocity/_tangent_speed;

                    let _tangent_mass=effective_mass(
                        _tangent,
                        _lever,
                        _transform.rotation,
                        _inverse_inertia,
                        _mass,
                    ).max(0.0001);

                    let _friction_impulse=(-_tangent_speed/_tangent_mass)
                        .clamp(
                            -_normal_impulse*0.7,
                            _normal_impulse*0.7,
                        );

                    apply_impulse(
                        &mut _physics,
                        _tangent*_friction_impulse,
                        _lever,
                        _transform.rotation,
                        _inverse_inertia,
                        _mass,
                    );
                }
            }
        }

        _physics._grounded=_contact_count>0;

        if _physics._grounded{
            let _normal=_support_normal.normalize_or_zero();

            if _normal!=Vec3::ZERO{
                let _normal_speed=_physics._velocity.dot(_normal);

                if _normal_speed<0.0{
                    _physics._velocity-=_normal*_normal_speed;
                }

                let _tangent_velocity=_physics._velocity
                    -_normal*_physics._velocity.dot(_normal);

                let _friction=(1.0-(-4.0*_dt).exp()).clamp(0.0,1.0);

                _physics._velocity-=_tangent_velocity*_friction;
            }

            _physics._angular_velocity*=(-5.0*_dt).exp();

            let _linear_speed=_physics._velocity.length();
            let _angular_speed=_physics._angular_velocity.length();

            if _linear_speed<0.05&&_angular_speed<0.08{
                _physics._sleep_timer+=_dt;
            }else{
                _physics._sleep_timer=0.0;
            }

            if _physics._sleep_timer>=0.45{
                _physics._sleeping=true;
                _physics._velocity=Vec3::ZERO;
                _physics._angular_velocity=Vec3::ZERO;
            }
        }else{
            _physics._sleep_timer=0.0;
        }
    }
}