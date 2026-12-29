use std::fs;

/// Updates the output directory
pub fn update_output_path(new_path: String) {
    let config_file = crate::config::get_config_dir().join("config.toml");
    let content = fs::read_to_string(&config_file).expect("Couldn't read config.toml");

    let updated: String = content
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("output_path") {
                format!("output_path = {:?}", new_path)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(config_file, updated).expect("Couldn't write config.toml");
}
