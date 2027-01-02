use super::chunk_id;
use std::collections::HashMap;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct chunk_side {
    pub neighbor: Option<chunk_id>,
    pub edges: Vec<[u32; 2]>,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct chunk_mesh {
    pub vertices: Vec<glam::DVec3>,
    pub triangles: Vec<[u32; 3]>,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct chunk_data {
    pub id: chunk_id,
    pub face_id: u32,
    pub local_id: u8,
    pub triangles: Vec<[u32; 3]>,
    pub sides: [chunk_side; 3],
    pub boundary_edges: Vec<[u32; 2]>,
    pub mesh: Option<chunk_mesh>,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct chunk_render_data {
    pub positions: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl chunk_mesh {
    pub fn from_global(_vertices: &[glam::DVec3], _triangles: &[[u32; 3]]) -> Self {
        let mut _local_vertices = Vec::new();
        let mut _local_triangles = Vec::with_capacity(_triangles.len());
        let mut _vertex_map = HashMap::new();

        for _triangle in _triangles {
            let mut _local_triangle = [0u32; 3];

            for (_index, _global_index) in _triangle.iter().enumerate() {
                let _local_index = *_vertex_map.entry(*_global_index).or_insert_with(|| {
                    let _local_index = _local_vertices.len() as u32;
                    _local_vertices.push(_vertices[*_global_index as usize]);
                    _local_index
                });

                _local_triangle[_index] = _local_index;
            }

            _local_triangles.push(_local_triangle);
        }

        Self {
            vertices: _local_vertices,
            triangles: _local_triangles,
        }
    }
}

impl chunk_render_data {
    pub fn from_chunk_mesh(_mesh: &chunk_mesh) -> Self {
        let _positions = _mesh.vertices
            .iter()
            .map(|_vertex| [
                _vertex.x as f32,
                _vertex.y as f32,
                _vertex.z as f32,
            ])
            .collect();

        let _indices = _mesh.triangles
            .iter()
            .flat_map(|_triangle| _triangle.iter().copied())
            .collect();

        Self {
            positions: _positions,
            indices: _indices,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::DVec3;

    #[test]
    fn creates_local_vertices_without_duplicates() {
        let _vertices = vec![
            DVec3::new(0.0, 0.0, 0.0),
            DVec3::new(1.0, 0.0, 0.0),
            DVec3::new(0.0, 1.0, 0.0),
            DVec3::new(1.0, 1.0, 0.0),
        ];

        let _triangles = vec![[0, 1, 2], [1, 3, 2]];

        let _mesh = chunk_mesh::from_global(&_vertices, &_triangles);

        assert_eq!(_mesh.vertices.len(), 4);
        assert_eq!(_mesh.triangles.len(), 2);
    }

    #[test]
    fn local_triangles_preserve_global_geometry() {
        let _vertices = vec![
            DVec3::new(0.0, 0.0, 0.0),
            DVec3::new(1.0, 0.0, 0.0),
            DVec3::new(0.0, 1.0, 0.0),
            DVec3::new(1.0, 1.0, 0.0),
        ];

        let _triangles = vec![[0, 1, 2], [1, 3, 2]];

        let _mesh = chunk_mesh::from_global(&_vertices, &_triangles);

        for (_global_triangle, _local_triangle) in _triangles.iter().zip(&_mesh.triangles) {
            for _index in 0..3 {
                assert_eq!(
                    _vertices[_global_triangle[_index] as usize],
                    _mesh.vertices[_local_triangle[_index] as usize]
                );
            }
        }
    }

    #[test]
    fn converts_chunk_mesh_to_render_data() {
        let _mesh = chunk_mesh {
            vertices: vec![
                DVec3::new(1.0, 2.0, 3.0),
                DVec3::new(4.0, 5.0, 6.0),
                DVec3::new(7.0, 8.0, 9.0),
            ],
            triangles: vec![[0, 1, 2]],
        };

        let _render_data = chunk_render_data::from_chunk_mesh(&_mesh);

        assert_eq!(_render_data.positions.len(), 3);
        assert_eq!(_render_data.indices, vec![0, 1, 2]);
        assert_eq!(_render_data.positions[0], [1.0, 2.0, 3.0]);
    }
}
