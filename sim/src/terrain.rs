/// Сетка высот: size × size точек, между соседними `cell` метров.
/// Это ДАННЫЕ мира, про графику здесь ничего нет.
pub struct HeightGrid {
    size: usize,
    cell: f32,
    heights: Vec<f32>,
}

impl HeightGrid {
    /// Строит сетку по функции высоты f(x, z) -> y (x и z в метрах).
    pub fn from_fn(size: usize, cell: f32, f: impl Fn(f32, f32) -> f32) -> Self {
        let size = size.max(2);
        let mut heights = Vec::with_capacity(size * size);
        for z in 0..size {
            for x in 0..size {
                heights.push(f(x as f32 * cell, z as f32 * cell));
            }
        }
        Self {
            size,
            cell,
            heights,
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn cell(&self) -> f32 {
        self.cell
    }

    /// Высота в точке сетки (x, z — индексы, не метры)
    pub fn at(&self, x: usize, z: usize) -> f32 {
        self.heights[z * self.size + x]
    }

    /// Позиция точки в мире
    pub fn position(&self, x: usize, z: usize) -> [f32; 3] {
        [x as f32 * self.cell, self.at(x, z), z as f32 * self.cell]
    }

    /// Самая низкая и самая высокая точка (нужно, чтобы раскрасить по высоте)
    pub fn min_max(&self) -> (f32, f32) {
        self.heights
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &h| (lo.min(h), hi.max(h)))
    }

    /// Нормаль в точке сетки (по соседям, на краях берём ближайшие)
    pub fn normal(&self, x: usize, z: usize) -> [f32; 3] {
        let xl = x.saturating_sub(1);
        let xr = (x + 1).min(self.size - 1);
        let zd = z.saturating_sub(1);
        let zu = (z + 1).min(self.size - 1);

        let dx = (self.at(xr, z) - self.at(xl, z)) / ((xr - xl) as f32 * self.cell);
        let dz = (self.at(x, zu) - self.at(x, zd)) / ((zu - zd) as f32 * self.cell);

        let len = (dx * dx + 1.0 + dz * dz).sqrt();
        [-dx / len, 1.0 / len, -dz / len]
    }

    /// Длина мира в метрах (от 0 до этого значения по x и z)
    pub fn extent(&self) -> f32 {
        (self.size - 1) as f32 * self.cell
    }

    /// Высота земли в любой точке мира (x, z в метрах).
    /// Считается по тем же треугольникам, что и меш (диагональ через точки b и c),
    /// поэтому игрок стоит ровно на нарисованной поверхности, а не рядом с ней.
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let max = (self.size - 1) as f32;
        let fx = (x / self.cell).clamp(0.0, max);
        let fz = (z / self.cell).clamp(0.0, max);
        let x0 = (fx.floor() as usize).min(self.size - 2);
        let z0 = (fz.floor() as usize).min(self.size - 2);
        let tx = fx - x0 as f32;
        let tz = fz - z0 as f32;

        let h00 = self.at(x0, z0);
        let h10 = self.at(x0 + 1, z0);
        let h01 = self.at(x0, z0 + 1);
        let h11 = self.at(x0 + 1, z0 + 1);

        if tx + tz <= 1.0 {
            h00 + (h10 - h00) * tx + (h01 - h00) * tz // треугольник a, c, b
        } else {
            h11 + (h01 - h11) * (1.0 - tx) + (h10 - h11) * (1.0 - tz) // треугольник b, c, d
        }
    }
}

/// Пробный рельеф из нескольких синусоид. Позже заменим на настоящий шум.
pub fn demo_height(x: f32, z: f32) -> f32 {
    (x * 0.07).sin() * 3.0 + (z * 0.05).cos() * 2.5 + ((x + z) * 0.2).sin() * 0.6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_grid_has_up_normals() {
        let g = HeightGrid::from_fn(8, 1.0, |_, _| 0.0);
        assert_eq!(g.normal(3, 3), [0.0, 1.0, 0.0]);
        assert_eq!(g.normal(0, 0), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn position_uses_cell_size() {
        let g = HeightGrid::from_fn(4, 2.0, |_, _| 5.0);
        assert_eq!(g.position(3, 1), [6.0, 5.0, 2.0]);
    }

    #[test]
    fn slope_tilts_normal_against_the_slope() {
        let g = HeightGrid::from_fn(8, 1.0, |x, _| x);
        let n = g.normal(4, 4);
        assert!(n[0] < 0.0 && n[1] > 0.0);
    }

    #[test]
    fn min_max_finds_extremes() {
        let g = HeightGrid::from_fn(4, 1.0, |x, z| x - z);
        assert_eq!(g.min_max(), (-3.0, 3.0));
    }

    #[test]
    fn demo_height_is_finite_and_deterministic() {
        assert!(demo_height(10.0, 20.0).is_finite());
        assert_eq!(demo_height(10.0, 20.0), demo_height(10.0, 20.0));
    }

    #[test]
    fn height_at_reproduces_linear_slopes_exactly() {
        let g = HeightGrid::from_fn(4, 2.0, |x, z| x + 10.0 * z);
        assert!((g.height_at(3.0, 1.0) - 13.0).abs() < 1e-5);
        assert!((g.height_at(0.0, 0.0)).abs() < 1e-5);
    }

    #[test]
    fn height_at_follows_mesh_triangles_not_bilinear() {
        // поднята только одна вершина (1,1)
        let g = HeightGrid::from_fn(2, 1.0, |x, z| if x == 1.0 && z == 1.0 { 1.0 } else { 0.0 });
        assert!((g.height_at(0.5, 0.5) - 0.0).abs() < 1e-5); // на диагонали
        assert!((g.height_at(0.75, 0.75) - 0.5).abs() < 1e-5); // во втором треугольнике
    }
}
