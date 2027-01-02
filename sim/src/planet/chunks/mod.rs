#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct chunk_id(pub u32);

pub mod chunk_data;
pub mod chunk_storage;
pub mod generator;

pub use chunk_data::chunk_data as other_chunk_data;
pub use chunk_storage::chunk_storage as other_chunk_storage;
pub use generator::generate_chunks;
