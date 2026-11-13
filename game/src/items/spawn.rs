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

            for _x in [-1.0_f32,1.0_f32]{
                for _y in [-1.0_f32,1.0_f32]{
                    for _z in [-1.0_f32,1.0_f32]{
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

pub(super) fn update_item_physics(
    _time:Res<Time>,
    _planet:Option<Res<planet_res>>,
    mut _items:Query<(
        &mut Transform,
        &mut item_physics,
        &item_hitbox,
    ),With<world_item>>,
){
    let _dt=_time.delta_secs().min(0.02);
    let _planet=_planet.as_deref();

    for (
        mut _transform,
        mut _physics,
        _hitbox,
    ) in &mut _items{
        let _scale=_transform.scale.abs();
        let _center_local=_hitbox._center*_scale;
        let _half=_hitbox._half_extents*_scale;
        let _size=_half*2.0;
        let _mass=(8.0*_half.x*_half.y*_half.z).max(0.05);
        let _inverse_inertia=Vec3::new(
            12.0/(_mass*(_size.y*_size.y+_size.z*_size.z).max(0.0001)),
            12.0/(_mass*(_size.x*_size.x+_size.z*_size.z).max(0.0001)),
            12.0/(_mass*(_size.x*_size.x+_size.y*_size.y).max(0.0001)),
        );

        let _center_of_mass=_transform.translation
            +_transform.rotation*_center_local;
        let _up=_center_of_mass.normalize_or_zero();

        if _up==Vec3::ZERO{
            continue;
        }

        let _gravity=if let Some(_planet)=_planet{
            let _radius=_planet._planet.radius() as f32;
            (_planet._surface_gravity as f32)
                *(_radius/_center_of_mass.length().max(0.001)).powi(2)
        }else{
            _physics._gravity.max(0.0)
        };

        if _planet.is_some(){
            _physics._velocity-=_up*_gravity*_dt;
        }else{
            _physics._velocity.y-=_gravity*_dt;
        }

        _transform.translation+=_physics._velocity*_dt;

        let _center_before_rotation=_transform.translation
            +_transform.rotation*_center_local;
        let _angular_speed=_physics._angular_velocity.length();

        if _angular_speed>0.0001{
            let _rotation=Quat::from_axis_angle(
                _physics._angular_velocity/_angular_speed,
                _angular_speed*_dt,
            );

            _transform.rotation=_rotation*_transform.rotation;
            _transform.translation=_center_before_rotation
                -_transform.rotation*_center_local;
        }

        let Some(_planet)=_planet else{
            _physics._angular_velocity*=0.995;
            continue;
        };

        for _ in 0..3{
            let mut _deepest_penetration=0.0f32;
            let mut _position_correction=Vec3::ZERO;

            for _x in [-1.0_f32,1.0_f32]{
                for _y in [-1.0_f32,1.0_f32]{
                    for _z in [-1.0_f32,1.0_f32]{
                        let _local_corner=_center_local+_half*Vec3::new(_x,_y,_z);
                        let _corner=_transform.translation
                            +_transform.rotation*_local_corner;
                        let _distance=_corner.length();

                        if _distance<0.001{
                            continue;
                        }

                        let _direction=_corner/_distance;
                        let _penetration=surface_radius(_planet,_direction)-_distance;

                        if _penetration>_deepest_penetration{
                            _deepest_penetration=_penetration;
                            _position_correction=_direction*_penetration;
                        }
                    }
                }
            }

            if _deepest_penetration>0.0005{
                _transform.translation+=_position_correction;
            }else{
                break;
            }
        }

        let mut _support_normal=Vec3::ZERO;
        let mut _support_count=0u32;

        for _ in 0..4{
            for _x in [-1.0_f32,1.0_f32]{
                for _y in [-1.0_f32,1.0_f32]{
                    for _z in [-1.0_f32,1.0_f32]{
                        let _local_corner=_center_local+_half*Vec3::new(_x,_y,_z);
                        let _corner=_transform.translation
                            +_transform.rotation*_local_corner;
                        let _distance=_corner.length();

                        if _distance<0.001{
                            continue;
                        }

                        let _direction=_corner/_distance;
                        let _ground_radius=surface_radius(_planet,_direction);
                        let _penetration=_ground_radius-_distance;

                        if _penetration< -0.015{
                            continue;
                        }

                        let _normal=surface_normal(_planet,_direction);
                        _support_normal+=_normal;
                        _support_count+=1;

                        let _contact_point=_corner+_direction*_penetration.max(0.0);
                        let _center_of_mass=_transform.translation
                            +_transform.rotation*_center_local;
                        let _lever=_contact_point-_center_of_mass;
                        let _contact_velocity=_physics._velocity
                            +_physics._angular_velocity.cross(_lever);
                        let _normal_speed=_contact_velocity.dot(_normal);

                        if _normal_speed>=-0.0005{
                            continue;
                        }

                        let _normal_mass=effective_mass(
                            _normal,
                            _lever,
                            _transform.rotation,
                            _inverse_inertia,
                            _mass,
                        ).max(0.0001);
                        let _normal_impulse=(-_normal_speed/_normal_mass).max(0.0);

                        apply_impulse(
                            &mut *_physics,
                            _normal*_normal_impulse,
                            _lever,
                            _transform.rotation,
                            _inverse_inertia,
                            _mass,
                        );

                        let _contact_velocity=_physics._velocity
                            +_physics._angular_velocity.cross(_lever);
                        let _tangent_velocity=_contact_velocity
                            -_normal*_contact_velocity.dot(_normal);
                        let _tangent_speed=_tangent_velocity.length();

                        if _tangent_speed>0.0001&&_normal_impulse>0.0{
                            let _tangent=_tangent_velocity/_tangent_speed;
                            let _tangent_mass=effective_mass(
                                _tangent,
                                _lever,
                                _transform.rotation,
                                _inverse_inertia,
                                _mass,
                            ).max(0.0001);
                            let _friction_impulse=(-_tangent_speed/_tangent_mass)
                                .clamp(-_normal_impulse*0.65,_normal_impulse*0.65);

                            apply_impulse(
                                &mut *_physics,
                                _tangent*_friction_impulse,
                                _lever,
                                _transform.rotation,
                                _inverse_inertia,
                                _mass,
                            );
                        }
                    }
                }
            }
        }

        if _support_count>0{
            let _normal=_support_normal.normalize_or_zero();
            let _support_speed=_physics._velocity.dot(_normal);

            if _support_speed>0.0&&_support_speed<0.15{
                _physics._velocity-=_normal*_support_speed;
            }

            _physics._angular_velocity*=0.985;
        }

        let _final_angular_speed=_physics._angular_velocity.length();

        if _final_angular_speed<0.0005{
            _physics._angular_velocity=Vec3::ZERO;
        }else if _final_angular_speed>12.0{
            _physics._angular_velocity=
                _physics._angular_velocity.normalize()*12.0;
        }
    }
}
