use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use sim::terrain::HeightGrid;

pub fn build_mesh(grid: &HeightGrid) -> Mesh {
    let n = grid.size();
    let (lo, hi) = grid.min_max();
    let range = (hi - lo).max(0.001);

    let mut positions = Vec::with_capacity(n * n);
    let mut normals = Vec::with_capacity(n * n);
    let mut uvs = Vec::with_capacity(n * n);
    let mut colors: Vec<[f32; 4]> = Vec::with_capacity(n * n);

    // 1) Вершины: по одной на каждую точку сетки
    for z in 0..n {
        for x in 0..n {
            positions.push(grid.position(x, z));
            normals.push(grid.normal(x, z));
            uvs.push([x as f32 / (n - 1) as f32, z as f32 / (n - 1) as f32]);

            // цвет по высоте: низины тёмные, вершины светлее
            let t = (grid.at(x, z) - lo) / range;
            // лёгкий «шум» по вершинам: на ровной земле видно, что ты движешься
            let noise = hash01(x as u32, z as u32) * 0.12;
            colors.push([0.18 + 0.30 * t + noise, 0.32 + 0.40 * t + noise, 0.15 + 0.15 * t + noise * 0.5, 1.0]);
        }
    }

    // 2) Грани: каждая клетка сетки из 4 точек = 2 треугольника.
    //    Индексы — номера вершин. Порядок задаёт, в какую сторону «смотрит» грань.
    let mut indices: Vec<u32> = Vec::with_capacity((n - 1) * (n - 1) * 6);
    for z in 0..n - 1 {
        for x in 0..n - 1 {
            let a = (z * n + x) as u32; // эта точка
            let b = a + 1; // справа
            let c = a + n as u32; // ниже (следующий ряд)
            let d = c + 1; // справа-ниже
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices))
}
fn hash01(x: u32, z: u32) -> f32 {
    let h = x.wrapping_mul(73856093) ^ z.wrapping_mul(19349663);
    (h % 1000) as f32 / 1000.0
}