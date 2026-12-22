// codechi:test zit
//! verb_notes: squash's notes name --message, misread shapes, --fix and --without;
//! publish's notes name --no-push and pushed, then --catch-up; commit-files's two notes name its branch and lock in
//! each folder, the same answer and its next git restore --staged for a stopped run's staged paths, and the folders
//! that refuse it, then --message; folder's, would-merge's and commit-files's notes are
//! pinned in full by verb_help_lines_tests; every other verb has none.
//! Unit test: verb_notes and the verb table are pure.

use super::verb_notes;
use crate::args::VERBS;

#[test]
fn squash_notes_name_the_message_its_trailers_and_the_two_misread_shapes() {
    let notes = verb_notes("squash");
    assert_eq!(notes.len(), 5, "{notes:?}");
    for token in ["--message <text>", "no trailers"] {
        assert!(notes[0].contains(token), "{token}: {}", notes[0]);
    }
    for token in ["\"- x: y\"", "\"<x>: <n> requests\""] {
        assert!(notes[1].contains(token), "{token}: {}", notes[1]);
    }
    assert!(notes[2].starts_with("--fix <request>: "), "{}", notes[2]);
    for token in ["joined", "the squash that is out", "same change ID", "ccwuji rereview"] {
        assert!(notes[2].contains(token), "{token}: {}", notes[2]);
    }
    assert!(notes[3].starts_with("--without <request>...: "), "{}", notes[3]);
    assert!(notes[3].contains("held back"), "{}", notes[3]);
    assert!(notes[3].matches("--without").count() > 1, "{}", notes[3]);
    assert!(notes[4].starts_with("--only <request>: "), "{}", notes[4]);
    for token in ["refs/wuji/request-squash/<zone>/<request>", "ccwuji withdraw <zone> --only <request>"] {
        assert!(notes[4].contains(token), "{token}: {}", notes[4]);
    }
}

#[test]
fn publish_notes_name_no_push_and_when_pushed_is_true_then_catch_up() {
    let notes = verb_notes("publish");
    assert_eq!(notes.len(), 2, "{notes:?}");
    for token in ["--no-push", "pushed is true only when an earlier publish"] {
        assert!(notes[0].contains(token), "{token}: {}", notes[0]);
    }
    assert!(notes[1].contains("--catch-up"), "{}", notes[1]);
}

#[test]
fn commit_files_notes_name_each_folders_branch_and_lock_then_the_message() {
    let notes = verb_notes("commit-files");
    assert_eq!(notes.len(), 2, "{notes:?}");
    for token in ["zone/<zone>", "join-<zone>", "integration", "under land", "request or attempt folder", "ccwuji save"] {
        assert!(notes[0].contains(token), "{token}: {}", notes[0]);
    }
    for token in ["same", "git restore --staged"] {
        assert!(notes[0].contains(token), "{token}: {}", notes[0]);
    }
    assert!(notes[1].starts_with("--message <text>"), "{}", notes[1]);
}

#[test]
fn every_other_verb_has_no_notes() {
    let noted = ["folder", "squash", "publish", "would-merge", "commit-files"];
    for verb in VERBS.iter().map(|verb| verb.name).chain(["--version"]).filter(|name| !noted.contains(name)) {
        assert!(verb_notes(verb).is_empty(), "{verb}");
    }
}
