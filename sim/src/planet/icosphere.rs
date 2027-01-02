use glam::DVec3;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct icosphere_mesh {
    pub vertices: Vec<DVec3>,
    pub triangles: Vec<[u32; 3]>,
}

fn _midpoint(
    _a: u32,
    _b: u32,
    _vertices: &mut Vec<DVec3>,
    _cache: &mut HashMap<(u32, u32), u32>,
) -> u32 {
    let _key = (_a.min(_b), _a.max(_b));

    if let Some(_index) = _cache.get(&_key) {
        return *_index;
    }

    let _point = (_vertices[_a as usize] + _vertices[_b as usize]).normalize();
    let _index = _vertices.len() as u32;

    _vertices.push(_point);
    _cache.insert(_key, _index);

    _index
}

pub fn generate_icosphere(_subdivisions: u32) -> icosphere_mesh {
    let _phi = (1.0 + 5.0_f64.sqrt()) / 2.0;

    let mut _vertices = vec![
        DVec3::new(-1.0, _phi, 0.0),
        DVec3::new(1.0, _phi, 0.0),
        DVec3::new(-1.0, -_phi, 0.0),
        DVec3::new(1.0, -_phi, 0.0),
        DVec3::new(0.0, -1.0, _phi),
        DVec3::new(0.0, 1.0, _phi),
        DVec3::new(0.0, -1.0, -_phi),
        DVec3::new(0.0, 1.0, -_phi),
        DVec3::new(_phi, 0.0, -1.0),
        DVec3::new(_phi, 0.0, 1.0),
        DVec3::new(-_phi, 0.0, -1.0),
        DVec3::new(-_phi, 0.0, 1.0),
    ];

    for _vertex in &mut _vertices {
        *_vertex = _vertex.normalize();
    }

    let mut _triangles = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];

    for _ in 0.._subdivisions {
        let mut _next_triangles = Vec::with_capacity(_triangles.len() * 4);
        let mut _cache = HashMap::new();

        for [_a, _b, _c] in _triangles {
            let _ab = _midpoint(_a, _b, &mut _vertices, &mut _cache);
            let _bc = _midpoint(_b, _c, &mut _vertices, &mut _cache);
            let _ca = _midpoint(_c, _a, &mut _vertices, &mut _cache);

            _next_triangles.push([_a, _ab, _ca]);
            _next_triangles.push([_b, _bc, _ab]);
            _next_triangles.push([_c, _ca, _bc]);
            _next_triangles.push([_ab, _bc, _ca]);
        }

        _triangles = _next_triangles;
    }

    icosphere_mesh {
        vertices: _vertices,
        triangles: _triangles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_correct_base_icosphere() {
        let _mesh = generate_icosphere(0);

        assert_eq!(_mesh.vertices.len(), 12);
        assert_eq!(_mesh.triangles.len(), 20);
    }

    #[test]
    fn generates_correct_subdivisions() {
        let _expected = [
            (0, 12, 20),
            (1, 42, 80),
            (2, 162, 320),
            (3, 642, 1280),
            (4, 2562, 5120),
        ];

        for (_level, _vertices, _triangles) in _expected {
            let _mesh = generate_icosphere(_level);

            assert_eq!(_mesh.vertices.len(), _vertices);
            assert_eq!(_mesh.triangles.len(), _triangles);
        }
    }

    #[test]
    fn all_vertices_are_on_unit_sphere() {
        let _mesh = generate_icosphere(3);

        for _vertex in _mesh.vertices {
            assert!((_vertex.length() - 1.0).abs() < 0.000001);
        }
    }

    #[test]
    fn all_triangle_indices_are_valid() {
        let _mesh = generate_icosphere(3);

        for _triangle in _mesh.triangles {
            for _index in _triangle {
                assert!((_index as usize) < _mesh.vertices.len());
            }
        }
    }
}
