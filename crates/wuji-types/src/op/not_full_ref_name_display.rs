use super::NotFullRefName;
use std::fmt;

impl fmt::Display for NotFullRefName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a full ref name")
    }
}
