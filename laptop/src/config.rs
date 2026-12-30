use std::fs;
use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::Path;

use serde::Deserialize;
use crate::error::TabSweepError;

/// Everything the user can change without touching the code.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub address: IpAddr,
    pub port:u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            // Only this laptop can connect until the user says otherwise.
            address: IpAddr::V4(Ipv4Addr::LOCALHOST),
            port: 27183,
        }
    }
}

impl Settings {
    /// Reads the settings file. A missing file means "use the defaults".
    pub fn load(path: &Path) -> Result<Self, TabSweepError> {
        let bad_settings = |reason: String| TabSweepError::BadSettings {
            path: path.to_path_buf(),
            reason,
        };

        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(bad_settings(error.to_string())),
        };

        toml::from_str(&text).map_err(|error| bad_settings(error.to_string()))
    }

    /// The address and port together, ready to listen on.
    pub fn socket_address(&self) -> SocketAddr {
        SocketAddr::new(self.address, self.port)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let settings = Settings::load(Path::new("no-such-settings.toml")).unwrap();
        assert_eq!(settings, Settings::default());
    }

    #[test]
    fn a_file_can_change_just_one_setting() {
        let settings: Settings = toml::from_str("port = 9000").unwrap();
        assert_eq!(settings.port, 9000);
        assert_eq!(settings.address, Settings::default().address);
    }

    #[test]
    fn a_misspelt_setting_is_an_error() {
        assert!(toml::from_str::<Settings>("prot = 9000").is_err());
    }
}
