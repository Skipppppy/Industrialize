pub fn _cube_to_sphere (_point: [f32; 3], _radius: f32) -> [f32; 3] {
        let _length = (_point[0] * _point[0] + _point[1] * _point[1] + _point[2] * _point[2]).sqrt();
    [
        _point[0] / _length * _radius,
        _point[1] / _length * _radius,
        _point[2] / _length * _radius,
    ]
}

pub fn _generate_face(_resolution: usize, _normal: [f32; 3]) -> Vec<[f32; 3]> {
    let mut _vertices = Vec::new();
    for _y in 0..=_resolution {
        for _x in 0..=_resolution {

            }
    }
}