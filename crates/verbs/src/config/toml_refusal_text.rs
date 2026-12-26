use std::path::Path;

pub fn toml_refusal_text(toml_path: &Path, reason: &str) -> String {
    format!("{}: {reason}", toml_path.display())
}
