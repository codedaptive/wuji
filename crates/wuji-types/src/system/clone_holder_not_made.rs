use std::fmt::Display;
use std::path::Path;

pub fn clone_holder_not_made(holder: &Path, why: impl Display) -> String {
    format!("could not make {}: {why}; nothing copied", holder.display())
}
