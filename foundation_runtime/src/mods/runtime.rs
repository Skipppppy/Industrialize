#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct mod_runtime_id(pub u64);

#[allow(non_camel_case_types)]
pub struct mod_runtime_id_allocator {
    _next_id: u64,
}

impl mod_runtime_id_allocator {
    pub fn new() -> Self {
        Self { _next_id: 1 }
    }

    pub fn allocate(&mut self) -> Option<mod_runtime_id> {
        let _id = self._next_id;
        self._next_id = self._next_id.checked_add(1)?;

        Some(mod_runtime_id(_id))
    }
}
