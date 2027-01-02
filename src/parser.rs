use crate::logger::{log_fatal, log_verbose, log_warn};
use toml::Table;

use crate::config::Config;

fn check_version(table: &Table) -> Result<u16, String> {
    let Some(raw_version) = table.get("version") else {
        return Err("Missing 'version' field".to_string());
    };

    let Some(value) = raw_version.as_integer() else {
        return Err("Invalid 'version' field type".to_string());
    };

    u16::try_from(value).map_err(|_| format!("Invalid version number: {value}"))
}

pub fn get_parsed_config() -> Config {
    let raw = crate::config::get_config_string();

    if raw.trim().is_empty() {
        log_verbose("Config file is empty; using default config");
        return Config::default();
    }

    let table: Table = toml::from_str(&raw)
        .unwrap_or_else(|err| log_fatal(&format!("Couldn't parse config.toml: {err}")));

    let expected_version = Config::default().version;
    log_verbose(&format!(
        "Checking config version (expected {expected_version})"
    ));

    match check_version(&table) {
        Ok(version) if version < expected_version => {
            log_warn(&format!(
                "Config version {version} is older than {expected_version}; using defaults for missing fields"
            ));
        }
        Ok(version) => {
            log_verbose(&format!("Config version {version} is up to date"));
        }
        Err(reason) => {
            log_warn(&format!(
                "{reason}; falling back to defaults where possible"
            ));
        }
    }

    let parsed_config: Config = table
        .try_into()
        .unwrap_or_else(|err| log_fatal(&format!("Couldn't parse config.toml: {err}")));

    log_verbose(&format!(
        "Loaded config: output_path={}, verbose={}, show_download_bar={}",
        parsed_config.output_path, parsed_config.verbose, parsed_config.show_download_bar
    ));

    parsed_config
}
