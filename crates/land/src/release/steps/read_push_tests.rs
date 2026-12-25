use wuji_types::{Oid, PushLease, PushOutcome, PushRef, PushRefusal};

use super::{read_push, PushVerdict};

const DEVELOP: &str = "refs/heads/develop-3.3.x";
const CANDIDATE: &str = "refs/heads/candidate-3.3.x";

fn sent() -> Vec<PushRef> {
    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    vec![
        PushRef { refname: DEVELOP.to_string(), new: Some(a), lease: PushLease::Absent },
        PushRef { refname: CANDIDATE.to_string(), new: Some(b.clone()), lease: PushLease::At(b) },
    ]
}

fn refused(why: PushRefusal) -> PushOutcome {
    PushOutcome::Refused(why)
}

fn atomic() -> PushOutcome {
    refused(PushRefusal::Other("atomic push failed".to_string()))
}

#[test]
fn read_push_reads_the_remotes_answer_per_ref() {
    use PushOutcome::{Pushed, UpToDate};
    let refusal = |refname: &str, reason: &str| PushVerdict::Refused { refname: refname.to_string(), reason: reason.to_string() };
    let rows = [
        ("an answer short of the refs sent is a mismatch", vec![Pushed], PushVerdict::Mismatch),
        ("a create pushed beside its guard is created", vec![Pushed, UpToDate], PushVerdict::Done { created: vec![DEVELOP.to_string()] }),
        ("a create already at its id is not created", vec![UpToDate, UpToDate], PushVerdict::Done { created: vec![] }),
        ("a stale lease is named over an atomic sibling", vec![atomic(), refused(PushRefusal::StaleLease)], PushVerdict::Stale { refname: CANDIDATE.to_string() }),
        ("a hook refusal is named over an atomic sibling", vec![atomic(), refused(PushRefusal::Hook)], refusal(CANDIDATE, "declined by a hook")),
        ("a non-fast-forward refusal", vec![refused(PushRefusal::NonFastForward), UpToDate], refusal(DEVELOP, "non-fast-forward")),
        ("another refusal keeps git's words", vec![refused(PushRefusal::Other("remote rejected".to_string())), UpToDate], refusal(DEVELOP, "remote rejected")),
        ("git's words are named over an atomic sibling", vec![atomic(), refused(PushRefusal::Other("remote rejected".to_string()))], refusal(CANDIDATE, "remote rejected")),
        ("only atomic refusals are read as a failed push with the atomic words", vec![atomic(), atomic()], PushVerdict::AtomicOnly { git_line: "atomic push failed".to_string() }),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(name, outcomes, want)| {
            let got = read_push(&sent(), outcomes);
            (got != *want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
