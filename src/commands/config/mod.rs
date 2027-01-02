use std::fs;

use crate::logger::log_fatal;

pub mod output;
pub mod show_download_bar;
pub mod verbose;

pub(super) fn update_toml_key(key: &str, formatted_value: &str) {
    let config_file = crate::config::get_config_dir().join("config.toml");
    let content = crate::config::get_config_string();

    let mut found = false;
    let mut updated: String = content
        .lines()
        .map(|line| {
            let trimmed = line.trim_start();
            if trimmed == key
                || trimmed.starts_with(&format!("{key} "))
                || trimmed.starts_with(&format!("{key}="))
            {
                found = true;
                format!("{key} = {formatted_value}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    if !found {
        if !updated.is_empty() {
            updated.push('\n');
        }
        updated.push_str(&format!("{key} = {formatted_value}"));
    }

    fs::write(&config_file, updated)
        .unwrap_or_else(|err| log_fatal(&format!("Couldn't write config.toml: {err}")));
}
