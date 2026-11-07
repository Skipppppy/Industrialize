use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};
use sim::glam::DVec3;
use sim::planet::{ChunkKey,Planet};

fn surface_position(_planet:&Planet,_direction:DVec3)->DVec3{
    let _dir=_direction.normalize();
    let _height=_planet.surface_height_at(_dir);
    _dir*(_planet.radius()+_height)
}

fn vertex_normal(
    _planet:&Planet,
    _direction:DVec3,
    _epsilon:f64,
)->DVec3{
    let _dir=_direction.normalize();

    let _reference=if _dir.y.abs()<0.9{
        DVec3::Y
    }else{
        DVec3::X
    };

    let _east=_reference.cross(_dir).normalize();
    let _north=_dir.cross(_east).normalize();

    let _east_a=surface_position(
        _planet,
        (_dir-_east*(_epsilon/_planet.radius())).normalize(),
    );

    let _east_b=surface_position(
        _planet,
        (_dir+_east*(_epsilon/_planet.radius())).normalize(),
    );

    let _north_a=surface_position(
        _planet,
        (_dir-_north*(_epsilon/_planet.radius())).normalize(),
    );

    let _north_b=surface_position(
        _planet,
        (_dir+_north*(_epsilon/_planet.radius())).normalize(),
    );

    let _normal=(_east_b-_east_a)
        .cross(_north_b-_north_a)
        .normalize();

    if _normal.length_squared()<0.001{
        _dir
    }else if _normal.dot(_dir)<0.0{
        -_normal
    }else{
        _normal
    }
}

pub fn build_chunk_mesh(
    _planet:&Planet,
    _key:ChunkKey,
)->Mesh{
    let _chunk=_planet.chunk_cells() as usize;
    let _size=_chunk+1;
    let _face=_key.face as usize;

    let _start_x=_key.cx*_planet.chunk_cells();
    let _start_y=_key.cy*_planet.chunk_cells();

    let _uv_step=_planet.cell_size() as f32/4.0;
    let _epsilon=(_planet.cell_size()*0.5).max(0.05);

    let mut _positions=Vec::with_capacity(_size*_size);
    let mut _normals=Vec::with_capacity(_size*_size);
    let mut _uvs=Vec::with_capacity(_size*_size);
    let mut _colors:Vec<[f32;4]>=Vec::with_capacity(_size*_size);

    for _y in 0.._size{
        for _x in 0.._size{
            let _i=_start_x+_x as u32;
            let _j=_start_y+_y as u32;

            let _position=_planet.vertex_position(_face,_i,_j);
            let _direction=_planet.vertex_dir(_face,_i,_j);
            let _normal=vertex_normal(
                _planet,
                _direction,
                _epsilon,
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

            _uvs.push([
                _i as f32*_uv_step,
                _j as f32*_uv_step,
            ]);

            _colors.push([1.0,1.0,1.0,1.0]);
        }
    }

    let mut _indices:Vec<u32>=Vec::with_capacity(_chunk*_chunk*6);

    for _y in 0.._chunk{
        for _x in 0.._chunk{
            let _a=(_y*_size+_x) as u32;
            let _b=_a+1;
            let _c=_a+_size as u32;
            let _d=_c+1;

            _indices.extend_from_slice(&[
                _a,_b,_c,
                _b,_d,_c,
            ]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION,_positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL,_normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0,_uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR,_colors)
    .with_inserted_indices(Indices::U32(_indices))
}