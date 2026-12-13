pub fn _cube_to_sphere (_point: [f32; 3], _radius: f32) -> [f32; 3] {
        let _length = (_point[0] * _point[0] + _point[1] * _point[1] + _point[2] * _point[2]).sqrt();
    [
        _point[0] / _length * _radius,
        _point[1] / _length * _radius,
        _point[2] / _length * _radius,
    ]
}

pub fn _generate_face(_resolution: usize, _normal: [f32; 3], _radius: f32) -> Vec<[f32; 3]> {
    if _resolution == 0 {
        return Vec::new();
    }
    let mut _vertices = Vec::new();
    for _y in 0..=_resolution {
        for _x in 0..=_resolution {
            let _u: f32 = (_x as f32 / _resolution as f32) * 2.0 - 1.0;
            let _v: f32 = (_y as f32 / _resolution as f32) * 2.0 - 1.0;
            let _point = match _normal {
                [0.0, 1.0, 0.0] => [_u, 1.0, -_v],
                [0.0, -1.0, 0.0] => [_u, -1.0, _v],
                [1.0, 0.0, 0.0] => [1.0, _v, -_u],
                [-1.0, 0.0, 0.0] => [-1.0, _v, _u],
                [0.0, 0.0, 1.0] => [_u, _v, 1.0],
                [0.0, 0.0, -1.0] => [-_u, _v, -1.0],
                _ => return Vec::new(),
            };
            let _vertex = _cube_to_sphere(_point, _radius);
            _vertices.push(_vertex);
        }
    }
    _vertices
}

pub fn _generate_indeces(_resolution: usize) -> Vec<u32> {
    let mut _indeces = Vec::new();
    for _y in 0.._resolution {
        for _x in 0.._resolution {
            let _index = _y * (_resolution + 1) + _x;
            let _a = _index as u32;
            let _b = (_index + 1) as u32;
            let _c = (_index + _resolution + 1) as u32;
            let _d = (_index + _resolution + 2) as u32;
            _indeces.extend_from_slice(&[_a, _b, _c, _b, _d, _c]);
        }
    }
    _indeces
}

pub fn _generate_planet(_resolution: usize, _radius: f32) -> (Vec<[f32; 3]>, Vec<u32>, Vec<[f32; 3]>) {
    let mut _vertices = Vec::new();
    let mut _indexes = Vec::new();

    let _normals = [
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];

    for _normal in _normals {
        let _offset = _vertices.len() as u32;
        let _face = _generate_face(_resolution, _normal, _radius);
        let _face_indeces = _generate_indeces(_resolution);

        _vertices.extend(_face);
        _indexes.extend(_face_indeces.into_iter().map(|_index| _index + _offset));
    }
    let _normals = _generate_normals(&_vertices);
    (_vertices, _indexes, _normals)
}

pub fn _generate_normals(_vertices: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let mut _normals = Vec::new();
    for _vertex in _vertices {
        let _length = (
            _vertex[0] * _vertex[0] +
            _vertex[1] * _vertex[1] +
            _vertex[2] * _vertex[2]
        ).sqrt();
        if _length == 0.0 {
            _normals.push([0.0, 1.0, 0.0]);
            continue;
        }
        let _normal = [
            _vertex[0] / _length,
            _vertex[1] / _length,
            _vertex[2] / _length,
        ];
        _normals.push(_normal);
    }
    _normals
}

pub fn _generate_chunk(_resolution: usize, _chunk_x: usize, _chunk_y: usize, _chunks_per_side: usize, _normal: [f32; 3], _radius: f32) -> Vec<[f32; 3]> {
    if _resolution == 0 || _chunks_per_side == 0 || _chunk_x >= _chunks_per_side || _chunk_y >= _chunks_per_side {
        return Vec::new();
    }

    let mut _vertices = Vec::new();

    for _y in 0..=_resolution {
        for _x in 0..=_resolution {
            let _global_x = _chunk_x * _resolution + _x;
            let _global_y = _chunk_y * _resolution + _y;
            let _total_resolution = _chunks_per_side * _resolution;

            let _u = (_global_x as f32 / _total_resolution as f32) * 2.0 - 1.0;
            let _v = (_global_y as f32 / _total_resolution as f32) * 2.0 - 1.0;

            let _point = match _normal {
                [0.0, 1.0, 0.0] => [_u, 1.0, -_v],
                [0.0, -1.0, 0.0] => [_u, -1.0, _v],
                [1.0, 0.0, 0.0] => [1.0, _v, -_u],
                [-1.0, 0.0, 0.0] => [-1.0, _v, _u],
                [0.0, 0.0, 1.0] => [_u, _v, 1.0],
                [0.0, 0.0, -1.0] => [-_u, _v, -1.0],
                _ => return Vec::new(),
            };

            _vertices.push(_cube_to_sphere(_point, _radius));
        }
    }

    _vertices
}