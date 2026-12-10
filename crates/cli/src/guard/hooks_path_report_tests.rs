//! hooks_path_report: a relative core.hooksPath refused naming the value, and a git failure in the cli's own words.
//! Each next is compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX): a value with a
//! space is one quoted word there, raw on the line.

use std::path::PathBuf;

use gitio::GitError;
use land::HooksPathError;

use super::hooks_path_report;
use crate::report::{fill_next_words, shell_word_for, ExitCode, Report};

fn refused(value: &str, next: &str) -> Report {
    Report {
        verb: "guard".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!(
                "core.hooksPath is \"{value}\", not an absolute path: git resolves a relative hooks path in each \
                 folder, so one install cannot guard them all"
            ),
            "nothing was written".to_string(),
        ],
        owner: Some("the repository's git config".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn a_relative_hooks_path_is_refused_naming_it_and_a_git_failure_is_a_failure() {
    let relative = |value: &str| HooksPathError::Relative { value: PathBuf::from(value) };
    let cases = [
        (
            relative("myhooks"),
            refused(
                "myhooks",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain myhooks",
            ),
        ),
        (
            relative(".husky"),
            refused(
                ".husky",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain .husky",
            ),
        ),
        (
            relative("my hooks"),
            refused(
                "my hooks",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain 'my hooks'",
            ),
        ),
        (
            HooksPathError::Git(GitError::refusal(vec!["config".to_string()], "fatal: gitio text 7731")),
            Report {
                verb: "guard".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["git could not read core.hooksPath".to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (error, expected) in cases {
        let mut got = hooks_path_report(&error);
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        assert_eq!(got, expected, "{error:?}");
    }
}
