use super::chunks::generate_chunks;
use super::icosphere::generate_icosphere;
use super::planet::{planet, planet_generation_settings};
use crate::data::planet_data::planet_definition;
use super::chunks::chunk_data::chunk_mesh;
use super::terrain::{apply_terrain, terrain_settings};

pub fn generate_planet(
    _definition: &planet_definition,
    _settings: &planet_generation_settings,
) -> planet {
    generate_planet_with_terrain(
        _definition,
        _settings,
        &terrain_settings {
            noise_amplitude: 0.0,
            ..Default::default()
        },
    )
}

pub fn generate_planet_with_terrain(
    _definition: &planet_definition,
    _settings: &planet_generation_settings,
    _terrain_settings: &terrain_settings,
) -> planet {
    let mut _mesh = generate_icosphere(_settings.subdivisions);

    apply_terrain(
        &mut _mesh,
        _definition.radius,
        _terrain_settings,
    );

    let mut _chunks = generate_chunks(&_mesh, _settings.subdivisions);

    for _chunk in &mut _chunks.chunks {
        _chunk.mesh = Some(chunk_mesh::from_global(
            &_mesh.vertices,
            &_chunk.triangles,
        ));
    }

    planet {
        definition: _definition.clone(),
        mesh: _mesh,
        chunks: _chunks,
        terrain: _terrain_settings.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::planet_data::planet_definition;

    #[test]
    fn generate_planet_uses_definition() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings { subdivisions: 4 };

        let _planet = generate_planet(&_definition, &_settings);

        assert_eq!(_planet.definition, _definition);
    }

    #[test]
    fn generate_planet_creates_correct_chunks() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings { subdivisions: 4 };

        let _planet = generate_planet(&_definition, &_settings);

        assert_eq!(_planet.chunks.len(), 80);

        for _chunk in &_planet.chunks.chunks {
            assert_eq!(_chunk.triangles.len(), 64);
        }
    }

    #[test]
    fn generate_planet_uses_correct_radius() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings { subdivisions: 4 };

        let _planet = generate_planet(&_definition, &_settings);

        for _vertex in &_planet.mesh.vertices {
            assert!((_vertex.length() - 100.0).abs() < 0.000001);
        }
    }

    #[test]
    fn local_meshes_preserve_planet_geometry() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings {
            subdivisions: 4,
        };

        let _planet = generate_planet(&_definition, &_settings);

        for _chunk in &_planet.chunks.chunks {
            let _local_mesh = _chunk.mesh.as_ref().unwrap();

            for (_global_triangle, _local_triangle) in
                _chunk.triangles.iter().zip(&_local_mesh.triangles)
            {
                for _index in 0..3 {
                    let _global_vertex =
                        _planet.mesh.vertices[_global_triangle[_index] as usize];

                    let _local_vertex =
                        _local_mesh.vertices[_local_triangle[_index] as usize];

                    assert_eq!(_global_vertex, _local_vertex);
                }
            }
        }
    }

    #[test]
    fn generate_planet_with_terrain_changes_vertex_heights() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings {
            subdivisions: 4,
        };

        let _terrain_settings = terrain_settings {
            noise_amplitude: 0.05,
            ..Default::default()
        };

        let _planet = generate_planet_with_terrain(
            &_definition,
            &_settings,
            &_terrain_settings,
        );

        assert!(_planet.mesh.vertices.iter().any(
            |_vertex| (_vertex.length() - 100.0).abs() > 0.000001
        ));
    }

    #[test]
    fn generated_chunks_preserve_terrain_geometry() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings {
            subdivisions: 4,
        };

        let _terrain_settings = terrain_settings {
            noise_amplitude: 0.05,
            ..Default::default()
        };

        let _planet = generate_planet_with_terrain(
            &_definition,
            &_settings,
            &_terrain_settings,
        );

        for _chunk in &_planet.chunks.chunks {
            let _local_mesh = _chunk.mesh.as_ref().unwrap();

            for (_global_triangle, _local_triangle) in
                _chunk.triangles.iter().zip(&_local_mesh.triangles)
            {
                for _index in 0..3 {
                    let _global_vertex =
                        _planet.mesh.vertices[_global_triangle[_index] as usize];

                    let _local_vertex =
                        _local_mesh.vertices[_local_triangle[_index] as usize];

                    assert_eq!(_global_vertex, _local_vertex);
                }
            }
        }
    }

    #[test]
    fn generate_planet_preserves_terrain_settings() {
        let _definition = planet_definition {
            id: "test_planet".to_string(),
            name: "Test Planet".to_string(),
            radius: 100.0,
        };

        let _settings = planet_generation_settings {
            subdivisions: 4,
        };

        let _terrain_settings = terrain_settings {
            seed: 12345,
            noise_amplitude: 0.05,
            ..Default::default()
        };

        let _planet = generate_planet_with_terrain(
            &_definition,
            &_settings,
            &_terrain_settings,
        );

        assert_eq!(_planet.terrain, _terrain_settings);
    }
}
