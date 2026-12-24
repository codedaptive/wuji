use wuji_types::hooked_refusal_text;
use crate::SaveError;
use std::fmt;

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Snapshot(error) => write!(f, "{error}"),
            SaveError::HookRefused(refusal) => {
                write!(f, "{}; no save commit was written and no branch moved", hooked_refusal_text(refusal))
            }
            SaveError::PathsRefused { paths } => {
                let listed: Vec<String> =
                    paths.iter().map(|refused| format!("{} ({})", refused.path.display(), refused.why)).collect();
                write!(f, "the save is refused: {}; nothing was committed and no branch moved", listed.join(", "))
            }
        }
    }
}
