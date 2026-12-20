use serde::{Deserialize, Serialize};

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl version {
    pub fn new(_major: u32, _minor: u32, _patch: u32) -> Self {
        Self {
            major: _major,
            minor: _minor,
            patch: _patch,
        }
    }

    pub fn parse(_input: &str) -> Result<Self, String> {
        let mut _parts = _input.split('.');

        let _major = _parts
            .next()
            .ok_or("missing major version")?
            .parse::<u32>()
            .map_err(|_error| _error.to_string())?;
        let _minor = _parts
            .next()
            .ok_or("missing minor version")?
            .parse::<u32>()
            .map_err(|_error| _error.to_string())?;
        let _patch = _parts
            .next()
            .ok_or("missing patch version")?
            .parse::<u32>()
            .map_err(|_error| _error.to_string())?;

        if _parts.next().is_some() {
            return Err("too many version components".to_string());
        }

        Ok(Self::new(_major, _minor, _patch))
    }
}

impl std::fmt::Display for version {
    fn fmt(&self, _f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(_f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl TryFrom<String> for version {
    type Error = String;

    fn try_from(_value: String) -> Result<Self, Self::Error> {
        Self::parse(&_value)
    }
}

impl From<version> for String {
    fn from(_value: version) -> Self {
        _value.to_string()
    }
}
