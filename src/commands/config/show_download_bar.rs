use crate::logger::log_verbose;

pub fn update_show_download_bar(enabled: bool) {
    let value = enabled.to_string();
    log_verbose(&format!("Writing TOML key show_download_bar = {value}"));
    super::update_toml_key("show_download_bar", &value);
}
