use wuji_types::GitError;

use super::push_failure_line;

fn failed(stderr: &str) -> GitError {
    GitError { args: vec!["push".to_string(), "origin".to_string()], code: Some(1), stderr: stderr.to_string() }
}

#[test]
fn push_failure_line_is_the_first_stderr_line_with_words_else_the_errors_text() {
    let rows = [
        ("a normal first line", "fatal: unable to access\nsecond line\n", "fatal: unable to access"),
        ("an empty first line is skipped", "\n   \nerror: atomic push not supported\nmore\n", "error: atomic push not supported"),
        ("no stderr gives the error's text", "", "git push origin: exit code 1: "),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(name, stderr, want)| {
            let got = push_failure_line(&failed(stderr));
            (got.is_empty() || got != *want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
