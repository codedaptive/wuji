use super::Fixture;
use wuji_types::Formatter;
use std::{path::PathBuf, time::Duration};
use system_memory::Answer;

pub fn formatter(f: &Fixture, answer: Answer) -> Formatter {
    let program = PathBuf::from("/wuji-fixture/bin/format");
    f.files.set_answer(&program, answer);
    Formatter {
        program,
        args: vec!["literal $(touch unexpected)".into(), "--".into()],
        timeout: Duration::from_secs(60),
    }
}
