use std::fmt::Display;

pub fn clonefile_refused(why: impl Display) -> String {
    format!("clonefile refused: {why}")
}
