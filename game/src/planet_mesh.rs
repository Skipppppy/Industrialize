use bevy::asset::RenderAssetUsages;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use sim::planet::{ChunkKey,Planet};

const _cells_per_face:f64=4096.0;
const _texture_tiles_per_face:f64=1024.0;

pub fn build_chunk_mesh(_planet:&Planet,_key:ChunkKey)->Mesh{
    let _chunk=_planet.chunk_cells();
    let _side=_chunk+1;
    let _face=_key.face as usize;
    let _start_i=_key.cx*_chunk;
    let _start_j=_key.cy*_chunk;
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

            let _u=(_i_global as f64/_cells_per_face)
                *_texture_tiles_per_face;

            let _v=(_j_global as f64/_cells_per_face)
                *_texture_tiles_per_face;

            _positions.push([
                _position.x as f32,
                _position.y as f32,
                _position.z as f32,
            ]);

            _normals.push([
                _direction.x as f32,
                _direction.y as f32,
                _direction.z as f32,
            ]);

            _uvs.push([
                _u as f32,
                _v as f32,
            ]);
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
                _a,_b,_c,
                _d,_c,_b,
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
