// codechi:test rit
//! Display for ZoneResolveError: each refusal the zone resolve makes itself as literal text, and the Git and Write
//! arms with the nested gitio and guard texts they embed. The Join, Oplog, Files and Tree arms embed another crate's
//! text and have no row here.

use super::ZoneResolveError;
use crate::guard::GuardError;
use gitio::{GitError, Oid};
use join::MarkedFile;
use oplog::{OpPhase, OpRecord, OpResult};
use std::io;
use std::path::PathBuf;

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

const STATE: &str = "/r/.git/worktrees/c/wuji-zone-replay.json";

#[test]
fn each_variant_says_why_and_names_what_it_carries() {
    let git = GitError { args: vec!["rev-parse".into(), "--git-dir".into()], code: Some(128), stderr: "fatal: not a repo\n".into() };
    let write = GuardError::Io { path: PathBuf::from(STATE), error: io::Error::from(io::ErrorKind::PermissionDenied) };
    let record = OpRecord {
        op_id: "op-7".to_string(),
        key: "after-publish:refs/heads/zone/c:a:b:op-7".to_string(),
        kind: "after-publish".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 9,
        phase: OpPhase::Failed,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    };
    let files = vec![
        MarkedFile { path: PathBuf::from("a.txt"), lines: vec![2, 4] },
        MarkedFile { path: PathBuf::from("dir/b.txt"), lines: vec![7] },
    ];
    let rows = [
        (ZoneResolveError::Git(git), "zone resolve git: git rev-parse --git-dir: exit code 128: fatal: not a repo".to_string()),
        (ZoneResolveError::Write(write), format!("zone resolve state: {STATE}: permission denied")),
        (
            ZoneResolveError::Op(record),
            "op op-7 (key after-publish:refs/heads/zone/c:a:b:op-7) moved nothing: a ref was not at its expected value \
             or the key is already done in the op log; the state was kept, so run the resolve again"
                .to_string(),
        ),
        (
            ZoneResolveError::StillMarked { files },
            "conflict markers remain; the zone was not moved:\n  a.txt (lines 2, 4)\n  dir/b.txt (lines 7)\nremove \
             them, then run the resolve again"
                .to_string(),
        ),
        (
            ZoneResolveError::StateStale {
                state: PathBuf::from(STATE),
                refname: "refs/heads/zone/c".to_string(),
                expected: Some(oid('1')),
                actual: Some(oid('2')),
            },
            format!(
                "refs/heads/zone/c is at 2222222222222222222222222222222222222222, not at \
                 1111111111111111111111111111111111111111 as the paused replay left it, so {STATE} no longer describes \
                 the zone; it was kept and nothing was moved"
            ),
        ),
        (
            ZoneResolveError::StateStale {
                state: PathBuf::from(STATE),
                refname: "refs/wuji/replayed/c/3333333333333333333333333333333333333333".to_string(),
                expected: Some(oid('4')),
                actual: None,
            },
            format!(
                "refs/wuji/replayed/c/3333333333333333333333333333333333333333 is absent, not at \
                 4444444444444444444444444444444444444444 as the paused replay left it, so {STATE} no longer describes \
                 the zone; it was kept and nothing was moved"
            ),
        ),
        (
            ZoneResolveError::StateStale {
                state: PathBuf::from(STATE),
                refname: "refs/wuji/replayed/c/3333333333333333333333333333333333333333".to_string(),
                expected: None,
                actual: Some(oid('5')),
            },
            format!(
                "refs/wuji/replayed/c/3333333333333333333333333333333333333333 is at \
                 5555555555555555555555555555555555555555, not absent as the paused replay left it, so {STATE} no \
                 longer describes the zone; it was kept and nothing was moved"
            ),
        ),
        (
            ZoneResolveError::NothingToResolve { state: PathBuf::from(STATE) },
            format!("nothing to resolve: {STATE} does not exist, so no zone replay is paused in this folder"),
        ),
        (
            ZoneResolveError::NotOurs { path: PathBuf::from(STATE), reason: "byte 0: expected '{'".to_string() },
            format!("{STATE} is not a zone replay state land wrote: byte 0: expected '{{'; it was kept and nothing was moved"),
        ),
        (
            ZoneResolveError::Unencodable { path: PathBuf::from("dir/a.txt") },
            "path dir/a.txt is not UTF-8 and cannot be written without loss; the state was not written".to_string(),
        ),
    ];
    for (error, expected) in rows {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
