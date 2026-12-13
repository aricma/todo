use std::path::Path;

pub fn shown_path(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}
