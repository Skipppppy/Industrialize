use glam::DVec3;

fn hash3(seed: u32, x: i32, y: i32, z: i32) -> u32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9)
        ^ (x as u32).wrapping_mul(0x85eb_ca6b)
        ^ (y as u32).wrapping_mul(0xc2b2_ae35)
        ^ (z as u32).wrapping_mul(0x27d4_eb2f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h
}

/// Случайное значение узла решётки в [-1, 1]
fn lattice(seed: u32, x: i32, y: i32, z: i32) -> f64 {
    hash3(seed, x, y, z) as f64 / u32::MAX as f64 * 2.0 - 1.0
}

fn smooth(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Гладкий 3D-шум, значения в [-1, 1]
pub fn value_noise3(seed: u32, p: DVec3) -> f64 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor());
    let (x0, y0, z0) = (fx as i32, fy as i32, fz as i32);
    let (tx, ty, tz) = (smooth(p.x - fx), smooth(p.y - fy), smooth(p.z - fz));
    let l = |dx: i32, dy: i32, dz: i32| lattice(seed, x0 + dx, y0 + dy, z0 + dz);
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;

    let x00 = lerp(l(0, 0, 0), l(1, 0, 0), tx);
    let x10 = lerp(l(0, 1, 0), l(1, 1, 0), tx);
    let x01 = lerp(l(0, 0, 1), l(1, 0, 1), tx);
    let x11 = lerp(l(0, 1, 1), l(1, 1, 1), tx);
    lerp(lerp(x00, x10, ty), lerp(x01, x11, ty), tz)
}

/// Несколько октав шума (каждая вдвое мельче и слабее), результат в [-1, 1]
pub fn fbm3(seed: u32, p: DVec3, octaves: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut freq) = (0.0, 1.0, 0.0, 1.0);
    for o in 0..octaves.max(1) {
        sum += amp * value_noise3(seed.wrapping_add(o * 101), p * freq);
        norm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_and_seed_dependent() {
        let p = DVec3::new(1.3, -4.7, 9.1);
        assert_eq!(value_noise3(5, p), value_noise3(5, p));
        assert_ne!(value_noise3(5, p), value_noise3(6, p));
    }

    #[test]
    fn at_lattice_points_equals_lattice_value() {
        assert_eq!(
            value_noise3(3, DVec3::new(2.0, -1.0, 7.0)),
            lattice(3, 2, -1, 7)
        );
    }

    #[test]
    fn stays_in_range_and_is_continuous() {
        for k in 0..1000 {
            let p = DVec3::new(k as f64 * 0.137, k as f64 * -0.211, k as f64 * 0.093);
            let v = fbm3(9, p, 5);
            assert!((-1.0..=1.0).contains(&v));
            let w = fbm3(9, p + DVec3::splat(1e-6), 5);
            assert!((v - w).abs() < 1e-3);
        }
    }
}
