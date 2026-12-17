// codechi:test rit
//! resolution_key_at: the key and the calls made for a full key, a missing side, a folder side and a git failure.

use crate::fake_call::FakeCall;
use crate::replay_git_fake::ReplayGitFake;
use crate::resolution_key_at::resolution_key_at;
use gitio::{EntryKind, GitError, Oid, TreeEntryError};
use std::path::{Path, PathBuf};

const BASE: &str = "1111111111111111111111111111111111111111";
const OURS: &str = "2222222222222222222222222222222222222222";
const THEIRS: &str = "3333333333333333333333333333333333333333";
const BASE_BLOB: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OURS_BLOB: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const THEIRS_BLOB: &str = "cccccccccccccccccccccccccccccccccccccccc";
const PATH: &str = "src/a.rs";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn asked(tree: &str) -> FakeCall {
    FakeCall::TreeEntryTyped { tree: oid(tree), path: PathBuf::from(PATH) }
}

fn answer(git: &mut ReplayGitFake, tree: &str, entry: Result<Option<Oid>, TreeEntryError>) {
    git.tree_entries.insert((oid(tree), PathBuf::from(PATH)), entry);
}

/// Each tree's tree_entry_typed answer at PATH; a tree not listed has no entry.
type Answers = Vec<(&'static str, Result<Option<Oid>, TreeEntryError>)>;
/// A case: its name, the answers, the key expected and the calls expected.
type Row = (&'static str, Answers, Result<Option<String>, GitError>, Vec<FakeCall>);

#[test]
fn keys_the_three_blobs_or_stops_at_the_first_side_without_one() {
    let failure = GitError::refusal(Vec::new(), "fatal: bad object");
    let folder = TreeEntryError::NotABlob { path: PathBuf::from(PATH), kind: EntryKind::Tree };
    let full = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-cccccccccccccccccccccccccccccccccccccccc";
    let rows: Vec<Row> = vec![
        (
            "full key",
            vec![(BASE, Ok(Some(oid(BASE_BLOB)))), (OURS, Ok(Some(oid(OURS_BLOB)))), (THEIRS, Ok(Some(oid(THEIRS_BLOB))))],
            Ok(Some(full.to_string())),
            vec![asked(BASE), asked(OURS), asked(THEIRS)],
        ),
        ("base missing", vec![(OURS, Ok(Some(oid(OURS_BLOB)))), (THEIRS, Ok(Some(oid(THEIRS_BLOB))))], Ok(None), vec![asked(BASE)]),
        (
            "ours a folder",
            vec![(BASE, Ok(Some(oid(BASE_BLOB)))), (OURS, Err(folder)), (THEIRS, Ok(Some(oid(THEIRS_BLOB))))],
            Ok(None),
            vec![asked(BASE), asked(OURS)],
        ),
        (
            "theirs fails",
            vec![(BASE, Ok(Some(oid(BASE_BLOB)))), (OURS, Ok(Some(oid(OURS_BLOB)))), (THEIRS, Err(TreeEntryError::Git(failure.clone())))],
            Err(failure),
            vec![asked(BASE), asked(OURS), asked(THEIRS)],
        ),
    ];
    for (case, answers, expected, calls) in rows {
        let mut git = ReplayGitFake::default();
        for (tree, entry) in answers {
            answer(&mut git, tree, entry);
        }
        let key = resolution_key_at(&git, &oid(BASE), &oid(OURS), &oid(THEIRS), Path::new(PATH));
        assert_eq!(key, expected, "{case}");
        assert_eq!(git.calls.into_inner(), calls, "{case}");
    }
}
