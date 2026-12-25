// codechi:test rit
//! hooks_path_report: a relative core.hooksPath refused naming the value, a core.hooksPath set in the system or
//! global config refused naming the shared folder and the repository's own, and a git failure in the cli's own words.
//! Each next is compared as a POSIX shell prints it (fill_next_words with shell_word_for for POSIX): a path with a
//! space is one quoted word there, raw on the line.

use std::path::{Path, PathBuf};

use wuji_types::{ConfigScope, GitError, HooksPathError};

use super::hooks_path_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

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

/// The repository's own hooks folder as the platform joins `hooks` onto the common dir: `unix`, or `windows` there.
fn own<'a>(unix: &'a str, windows: &'a str) -> &'a str {
    if cfg!(windows) { windows } else { unix }
}

fn shared(value: &str, scope: &str, origin: &str, folder: &str, own_folder: &str, next: &str) -> Report {
    let text = |value: &str| OutValue::Text(value.to_string());
    Report {
        verb: "guard".to_string(),
        exit: ExitCode::Refused,
        outcome: "shared-hooks-folder".to_string(),
        lines: vec![
            format!(
                "core.hooksPath is \"{value}\", set in the {scope} git config ({origin}): every repository that uses \
                 that config shares the hooks folder {folder}"
            ),
            "the guard's hooks there would run in each of those repositories, and in each one where Wuji is not set \
             up git would refuse every ref update, every commit and even git init"
                .to_string(),
            "nothing was written".to_string(),
            "to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared \
             folder's hooks running here after the guard allows a move"
                .to_string(),
            "more: \"Using Wuji across many repositories\" in Wuji's README".to_string(),
        ],
        owner: Some(format!("the {scope} git config ({origin})")),
        next: next.to_string(),
        fields: vec![
            ("hooks_path".to_string(), text(value)),
            ("scope".to_string(), text(scope)),
            ("origin".to_string(), text(origin)),
            ("folder".to_string(), text(folder)),
            ("own_folder".to_string(), text(own_folder)),
        ],
    }
}

#[test]
fn each_hooks_path_refusal_names_what_stopped_it_and_a_git_failure_is_a_failure() {
    let relative = |value: &str| HooksPathError::Relative { value: PathBuf::from(value) };
    let shared_error = |value: &str, scope: ConfigScope, origin: &str, folder: &str| HooksPathError::Shared {
        value: PathBuf::from(value),
        scope,
        origin: PathBuf::from(origin),
        folder: PathBuf::from(folder),
    };
    let cases = [
        (
            relative("myhooks"),
            "/r/.git",
            refused(
                "myhooks",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain myhooks",
            ),
        ),
        (
            relative(".husky"),
            "/r/.git",
            refused(
                ".husky",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain .husky",
            ),
        ),
        (
            relative("my hooks"),
            "/r/.git",
            refused(
                "my hooks",
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain 'my hooks'",
            ),
        ),
        (
            shared_error("/home/u/hooks", ConfigScope::Global, "/home/u/.gitconfig", "/home/u/hooks"),
            "/r/.git",
            shared(
                "/home/u/hooks",
                "global",
                "/home/u/.gitconfig",
                "/home/u/hooks",
                own("/r/.git/hooks", "/r/.git\\hooks"),
                own(
                    "git config core.hooksPath /r/.git/hooks, then ccwuji guard install --actor <name> \
                     --chain /home/u/hooks",
                    "git config core.hooksPath '/r/.git\\hooks', then ccwuji guard install --actor <name> \
                     --chain /home/u/hooks",
                ),
            ),
        ),
        (
            shared_error("~/my hooks", ConfigScope::System, "/etc/gitconfig", "/home/u/my hooks"),
            "/my repo/.git",
            shared(
                "~/my hooks",
                "system",
                "/etc/gitconfig",
                "/home/u/my hooks",
                own("/my repo/.git/hooks", "/my repo/.git\\hooks"),
                own(
                    "git config core.hooksPath '/my repo/.git/hooks', then ccwuji guard install --actor <name> \
                     --chain '/home/u/my hooks'",
                    "git config core.hooksPath '/my repo/.git\\hooks', then ccwuji guard install --actor <name> \
                     --chain '/home/u/my hooks'",
                ),
            ),
        ),
        (
            HooksPathError::Git(GitError::refusal(vec!["config".to_string()], "fatal: gitio text 7731")),
            "/r/.git",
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
    for (error, common, expected) in cases {
        let mut got = hooks_path_report(&error, Path::new(common));
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        assert_eq!(got, expected, "{error:?}");
    }
}
