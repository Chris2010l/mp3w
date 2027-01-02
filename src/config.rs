use crate::logger::{log_fatal, log_verbose};
use serde::Deserialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u16,
    pub output_path: String,
    pub show_download_bar: bool,
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            output_path: "default".to_string(),
            show_download_bar: true,
            verbose: false,
        }
    }
}

const DEFAULT_CONFIG: &str = r#"
# This is the default config only change it with the cli tool, unless you know what you are doing!
# If a crash happened when modifying the file please reset the file with "mp3w config --reset"

# Don't touch the version or it will probably fail!!!
version = 1


# EXAMPLE: mp3w config output /your/path/to/the/output/you/want
output_path = "default"

show_download_bar = true
verbose = false
"#;

pub fn get_config_dir() -> PathBuf {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| log_fatal("Couldn't find config directory"))
        .join("mp3w");
    log_verbose(&format!(
        "Resolved config directory: {}",
        config_dir.display()
    ));
    config_dir
}

pub fn create_default_config() {
    let config_dir = get_config_dir();
    fs::create_dir_all(&config_dir)
        .unwrap_or_else(|err| log_fatal(&format!("Couldn't create config directories: {err}")));
    let config_file = config_dir.join("config.toml");

    if !config_file.exists() {
        log_verbose(&format!(
            "Creating default config file at {}",
            config_file.display()
        ));
        fs::write(&config_file, &DEFAULT_CONFIG)
            .unwrap_or_else(|err| log_fatal(&format!("Couldn't write to the config file: {err}")));
    } else {
        log_verbose(&format!(
            "Config file already exists at {}",
            config_file.display()
        ));
    }
}

pub fn get_config_string() -> String {
    let config_file_path = get_config_dir().join("config.toml");
    log_verbose(&format!(
        "Reading config file from {}",
        config_file_path.display()
    ));
    let config_str = fs::read_to_string(&config_file_path)
        .unwrap_or_else(|err| log_fatal(&format!("Couldn't read config.toml: {err}")));
    config_str
}
