use wuji_types::{Oid, PushLease, PushRef};

use super::{after_failed_push, AfterPush};

const DEVELOP: &str = "refs/heads/develop-3.3.x";
const CANDIDATE: &str = "refs/heads/candidate-3.3.x";

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn listed(rows: &[(char, &str)]) -> Vec<(Oid, String)> {
    rows.iter().map(|(c, name)| (id(*c), name.to_string())).collect()
}

#[test]
fn after_failed_push_reads_the_remote_against_the_read_and_the_push() {
    let sent = [
        PushRef { refname: DEVELOP.to_string(), new: Some(id('a')), lease: PushLease::Absent },
        PushRef { refname: CANDIDATE.to_string(), new: Some(id('b')), lease: PushLease::At(id('b')) },
    ];
    let before = [None, Some(id('b'))];
    let changed = |refname: &str| AfterPush::Changed { refname: refname.to_string() };
    let rows = [
        ("as read, other refs aside", listed(&[('b', CANDIDATE), ('f', "refs/heads/main")]), AfterPush::AsBefore),
        ("each sent ref at the id sent", listed(&[('a', DEVELOP), ('b', CANDIDATE)]), AfterPush::AllSent),
        ("the created branch at another id", listed(&[('c', DEVELOP), ('b', CANDIDATE)]), changed(DEVELOP)),
        ("the guarded sibling deleted", listed(&[]), changed(CANDIDATE)),
        ("the branch made at the id sent, the sibling moved", listed(&[('a', DEVELOP), ('c', CANDIDATE)]), changed(CANDIDATE)),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(name, now, want)| {
            let got = after_failed_push(&sent, &before, now);
            (got != *want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
