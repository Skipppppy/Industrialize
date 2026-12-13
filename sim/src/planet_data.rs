pub struct planet_data {
    pub id: String,
    pub radius: f64,
    pub position: [f64; 3],
}
pub const seed: u64 = 06042010;
pub const _main_planet: planet_data = planet_data {
    radius: 6_371_000.0,
    position: [0.0, 0.0, 0.0],
};