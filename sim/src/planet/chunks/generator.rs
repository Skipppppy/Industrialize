use super::chunk_data::{chunk_data, chunk_side};
use super::chunk_id;
use super::chunk_storage::chunk_storage;
use crate::planet::icosphere::icosphere_mesh;
use std::collections::{HashMap, HashSet};

pub fn generate_chunks(_mesh: &icosphere_mesh, _subdivisions: u32) -> chunk_storage {
    assert!(_subdivisions >= 1);

    let _triangles_per_chunk = 4usize.pow(_subdivisions - 1);
    let mut _chunks = Vec::with_capacity(80);

    for _face_id in 0..20u32 {
        for _local_id in 0..4u32 {
            let _chunk_index = _face_id * 4 + _local_id;
            let _start = _chunk_index as usize * _triangles_per_chunk;
            let _end = _start + _triangles_per_chunk;

            let _chunk_triangles = _mesh.triangles[_start.._end].to_vec();

            let _boundary_edges = _collect_boundary_edges(&_chunk_triangles);

            let _boundary_sides = _collect_boundary_sides(&_chunk_triangles, &_boundary_edges);

            let _sides = _boundary_sides.map(|_edges| chunk_side {
                neighbor: None,
                edges: _edges,
            });

            _chunks.push(chunk_data {
                id: chunk_id(_chunk_index),
                face_id: _face_id,
                local_id: _local_id as u8,
                triangles: _chunk_triangles,
                sides: _sides,
                boundary_edges: _boundary_edges,
                mesh: None,
            });
        }
    }

    let mut _storage = chunk_storage { chunks: _chunks };

    _assign_neighbors(&mut _storage);

    _storage
}

fn _assign_neighbors(_storage: &mut chunk_storage) {
    let mut _side_map: HashMap<Vec<(u32, u32)>, Vec<(chunk_id, usize)>> = HashMap::new();

    for _chunk in &_storage.chunks {
        for (_side_index, _side) in _chunk.sides.iter().enumerate() {
            let mut _key: Vec<(u32, u32)> = _side
                .edges
                .iter()
                .map(|[_a, _b]| (_a.min(_b).to_owned(), _a.max(_b).to_owned()))
                .collect();

            _key.sort_unstable();

            _side_map
                .entry(_key)
                .or_default()
                .push((_chunk.id, _side_index));
        }
    }

    let mut _matches = Vec::new();

    for _sides in _side_map.values() {
        assert_eq!(_sides.len(), 2);

        let (_chunk_a, _side_a) = _sides[0];
        let (_chunk_b, _side_b) = _sides[1];

        assert_ne!(_chunk_a, _chunk_b);

        _matches.push((_chunk_a, _side_a, _chunk_b, _side_b));
    }

    for (_chunk_a, _side_a, _chunk_b, _side_b) in _matches {
        _storage.chunks[_chunk_a.0 as usize].sides[_side_a].neighbor = Some(_chunk_b);
        _storage.chunks[_chunk_b.0 as usize].sides[_side_b].neighbor = Some(_chunk_a);
    }

    for _chunk in &_storage.chunks {
        assert_eq!(
            _chunk
                .sides
                .iter()
                .filter(|_side| _side.neighbor.is_some())
                .count(),
            3
        );
    }
}

fn _collect_boundary_edges(_triangles: &[[u32; 3]]) -> Vec<[u32; 2]> {
    let mut _edge_map: HashMap<(u32, u32), Vec<[u32; 2]>> = HashMap::new();

    for [_a, _b, _c] in _triangles {
        let _edges = [[*_a, *_b], [*_b, *_c], [*_c, *_a]];

        for [_start, _end] in _edges {
            let _key = (_start.min(_end), _start.max(_end));
            _edge_map.entry(_key).or_default().push([_start, _end]);
        }
    }

    let mut _boundary_edges: Vec<[u32; 2]> = _edge_map
        .into_values()
        .filter(|_edges| _edges.len() == 1)
        .map(|_edges| _edges[0])
        .collect();

    _boundary_edges.sort_unstable();

    _boundary_edges
}

fn _collect_boundary_sides(
    _triangles: &[[u32; 3]],
    _boundary_edges: &[[u32; 2]],
) -> [Vec<[u32; 2]>; 3] {
    let mut _vertex_counts: HashMap<u32, u32> = HashMap::new();
    let mut _outgoing: HashMap<u32, u32> = HashMap::new();

    for _triangle in _triangles {
        for _vertex in _triangle {
            *_vertex_counts.entry(*_vertex).or_insert(0) += 1;
        }
    }

    for [_start, _end] in _boundary_edges {
        assert!(_outgoing.insert(*_start, *_end).is_none());
    }

    let mut _corners: Vec<u32> = _vertex_counts
        .iter()
        .filter(|(_, _count)| **_count == 1)
        .map(|(_vertex, _)| *_vertex)
        .collect();

    _corners.sort_unstable();

    assert_eq!(_corners.len(), 3);

    let mut _sides = Vec::new();

    for _corner in &_corners {
        let mut _side = Vec::new();
        let mut _current = *_corner;

        loop {
            let _next = *_outgoing.get(&_current).expect("Missing boundary edge");

            _side.push([_current, _next]);
            _current = _next;

            if _corners.contains(&_current) {
                break;
            }

            assert!(_side.len() <= _boundary_edges.len());
        }

        _sides.push(_side);
    }

    assert_eq!(_sides.len(), 3);

    _sides.try_into().expect("Invalid boundary sides")
}

