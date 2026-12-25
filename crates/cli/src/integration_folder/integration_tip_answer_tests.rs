// codechi:test rit
//! integration_tip_answer: an existing branch is its tip; a missing one is refused before a write and a failure after
//! it; a read git failed is a failure either way.

use wuji_types::{GitError, Oid};

use super::{integration_tip_answer, TipRead};
use verbs::report::ExitCode;

const TIP: &str = "1111111111111111111111111111111111111111";

/// A row's expected answer: the tip, or the report's exit, outcome and first line.
type Expected = Result<Oid, (ExitCode, &'static str, &'static str)>;

/// A row: its label, what git's read returned, when the verb read it, and the expected answer.
type Row = (&'static str, Result<Option<Oid>, GitError>, TipRead, Expected);

fn git_failed() -> GitError {
    GitError {
        args: vec!["rev-parse".to_string(), "refs/heads/integration".to_string()],
        code: Some(128),
        stderr: "fatal: bad object".to_string(),
    }
}

#[test]
fn each_read_and_moment_gives_its_answer() {
    let tip = Oid::parse(TIP).unwrap();
    let failed = "git could not read the integration branch integration";
    let missing = "refs/heads/integration does not exist; nothing was written and no ref moved";
    let rows: Vec<Row> = vec![
        ("present, before", Ok(Some(tip.clone())), TipRead::BeforeWrite, Ok(tip.clone())),
        ("present, after", Ok(Some(tip.clone())), TipRead::AfterWrite, Ok(tip.clone())),
        ("missing, before", Ok(None), TipRead::BeforeWrite, Err((ExitCode::Refused, "refused", missing))),
        ("missing, after", Ok(None), TipRead::AfterWrite, Err((ExitCode::Failure, "failed", failed))),
        ("git failed, before", Err(git_failed()), TipRead::BeforeWrite, Err((ExitCode::Failure, "failed", failed))),
        ("git failed, after", Err(git_failed()), TipRead::AfterWrite, Err((ExitCode::Failure, "failed", failed))),
    ];
    for (label, read, when, expected) in rows {
        let answer = integration_tip_answer(read, "land", "integration", when);
        match (answer, expected) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{label}"),
            (Err(report), Err((exit, outcome, line))) => {
                assert_eq!(report.exit, exit, "{label}: exit");
                assert_eq!(report.outcome, outcome, "{label}: outcome");
                assert_eq!(report.lines.first().map(String::as_str), Some(line), "{label}: first line");
            }
            (answer, _) => panic!("{label}: unexpected answer {answer:?}"),
        }
    }
}
