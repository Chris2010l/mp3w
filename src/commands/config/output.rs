use std::path::Path;

use crate::logger::{log_fatal, log_verbose};

fn resolve_output_path(path: &Path) -> String {
    if path == Path::new("default") {
        log_verbose("Keeping output_path as 'default'");
        String::from("default")
    } else {
        let resolved = std::path::absolute(path)
            .unwrap_or_else(|err| log_fatal(&format!("Invalid output path: {err}")));
        log_verbose(&format!(
            "Resolved output path '{}' -> '{}'",
            path.display(),
            resolved.display()
        ));
        resolved.to_string_lossy().into_owned()
    }
}

/// Updates the output directory
pub fn update_output_path(new_path: String) {
    log_verbose(&format!("Updating output_path with input '{new_path}'"));
    let resolved_path = resolve_output_path(Path::new(&new_path));
    let formatted_value = format!("{resolved_path:?}");
    log_verbose(&format!("Writing TOML key output_path = {formatted_value}"));
    super::update_toml_key("output_path", &formatted_value);
}
