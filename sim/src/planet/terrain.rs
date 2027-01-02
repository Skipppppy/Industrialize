use glam::DVec3;
use super::icosphere::icosphere_mesh;
use std::f64::consts::PI;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq)]
pub struct terrain_settings {
    pub seed: u64,
    pub noise_scale: f64,
    pub noise_amplitude: f64,
    pub octaves: u32,
    pub persistence: f64,
    pub lacunarity: f64,
    pub influences: Vec<terrain_influence>,
    pub next_influence_id: u64,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq)]
pub struct terrain_influence {
    pub id: u64,
    pub direction: DVec3,
    pub angular_radius: f64,
    pub strength: f64,
}

impl Default for terrain_settings {
    fn default() -> Self {
        Self {
            seed: 0,
            noise_scale: 2.0,
            noise_amplitude: 0.005,
            octaves: 5,
            persistence: 0.5,
            lacunarity: 2.0,
            influences: Vec::new(),
            next_influence_id: 1,
        }
    }
}

impl terrain_settings {
    pub fn add_influence(
    &mut self,
    _direction: DVec3,
    _angular_radius: f64,
    _strength: f64,
) -> Option<u64> {
    let _max_id = self.influences
        .iter()
        .map(|_influence| _influence.id)
        .max()
        .unwrap_or(0);

    let _id = self.next_influence_id.max(_max_id.checked_add(1)?);
    self.next_influence_id = _id.checked_add(1)?;

    self.influences.push(terrain_influence {
        id: _id,
        direction: _direction,
        angular_radius: _angular_radius,
        strength: _strength,
    });

    Some(_id)
}

    pub fn remove_influence(&mut self, _id: u64) -> bool {
        let _index = match self.influences
            .iter()
            .position(|_influence| _influence.id == _id)
        {
            Some(_index) => _index,
            None => return false,
        };

        self.influences.remove(_index);
        true
    }

    pub fn update_influence(
        &mut self,
        _id: u64,
        _direction: DVec3,
        _angular_radius: f64,
        _strength: f64,
    ) -> bool {
        let _influence = match self.influences
            .iter_mut()
            .find(|_influence| _influence.id == _id)
        {
            Some(_influence) => _influence,
            None => return false,
        };

        _influence.direction = _direction;
        _influence.angular_radius = _angular_radius;
        _influence.strength = _strength;

        true
    }
}

fn fade(_value: f64) -> f64 {
    _value * _value * (3.0 - 2.0 * _value)
}

fn lerp(_a: f64, _b: f64, _t: f64) -> f64 {
    _a + (_b - _a) * _t
}

fn lattice_value(_x: i64, _y: i64, _z: i64, _seed: u64) -> f64 {
    let mut _hash = _seed;
    _hash ^= (_x as u64).wrapping_mul(0x9E3779B185EBCA87);
    _hash ^= (_y as u64).wrapping_mul(0xC2B2AE3D27D4EB4F);
    _hash ^= (_z as u64).wrapping_mul(0x165667B19E3779F9);
    _hash ^= _hash >> 30;
    _hash = _hash.wrapping_mul(0xBF58476D1CE4E5B9);
    _hash ^= _hash >> 27;
    _hash = _hash.wrapping_mul(0x94D049BB133111EB);
    _hash ^= _hash >> 31;

    let _value = (_hash >> 11) as f64 / ((1u64 << 53) as f64);

    _value * 2.0 - 1.0
}

fn value_noise(_point: DVec3, _seed: u64) -> f64 {
    let _x = _point.x.floor() as i64;
    let _y = _point.y.floor() as i64;
    let _z = _point.z.floor() as i64;

    let _tx = fade(_point.x - _x as f64);
    let _ty = fade(_point.y - _y as f64);
    let _tz = fade(_point.z - _z as f64);

    let _v000 = lattice_value(_x, _y, _z, _seed);
    let _v100 = lattice_value(_x + 1, _y, _z, _seed);
    let _v010 = lattice_value(_x, _y + 1, _z, _seed);
    let _v110 = lattice_value(_x + 1, _y + 1, _z, _seed);
    let _v001 = lattice_value(_x, _y, _z + 1, _seed);
    let _v101 = lattice_value(_x + 1, _y, _z + 1, _seed);
    let _v011 = lattice_value(_x, _y + 1, _z + 1, _seed);
    let _v111 = lattice_value(_x + 1, _y + 1, _z + 1, _seed);

    let _x00 = lerp(_v000, _v100, _tx);
    let _x10 = lerp(_v010, _v110, _tx);
    let _x01 = lerp(_v001, _v101, _tx);
    let _x11 = lerp(_v011, _v111, _tx);

    let _y0 = lerp(_x00, _x10, _ty);
    let _y1 = lerp(_x01, _x11, _ty);

    lerp(_y0, _y1, _tz)
}

fn fractal_noise(_point: DVec3, _settings: &terrain_settings) -> f64 {
    if _settings.octaves == 0 || _settings.noise_scale <= 0.0 {
        return 0.0;
    }

    let mut _frequency = _settings.noise_scale;
    let mut _amplitude = 1.0;
    let mut _value = 0.0;
    let mut _amplitude_sum = 0.0;

    for _octave in 0.._settings.octaves {
        _value += value_noise(
            _point * _frequency,
            _settings.seed.wrapping_add(_octave as u64),
        ) * _amplitude;

        _amplitude_sum += _amplitude;
        _frequency *= _settings.lacunarity;
        _amplitude *= _settings.persistence;
    }

    if _amplitude_sum == 0.0 {
        0.0
    } else {
        _value / _amplitude_sum
    }
}

