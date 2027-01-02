use super::chunks::chunk_storage::chunk_storage;
use super::icosphere::icosphere_mesh;
use crate::data::planet_data::planet_definition;
use super::terrain::terrain_settings;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone)]
pub struct planet {
    pub definition: planet_definition,
    pub mesh: icosphere_mesh,
    pub chunks: chunk_storage,
    pub terrain: terrain_settings,
}

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct planet_generation_settings {
    pub subdivisions: u32,
}
