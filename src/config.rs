use std::{fs, path::PathBuf};

const DEFAULT_CONFIG: &str = r#"
#This is the default config only change it with the cli tool!


#EXAMPLE: mp3w config output /your/path/to/the/output/you/want
output_path = "default"

"#;

pub fn get_config_dir() -> PathBuf {
    let config_dir = dirs::config_dir()
        .expect("Couldnt find config directory")
        .join("mp3w");
    return config_dir;
}

pub fn create_default_config() {
    let config_dir = get_config_dir();
    fs::create_dir_all(&config_dir).expect("Couldnt create config file");
    let config_file = config_dir.join("config.toml");

    if !config_file.exists() {
        fs::write(&config_file, &DEFAULT_CONFIG).expect("Couldnt write to the config file");
    }
}

pub fn get_config_string() -> String {
    let config_file_path = get_config_dir().join("config.toml");
    let config_str = fs::read_to_string(config_file_path).expect("Couldnt read the config file");
    return config_str;
}
