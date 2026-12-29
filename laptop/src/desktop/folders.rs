use std::env;
use std::path::PathBuf;

/// Where the settings file lives. usually `~/.config/tabsweep/settings.toml`.
pub fn settings_file() -> Option<PathBuf> {
    let config_folder = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::home_dir().map(|home| home.join(".config")))?;

    Some(config_folder.join("tabsweep").join("settings.toml"))
}
