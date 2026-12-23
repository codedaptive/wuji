use super::Fixture;
use snapshot::Formatter;
use std::{path::PathBuf, time::Duration};
use wuji_types::ChildExit;

pub fn formatter(f: &Fixture, exit: ChildExit) -> Formatter {
    let program = PathBuf::from("/wuji-fixture/bin/format");
    f.files.set_answer(&program, exit);
    Formatter {
        program,
        args: vec!["literal $(touch unexpected)".into(), "--".into()],
        timeout: Duration::from_secs(60),
    }
}
