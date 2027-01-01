use serde::Deserialize;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct planet_definition {
    pub id: String,
    pub name: String,
    pub radius: f64,
}
