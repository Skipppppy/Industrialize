use crate::version::version;
use serde::{Deserialize, Serialize};

#[allow(non_camel_case_types)]
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct mod_compatibility {
    pub foundation: String,
    pub api: version,
    pub abi: version,
}

impl mod_compatibility {
    pub fn validate(&self) -> Result<(), String> {
        semver::VersionReq::parse(&self.foundation)
            .map_err(|_error| format!("invalid foundation version requirement: {}", _error))?;

        Ok(())
    }

    pub fn is_foundation_compatible(&self, _version: &str) -> Result<bool, String> {
        let _requirement =
            semver::VersionReq::parse(&self.foundation).map_err(|_error| _error.to_string())?;

        let _version = semver::Version::parse(_version).map_err(|_error| _error.to_string())?;

        Ok(_requirement.matches(&_version))
    }

    pub fn is_api_compatible(&self, _api: version) -> bool {
        self.api.major == _api.major && _api.minor >= self.api.minor
    }

    pub fn is_abi_compatible(&self, _abi: version) -> bool {
        self.abi == _abi
    }

    pub fn is_compatible_with(
        &self,
        _foundation: &str,
        _api: version,
        _abi: version,
    ) -> Result<bool, String> {
        Ok(self.is_foundation_compatible(_foundation)?
            && self.is_api_compatible(_api)
            && self.is_abi_compatible(_abi))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_compatibility() {
        let _compatibility = mod_compatibility {
            foundation: ">=0.0.1,<0.0.3".to_string(),
            api: version::new(1, 0, 0),
            abi: version::new(1, 0, 0),
        };

        assert!(_compatibility.validate().is_ok());
    }

    #[test]
    fn test_invalid_foundation_requirement() {
        let _compatibility = mod_compatibility {
            foundation: "invalid".to_string(),
            api: version::new(1, 0, 0),
            abi: version::new(1, 0, 0),
        };

        assert!(_compatibility.validate().is_err());
    }
    #[test]
    fn test_foundation_compatibility() {
        let _compatibility = mod_compatibility {
            foundation: ">=0.0.1,<0.0.3".to_string(),
            api: version::new(1, 0, 0),
            abi: version::new(1, 0, 0),
        };

        assert!(_compatibility.is_foundation_compatible("0.0.1").unwrap());
        assert!(_compatibility.is_foundation_compatible("0.0.2").unwrap());
        assert!(!_compatibility.is_foundation_compatible("0.0.3").unwrap());
        assert!(!_compatibility.is_foundation_compatible("0.0.0").unwrap());
    }

    #[test]
    fn test_full_compatibility() {
        let _compatibility = mod_compatibility {
            foundation: ">=0.0.1,<0.0.3".to_string(),
            api: version::new(1, 0, 0),
            abi: version::new(1, 0, 0),
        };

        assert!(
            _compatibility
                .is_compatible_with("0.0.2", version::new(1, 1, 0), version::new(1, 0, 0))
                .unwrap()
        );

        assert!(
            !_compatibility
                .is_compatible_with("0.0.3", version::new(1, 1, 0), version::new(1, 0, 0))
                .unwrap()
        );
    }
}