fn _normalized_side_edges(_side: &[[u32; 2]]) -> HashSet<(u32, u32)> {
    _side
        .iter()
        .map(|[_a, _b]| (_a.min(_b).to_owned(), _a.max(_b).to_owned()))
        .collect()
}

fn _directed_side_edges(_side: &[[u32; 2]]) -> HashSet<(u32, u32)> {
    _side.iter().map(|[_a, _b]| (*_a, *_b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planet::icosphere::generate_icosphere;

    #[test]
    fn generates_correct_chunk_count() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        assert_eq!(_storage.len(), 80);
    }

    #[test]
    fn generates_correct_triangles_per_chunk() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            assert_eq!(_chunk.triangles.len(), 64);
        }
    }

    #[test]
    fn generates_correct_chunk_ids() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for (_index, _chunk) in _storage.chunks.iter().enumerate() {
            assert_eq!(_chunk.id.0, _index as u32);
        }
    }

    #[test]
    fn every_chunk_has_three_neighbors() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            assert_eq!(_chunk.sides.len(), 3);
            assert!(_chunk.sides.iter().all(|_side| _side.neighbor.is_some()));

            let _neighbors: HashSet<chunk_id> = _chunk
                .sides
                .iter()
                .filter_map(|_side| _side.neighbor)
                .collect();

            assert_eq!(_neighbors.len(), 3);
        }
    }

    #[test]
    fn neighbors_are_valid() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _neighbor in _chunk.sides.iter().filter_map(|_side| _side.neighbor) {
                assert!(_neighbor.0 < _storage.len() as u32);
                assert_ne!(_neighbor, _chunk.id);
            }
        }
    }

    #[test]
    fn neighbors_are_symmetric() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _neighbor_id in _chunk.sides.iter().filter_map(|_side| _side.neighbor) {
                let _neighbor = _storage.get(_neighbor_id).unwrap();

                assert!(
                    _neighbor
                        .sides
                        .iter()
                        .any(|_side| _side.neighbor == Some(_chunk.id))
                );
            }
        }
    }

    #[test]
    fn all_triangles_are_assigned_once() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        let _expected: HashSet<[u32; 3]> = _mesh.triangles.iter().copied().collect();
        let mut _actual = HashSet::new();

        assert_eq!(_expected.len(), _mesh.triangles.len());

        for _chunk in &_storage.chunks {
            for _triangle in &_chunk.triangles {
                assert!(_actual.insert(*_triangle));
            }
        }

        assert_eq!(_actual, _expected);
    }

    #[test]
    fn all_chunk_vertex_indices_are_valid() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _triangle in &_chunk.triangles {
                for _index in _triangle {
                    assert!((*_index as usize) < _mesh.vertices.len());
                }
            }
        }
    }

    #[test]
    fn generates_correct_boundary_edges() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            assert_eq!(_chunk.boundary_edges.len(), 24);
        }
    }

    #[test]
    fn generates_correct_boundary_sides() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _side in &_chunk.sides {
                assert_eq!(_side.edges.len(), 8);
            }
        }
    }

    #[test]
    fn boundary_sides_cover_all_boundary_edges() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            let mut _edges = HashSet::new();

            for _side in &_chunk.sides {
                for [_a, _b] in &_side.edges {
                    let _edge = (_a.min(_b), _a.max(_b));
                    assert!(_edges.insert(_edge));
                }
            }

            assert_eq!(_edges.len(), 24);
        }
    }

    #[test]
    fn neighboring_chunks_share_matching_sides() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _neighbor_id in _chunk.sides.iter().filter_map(|_side| _side.neighbor) {
                let _neighbor = _storage.get(_neighbor_id).unwrap();

                let mut _matching_sides = 0;

                for _side in &_chunk.sides {
                    let _edges = _normalized_side_edges(&_side.edges);

                    for _neighbor_side in &_neighbor.sides {
                        let _neighbor_edges = _normalized_side_edges(&_neighbor_side.edges);

                        if _edges == _neighbor_edges {
                            _matching_sides += 1;
                        }
                    }
                }

                assert_eq!(_matching_sides, 1);
            }
        }
    }

    #[test]
    fn neighboring_sides_have_opposite_directions() {
        let _mesh = generate_icosphere(4);
        let _storage = generate_chunks(&_mesh, 4);

        for _chunk in &_storage.chunks {
            for _neighbor_id in _chunk.sides.iter().filter_map(|_side| _side.neighbor) {
                let _neighbor = _storage.get(_neighbor_id).unwrap();

                for _side in &_chunk.sides {
                    let _edges = _normalized_side_edges(&_side.edges);

                    for _neighbor_side in &_neighbor.sides.clone() {
                        let _neighbor_edges = _normalized_side_edges(&_neighbor_side.edges);

                        if _edges != _neighbor_edges {
                            continue;
                        }

                        let _directed = _directed_side_edges(&_side.edges);
                        let _neighbor_directed = _directed_side_edges(&_neighbor_side.edges);

                        let _reversed: HashSet<(u32, u32)> = _neighbor_directed
                            .iter()
                            .map(|(_a, _b)| (*_b, *_a))
                            .collect();

                        assert_eq!(_directed, _reversed);
                    }
                }
            }
        }
    }
}
