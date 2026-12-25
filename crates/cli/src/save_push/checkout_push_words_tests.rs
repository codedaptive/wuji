// codechi:test zut
use verbs::report::ExitCode;

use super::{checkout_push_words, PushAnswer};

fn answer(outcome: &str, line: &str, owner: &str, next: &str) -> PushAnswer {
    PushAnswer {
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: vec![line.to_string()],
        owner: Some(owner.to_string()),
        next: Some(next.to_string()),
        remote_commit: None,
        kept: None,
        reason: None,
    }
}

#[test]
fn a_checkout_push_answer_names_the_checkout_and_leaves_the_remotes_words_alone() {
    let rows = [
        (
            "diverged",
            answer(
                "remote-diverged",
                "cloud holds refs/heads/topic at 11, this request's last checkpoint",
                "this request",
                "ask the zone coordinator; nothing on cloud was changed",
            ),
            answer(
                "remote-diverged",
                "cloud holds refs/heads/topic at 11, this checkout's last checkpoint",
                "this checkout",
                "ask whoever made this checkout; nothing on cloud was changed",
            ),
        ),
        (
            "remote-refused",
            answer("push-refused", "cloud refused it: this request is denied", "whoever runs cloud", "fix"),
            answer("push-refused", "cloud refused it: this request is denied", "whoever runs cloud", "fix"),
        ),
    ];
    for (name, given, expected) in rows {
        assert_eq!(checkout_push_words(given), expected, "{name}");
    }
}
