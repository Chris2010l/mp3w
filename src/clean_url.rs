pub fn youtube(raw: String) -> String {
    if let Some((base, _)) = raw.split_once("&list=") {
        base.to_string()
    } else {
        raw.to_string()
    }
}
