use serde::{Deserialize, Serialize};

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum mod_type {
    data,
    code,
    hybrid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct test_data {
        value: mod_type,
    }

    #[test]
    fn test_mod_type_deserialization() {
        let _data: test_data = toml::from_str("value = \"data\"").unwrap();
        assert_eq!(_data.value, mod_type::data);

        let _data: test_data = toml::from_str("value = \"code\"").unwrap();
        assert_eq!(_data.value, mod_type::code);

        let _data: test_data = toml::from_str("value = \"hybrid\"").unwrap();
        assert_eq!(_data.value, mod_type::hybrid);
    }

    #[test]
    fn test_invalid_mod_type() {
        assert!(toml::from_str::<test_data>("value = \"unknown\"").is_err());
    }
}
