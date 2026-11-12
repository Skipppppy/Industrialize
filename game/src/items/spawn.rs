use std::collections::VecDeque;

use bevy::camera::primitives::Aabb;
use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot,WorldInstance};

use sim::glam::DVec3;
use sim::items::item_instance;

use crate::items::item_registry_resource;
use crate::planet_view::PlanetRes;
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
    pub _gravity:f32,
}

#[derive(Component,Clone,Copy,Debug)]
pub struct item_hitbox{
    pub _radius:f32,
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
            error!(
                "item definition not found: {}:{}",
                _id._parent,
                _id._sub
            );
            continue;
        };

        let Some(_model_path)=_definition._model.clone()else{
            error!(
                "item has no model: {}:{}",
                _id._parent,
                _id._sub
            );
            continue;
        };

        if _model_path.trim().is_empty(){
            error!(
                "item has empty model path: {}:{}",
                _id._parent,
                _id._sub
            );
            continue;
        }

        let _model_scale=_definition._model_scale;
        let _fallback_radius=_definition._fallback_hitbox_radius;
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
                _gravity:18.0,
            },
            item_hitbox{
                _radius:_fallback_radius,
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
        let mut _found_bounds=false;
        let mut _calculated_radius=0.0f32;

        for _child in _children.iter_descendants::<Children>(_root){
            let Ok((_aabb,_mesh_transform))=_mesh_bounds.get(_child)else{
                continue;
            };

            let _center=_mesh_transform
                .transform_point(_aabb.center.into());

            let _mesh_radius=_mesh_transform
                .radius_vec3a(_aabb.half_extents);

            let _distance=_center
                .distance(_root_transform.translation());

            let _candidate_radius=_distance+_mesh_radius;

            _calculated_radius=_calculated_radius
                .max(_candidate_radius);

            _found_bounds=true;
        }

        if _found_bounds{
            _hitbox._radius=_calculated_radius.max(0.05);

            _commands.entity(_root)
                .remove::<item_model_pending>();

            continue;
        }

        _pending._frames=_pending._frames.saturating_add(1);

        if _pending._frames>=10{
            _commands.entity(_root)
                .remove::<item_model_pending>();
        }
    }
}

fn surface_radius(
    _planet:&PlanetRes,
    _direction:Vec3,
)->f32{
    let _direction=_direction.normalize_or_zero();

    let _direction_d=DVec3::new(
        _direction.x as f64,
        _direction.y as f64,
        _direction.z as f64,
    );

    (
        _planet.planet.radius()+
        _planet.planet.surface_height_at(_direction_d)
    ) as f32
}

pub(super) fn update_item_physics(
    _time:Res<Time>,
    _planet:Res<PlanetRes>,
    mut _items:Query<(
        &mut Transform,
        &mut item_physics,
        &item_hitbox,
    ),With<world_item>>,
){
    let _dt=_time.delta_secs().min(0.05);

    for (
        mut _transform,
        mut _physics,
        _hitbox,
    ) in &mut _items{
        let _up=_transform.translation.normalize_or_zero();

        if _up==Vec3::ZERO{
            continue;
        }

        let _gravity=_physics._gravity;

        _physics._velocity-=_up*_gravity*_dt;

        _transform.translation+=_physics._velocity*_dt;

        let _direction=_transform.translation.normalize_or_zero();

        if _direction==Vec3::ZERO{
            continue;
        }

        let _ground_radius=surface_radius(
            &_planet,
            _direction,
        );

        let _min_distance=_ground_radius+_hitbox._radius;
        let _distance=_transform.translation.length();

        if _distance<_min_distance{
            _transform.translation=_direction*_min_distance;

            let _normal_velocity=_physics._velocity.dot(_direction);

            if _normal_velocity<0.0{
                _physics._velocity-=_direction*_normal_velocity;
            }

            _physics._velocity*=0.85;

            if _physics._velocity.length_squared()<0.0025{
                _physics._velocity=Vec3::ZERO;
            }
        }
    }
}