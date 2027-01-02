use super::chunk_data::chunk_data;
use super::chunk_id;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Default)]
pub struct chunk_storage {
    pub chunks: Vec<chunk_data>,
}

impl chunk_storage {
    pub fn get(&self, _id: chunk_id) -> Option<&chunk_data> {
        self.chunks.get(_id.0 as usize)
    }

    pub fn len(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }
}