fn influence_height(
    _direction: DVec3,
    _influence: &terrain_influence,
) -> f64 {
    let _center = _influence.direction.normalize_or_zero();
    let _radius = _influence.angular_radius.clamp(0.0, PI);

    if _center == DVec3::ZERO || _radius <= 0.0 {
        return 0.0;
    }

    let _dot = _direction.dot(_center).clamp(-1.0, 1.0);
    let _distance = (2.0 - 2.0 * _dot).max(0.0).sqrt();
    let _max_distance = 2.0 * (_radius * 0.5).sin();

    if _distance >= _max_distance {
        return 0.0;
    }

    let _ratio = _distance / _max_distance;
    let _falloff = 1.0 - fade(_ratio);

    _influence.strength * _falloff
}

pub fn sample_height(
    _direction: DVec3,
    _settings: &terrain_settings,
) -> f64 {
    let _direction = _direction.normalize_or_zero();

    if _direction == DVec3::ZERO {
        return 0.0;
    }

    let _noise = fractal_noise(_direction, _settings)
        * _settings.noise_amplitude;

    let _influence: f64 = _settings
        .influences
        .iter()
        .map(|_point| influence_height(_direction, _point))
        .sum();

    _noise + _influence
}

pub fn apply_terrain(
    _mesh: &mut icosphere_mesh,
    _radius: f64,
    _settings: &terrain_settings,
) {
    if !_radius.is_finite() || _radius <= 0.0 {
        return;
    }

    for _vertex in &mut _mesh.vertices {
        let _direction = _vertex.normalize_or_zero();

        if _direction == DVec3::ZERO {
            continue;
        }

        let _height = sample_height(_direction, _settings);
        let _distance = (_radius * (1.0 + _height)).max(_radius * 0.01);

        *_vertex = _direction * _distance;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planet::icosphere::generate_icosphere;

    #[test]
    fn same_seed_produces_same_height() {
        let _settings = terrain_settings {
            seed: 12345,
            ..Default::default()
        };

        let _first = sample_height(DVec3::X, &_settings);
        let _second = sample_height(DVec3::X, &_settings);

        assert_eq!(_first, _second);
    }

    #[test]
    fn normalized_directions_produce_same_height() {
        let _settings = terrain_settings::default();

        let _first = sample_height(DVec3::X, &_settings);
        let _second = sample_height(DVec3::X * 5.0, &_settings);

        assert_eq!(_first, _second);
    }

    #[test]
    fn influence_changes_local_height() {
        let _settings = terrain_settings {
            noise_amplitude: 0.0,
            influences: vec![
                terrain_influence {
                    id: 1,
                    direction: DVec3::Y,
                    angular_radius: 0.5,
                    strength: 0.1,
                },
            ],
            ..Default::default()
        };

        let _height = sample_height(DVec3::Y, &_settings);

        assert!((_height - 0.1).abs() < 0.000001);
    }

    #[test]
    fn influence_does_not_change_distant_vertices() {
        let _settings = terrain_settings {
            noise_amplitude: 0.0,
            influences: vec![
                terrain_influence {
                    id: 1,
                    direction: DVec3::Y,
                    angular_radius: 0.1,
                    strength: 0.1,
                },
            ],
            ..Default::default()
        };

        let _height = sample_height(DVec3::X, &_settings);

        assert_eq!(_height, 0.0);
    }

    #[test]
    fn terrain_preserves_vertex_directions() {
        let mut _mesh = generate_icosphere(1);
        let _original_direction = _mesh.vertices[0].normalize();

        let _settings = terrain_settings {
            noise_amplitude: 0.0,
            influences: vec![
                terrain_influence {
                    id: 1,
                    direction: _original_direction,
                    angular_radius: 0.1,
                    strength: 0.02,
                },
            ],
            ..Default::default()
        };

        apply_terrain(&mut _mesh, 1000.0, &_settings);

        let _new_direction = _mesh.vertices[0].normalize();

        assert!(_original_direction.distance(_new_direction) < 0.000001);
        assert!((_mesh.vertices[0].length() - 1020.0).abs() < 0.000001);
    }

    #[test]
    fn zero_amplitude_preserves_sphere_radius() {
        let mut _mesh = generate_icosphere(1);

        let _settings = terrain_settings {
            noise_amplitude: 0.0,
            ..Default::default()
        };

        apply_terrain(&mut _mesh, 1000.0, &_settings);

        for _vertex in &_mesh.vertices {
            assert!((_vertex.length() - 1000.0).abs() < 0.000001);
        }
    }

    #[test]
    fn influence_ids_are_not_reused_after_removal() {
        let mut _settings = terrain_settings::default();

        let _first = _settings.add_influence(DVec3::X, 0.5, 0.1).unwrap();
        let _second = _settings.add_influence(DVec3::Y, 0.5, 0.1).unwrap();

        assert!( _settings.remove_influence(_second));

        let _third = _settings.add_influence(DVec3::Z, 0.5, 0.1).unwrap();

        assert_eq!(_first, 1);
        assert_eq!(_second, 2);
        assert_eq!(_third, 3);
    }
}