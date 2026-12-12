use crate::report::{ExitCode, Report};

pub fn no_config_report(anything_left: bool) -> Report {
    let (exit, outcome, line, next) = if anything_left {
        (
            ExitCode::Refused,
            "no-config",
            "Wuji's config is gone, so uninit cannot tell landed work from work found nowhere else",
            "ccwuji init with the repository's values, then ccwuji uninit again",
        )
    } else {
        (ExitCode::Done, "nothing", "nothing of Wuji's is in this repository", "nothing to do")
    };
    Report {
        verb: "uninit".into(),
        exit,
        outcome: outcome.into(),
        lines: vec![line.into()],
        owner: None,
        next: next.into(),
        fields: Vec::new(),
    }
}
