// codechi:test zut
use super::intent_close;
use wuji_types::Oid;
use wuji_types::{IntentClose, RefMove};

const A: &str = "refs/wuji-backup/h1/heads/zone/a";
const B: &str = "refs/wuji-backup/h1/heads/req/b";

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

fn mv(refname: &str, new: char) -> RefMove {
    RefMove { refname: refname.to_string(), old: None, new: oid(new) }
}

fn listed(refs: &[(char, &str)]) -> Vec<(Oid, String)> {
    refs.iter().map(|(digit, name)| (oid(*digit), name.to_string())).collect()
}

type Row = (&'static str, Vec<RefMove>, Vec<(Oid, String)>, IntentClose);

#[test]
fn closes_each_leftover_done_when_every_ref_is_at_new_else_failed_naming_the_others() {
    let rows: Vec<Row> = vec![
        ("all at new", vec![mv(A, 'a'), mv(B, 'b')], listed(&[('a', A), ('b', B)]), IntentClose::Done),
        ("a deleted ref absent", vec![mv(A, 'a'), mv(B, '0')], listed(&[('a', A)]), IntentClose::Done),
        (
            "a deleted ref still present",
            vec![mv(A, '0')],
            listed(&[('c', A)]),
            IntentClose::Failed { refs: vec![(A.to_string(), Some(oid('c')))] },
        ),
        (
            "one ref at another value",
            vec![mv(A, 'a'), mv(B, 'b')],
            listed(&[('a', A), ('c', B)]),
            IntentClose::Failed { refs: vec![(B.to_string(), Some(oid('c')))] },
        ),
        (
            "a set ref absent",
            vec![mv(A, 'a')],
            listed(&[]),
            IntentClose::Failed { refs: vec![(A.to_string(), None)] },
        ),
        ("no moves", vec![], listed(&[('c', A)]), IntentClose::Done),
    ];
    for (case, moves, remote, expected) in rows {
        assert_eq!(intent_close(&moves, &remote), expected, "{case}");
    }
}
