use std::f64::consts::{PI,TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use sim::glam::DVec3;
use sim::planet::{ChunkKey,Planet};

const _texture_tile_size:f64=8.0;

fn surface_normal(
    _planet:&Planet,
    _direction:DVec3,
)->DVec3{
    let _up=_direction.normalize_or_zero();

    if _up==DVec3::ZERO{
        return DVec3::Y;
    }

    let _reference=if _up.y.abs()<0.9{
        DVec3::Y
    }else{
        DVec3::X
    };

    let _tangent_x=_reference.cross(_up).normalize_or_zero();
    let _tangent_z=_up.cross(_tangent_x).normalize_or_zero();

    let _base_radius=(
        _planet.radius()
        +_planet.surface_height_at(_up)
    ).max(1.0);

    let _epsilon=(
        _planet.cell_size()/_planet.radius().max(1.0)*0.5
    ).clamp(0.000001,0.01);

    let _radius_x_plus=
        _planet.radius()
        +_planet.surface_height_at(
            (_up+_tangent_x*_epsilon).normalize()
        );

    let _radius_x_minus=
        _planet.radius()
        +_planet.surface_height_at(
            (_up-_tangent_x*_epsilon).normalize()
        );

    let _radius_z_plus=
        _planet.radius()
        +_planet.surface_height_at(
            (_up+_tangent_z*_epsilon).normalize()
        );

    let _radius_z_minus=
        _planet.radius()
        +_planet.surface_height_at(
            (_up-_tangent_z*_epsilon).normalize()
        );

    let _distance=2.0*_base_radius*_epsilon;

    let _slope_x=(_radius_x_plus-_radius_x_minus)/_distance;
    let _slope_z=(_radius_z_plus-_radius_z_minus)/_distance;

    (
        _up
        -_tangent_x*_slope_x
        -_tangent_z*_slope_z
    ).normalize_or_zero()
}

pub fn build_chunk_mesh(_planet:&Planet,_key:ChunkKey)->Mesh{
    let _chunk=_planet.chunk_cells();
    let _side=_chunk+1;
    let _face=_key.face as usize;
    let _start_i=_key.cx*_chunk;
    let _start_j=_key.cy*_chunk;
    let _radius=_planet.radius();
    let _uv_period=(TAU*_radius/_texture_tile_size) as f32;
    let _capacity=(_side*_side) as usize;

    let mut _positions=Vec::with_capacity(_capacity);
    let mut _normals=Vec::with_capacity(_capacity);
    let mut _uvs=Vec::with_capacity(_capacity);

    for _j in 0..=_chunk{
        for _i in 0..=_chunk{
            let _i_global=_start_i+_i;
            let _j_global=_start_j+_j;

            let _position=_planet.vertex_position(
                _face,
                _i_global,
                _j_global,
            );

            let _direction=_planet.vertex_dir(
                _face,
                _i_global,
                _j_global,
            );

            let _normal=surface_normal(
                _planet,
                _direction,
            );

            let _longitude=_direction.z.atan2(_direction.y);
            let _latitude=_direction.x.clamp(-1.0,1.0).asin();

            let _u=(
                _longitude/TAU+0.5
            ) as f32*_uv_period;

            let _v=(
                _latitude/PI+0.5
            ) as f32*(
                (PI*_radius/_texture_tile_size) as f32
            );

            _positions.push([
                _position.x as f32,
                _position.y as f32,
                _position.z as f32,
            ]);

            _normals.push([
                _normal.x as f32,
                _normal.y as f32,
                _normal.z as f32,
            ]);

            _uvs.push([_u,_v]);
        }
    }

    let _min_u=_uvs.iter()
        .map(|_uv|_uv[0])
        .fold(f32::MAX,f32::min);

    let _max_u=_uvs.iter()
        .map(|_uv|_uv[0])
        .fold(f32::MIN,f32::max);

    if _max_u-_min_u>_uv_period*0.5{
        for _uv in &mut _uvs{
            if _uv[0]<_uv_period*0.5{
                _uv[0]+=_uv_period;
            }
        }
    }

    let mut _indices=Vec::with_capacity(
        (_chunk*_chunk*6) as usize
    );

    for _j in 0.._chunk{
        for _i in 0.._chunk{
            let _a=_j*_side+_i;
            let _b=_a+1;
            let _c=_a+_side;
            let _d=_c+1;

            _indices.extend_from_slice(&[
                _a,
                _b,
                _c,
                _d,
                _c,
                _b,
            ]);
        }
    }

    let mut _mesh=Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD|RenderAssetUsages::RENDER_WORLD,
    );

    _mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        _positions,
    );

    _mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        _normals,
    );

    _mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        _uvs,
    );

    _mesh.insert_indices(Indices::U32(_indices));
    _mesh
}