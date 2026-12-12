// codechi:test rit
//! shared_status_report: exit 0 "shared-hooks-folder" with install's lines 1, 2 and 4, then whether Wuji's hooks are
//! in the shared folder, which also decides whether next goes on to delete them from it. Each next is compared as a
//! POSIX shell prints it (fill_next_words with shell_word_for for POSIX).

use std::path::{Path, PathBuf};

use gitio::ConfigScope;
use land::{GuardState, HookState, SharedHooksPath};

use super::shared_status_report;
use crate::report::{fill_next_words, shell_word_for, ExitCode, OutValue, Report};

const FOLDER: &str = "/home/u/hooks";

fn text(value: &str) -> OutValue {
    OutValue::Text(value.to_string())
}

/// install's next for FOLDER and the common dir /r/.git, with `hooks` joined as the platform joins it.
fn install_next() -> &'static str {
    if cfg!(windows) {
        "git config core.hooksPath '/r/.git\\hooks', then ccwuji guard install --actor <name> --chain /home/u/hooks"
    } else {
        "git config core.hooksPath /r/.git/hooks, then ccwuji guard install --actor <name> --chain /home/u/hooks"
    }
}

fn state(reference_transaction: HookState, pre_push: HookState) -> GuardState {
    GuardState {
        refs: None,
        protected: Vec::new(),
        hooks_dir: PathBuf::from(FOLDER),
        reference_transaction,
        pre_push,
        shared: None,
        relative: None,
    }
}

#[test]
fn shared_status_names_the_shared_folder_and_whether_wujis_hooks_are_there() {
    const NOT_THERE: &str = "ccwuji guard install will refuse it until this repository has a hooks folder of its own";
    const THERE: &str = "the guard's hooks are in that shared folder now";
    let delete = ", then delete the hooks whose last line is exec ccwuji guard-hook from /home/u/hooks once no other \
                  guarded repository uses it";
    let shared = SharedHooksPath {
        value: PathBuf::from(FOLDER),
        scope: ConfigScope::Global,
        origin: PathBuf::from("/home/u/.gitconfig"),
        folder: PathBuf::from(FOLDER),
    };
    let rows = [
        (HookState::Missing, HookState::Missing, NOT_THERE, install_next().to_string(), "missing", "missing"),
        (HookState::Wuji, HookState::Missing, THERE, format!("{}{delete}", install_next()), "wuji", "missing"),
        (HookState::Missing, HookState::Wuji, THERE, format!("{}{delete}", install_next()), "missing", "wuji"),
    ];
    for (reference_transaction, pre_push, last, next, rt_word, pp_word) in rows {
        let mut got = shared_status_report(&state(reference_transaction, pre_push), &shared, Path::new("/r/.git"));
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        let expected = Report {
            verb: "guard".to_string(),
            exit: ExitCode::Done,
            outcome: "shared-hooks-folder".to_string(),
            lines: vec![
                "core.hooksPath is \"/home/u/hooks\", set in the global git config (/home/u/.gitconfig): every \
                 repository that uses that config shares the hooks folder /home/u/hooks"
                    .to_string(),
                "the guard's hooks there would run in each of those repositories, and in each one where Wuji is not \
                 set up git would refuse every ref update, every commit and even git init"
                    .to_string(),
                "to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared \
                 folder's hooks running here after the guard allows a move"
                    .to_string(),
                last.to_string(),
            ],
            owner: Some("the global git config (/home/u/.gitconfig)".to_string()),
            next,
            fields: vec![
                ("hooks_dir".to_string(), text(FOLDER)),
                ("reference_transaction".to_string(), text(rt_word)),
                ("pre_push".to_string(), text(pp_word)),
                ("origin_branch".to_string(), OutValue::Null),
                ("integration_branch".to_string(), OutValue::Null),
                ("remote".to_string(), OutValue::Null),
            ],
        };
        assert_eq!(got, expected, "{reference_transaction:?} {pre_push:?}");
    }
}
