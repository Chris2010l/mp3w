use crate::logger::log_verbose;

pub fn update_verbose(enabled: bool) {
    let value = enabled.to_string();
    log_verbose(&format!("Writing TOML key verbose = {value}"));
    super::update_toml_key("verbose", &value);
}
