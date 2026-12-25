use wuji_types::{IntentClose, Oid, PushLease, PushRef};

use super::push_close;

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

#[test]
fn push_close_is_done_when_landed_else_failed_naming_each_sent_ref_as_last_read() {
    let develop = "refs/heads/develop-3.3.x".to_string();
    let candidate = "refs/heads/candidate-3.3.x".to_string();
    let refs = [
        PushRef { refname: develop.clone(), new: Some(id('a')), lease: PushLease::Absent },
        PushRef { refname: candidate.clone(), new: Some(id('b')), lease: PushLease::At(id('b')) },
    ];
    let seen = [None, Some(id('c'))];
    let rows = [
        ("landed", true, Some(&seen[..]), IntentClose::Done),
        ("not landed, the remote read", false, Some(&seen[..]),
            IntentClose::Failed { refs: vec![(develop, None), (candidate, Some(id('c')))] }),
        ("not landed, the read-back failed", false, None, IntentClose::Failed { refs: vec![] }),
    ];
    for (name, landed, seen, want) in rows {
        assert_eq!(push_close(&refs, landed, seen), want, "{name}");
    }
}
