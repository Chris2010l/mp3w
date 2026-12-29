use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub output_path: String,
}

pub fn get_parsed_config() -> Config {
    let config = crate::config::get_config_string();
    toml::from_str(&config).expect("Couldnt parse config.toml")
}
