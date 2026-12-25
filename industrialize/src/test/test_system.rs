#[derive(Default)]
pub struct test_system {
    pub ticks: u64,
}

impl test_system {
    pub fn update(&mut self) {
        self.ticks += 1;
    }
}
