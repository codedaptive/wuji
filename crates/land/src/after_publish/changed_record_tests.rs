// codechi:test zut
//! changed_record: the first delete whose expected value is not its record's value now, one row per case.

use super::{changed_record, ZoneRecord};
use wuji_types::Oid;
use wuji_types::RefMove;

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

const R1: &str = "refs/wuji/replayed/c/1111111111111111111111111111111111111111";
const R2: &str = "refs/wuji/replayed/c/2222222222222222222222222222222222222222";

fn delete(refname: &str, old: Option<char>) -> RefMove {
    RefMove { refname: refname.to_string(), old: old.map(oid), new: oid('0') }
}

fn record(refname: &str, commit: char) -> ZoneRecord {
    ZoneRecord { refname: refname.to_string(), commit: oid(commit), behind: false }
}

type Row = (&'static str, Vec<RefMove>, Vec<ZoneRecord>, Option<(&'static str, Option<char>, Option<char>)>);

#[test]
fn the_first_delete_its_record_no_longer_matches() {
    let rows: Vec<Row> = vec![
        ("no deletes", vec![], vec![record(R1, 'a')], None),
        ("every delete matches", vec![delete(R1, Some('a')), delete(R2, Some('b'))], vec![record(R2, 'b'), record(R1, 'a')], None),
        ("a record moved", vec![delete(R1, Some('a'))], vec![record(R1, 'c')], Some((R1, Some('a'), Some('c')))),
        ("a record gone", vec![delete(R1, Some('a'))], vec![], Some((R1, Some('a'), None))),
        ("a delete expecting no record, none there", vec![delete(R1, None)], vec![], None),
        ("a delete expecting no record, one there", vec![delete(R1, None)], vec![record(R1, 'a')], Some((R1, None, Some('a')))),
        (
            "the first changed of two, in delete order",
            vec![delete(R1, Some('a')), delete(R2, Some('b'))],
            vec![record(R2, 'd'), record(R1, 'c')],
            Some((R1, Some('a'), Some('c'))),
        ),
        (
            "a later changed one after a match",
            vec![delete(R1, Some('a')), delete(R2, Some('b'))],
            vec![record(R1, 'a')],
            Some((R2, Some('b'), None)),
        ),
    ];
    for (name, deletes, records, expected) in rows {
        let expected = expected.map(|(refname, old, now)| (refname.to_string(), old.map(oid), now.map(oid)));
        assert_eq!(changed_record(&deletes, &records), expected, "{name}");
    }
}
