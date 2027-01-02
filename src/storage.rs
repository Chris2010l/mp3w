use std::path::PathBuf;

use crate::logger::{log_fatal, log_verbose};

pub fn get_output_dir() -> Result<PathBuf, ()> {
    let config = crate::parser::get_parsed_config();
    let dir = match config.output_path.as_str() {
        "default" => {
            dirs::audio_dir().unwrap_or_else(|| log_fatal("Couldn't find audio directory"))
        }
        custom_path => PathBuf::from(custom_path),
    };

    log_verbose(&format!("Resolved output directory: {}", dir.display()));
    Ok(dir)
}
