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
                [0.0, 1.0, 0.0] => [_u, 1.0, _v],
                [0.0, -1.0, 0.0] => [_u, -1.0, -_v],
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

pub fn _generate_indexes(_resolution: usize) -> Vec<u32> {
    let mut _indexes = Vec::new();
    for _y in 0.._resolution {
        for _x in 0.._resolution {
            let _index = _y * (_resolution + 1) + _x;
        }
    }
    let _a = _index as u32;
    let _b = (_index + 1) as u32;
    let _c = (_index + _resolution + 1) as u32;
    let _d = (_index + _resolution + 2) as u32;
    _indexes
}