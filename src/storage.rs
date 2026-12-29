use std::path::PathBuf;

pub fn get_output_dir() -> Result<PathBuf, ()> {
    let config = crate::parser::get_parsed_config();
    match config.output_path.as_str() {
        "default" => dirs::audio_dir().ok_or_else(|| panic!("Couldnt find music folder")),
        custom_path => Ok(PathBuf::from(custom_path)),
    }
}
