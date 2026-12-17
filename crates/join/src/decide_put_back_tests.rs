// codechi:test rit
//! decide_put_back: one row per entry the store can hold for a key (none, the before, the after, another blob),
//! with before none and before a blob, and a pair whose before and after are the same blob.

use crate::decide_put_back::decide_put_back;
use crate::put_back_step::PutBackStep;
use crate::resolution_pair::ResolutionPair;
use gitio::Oid;

const BEFORE: &str = "1111111111111111111111111111111111111111";
const AFTER: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";

/// One row: its name, the pair's before and after, the entry the store holds now, and the expected step.
type Row = (&'static str, Option<&'static str>, &'static str, Option<&'static str>, PutBackStep);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn decides_each_step_from_the_pair_and_the_entry_now() {
    let rows: [Row; 9] = [
        ("no before, no entry", None, AFTER, None, PutBackStep::Back),
        ("no before, entry holds after", None, AFTER, Some(AFTER), PutBackStep::Remove),
        ("no before, entry holds another", None, AFTER, Some(OTHER), PutBackStep::Kept),
        ("before, entry holds before", Some(BEFORE), AFTER, Some(BEFORE), PutBackStep::Back),
        ("before, entry holds after", Some(BEFORE), AFTER, Some(AFTER), PutBackStep::SetTo(oid(BEFORE))),
        ("before, entry holds another", Some(BEFORE), AFTER, Some(OTHER), PutBackStep::Kept),
        ("before, no entry", Some(BEFORE), AFTER, None, PutBackStep::Kept),
        ("before is after, entry holds it", Some(AFTER), AFTER, Some(AFTER), PutBackStep::Back),
        ("before is after, no entry", Some(AFTER), AFTER, None, PutBackStep::Kept),
    ];
    for (row, before, after, now, expected) in rows {
        let pair = ResolutionPair { key: "b-o-t".to_string(), before: before.map(oid), after: oid(after) };
        assert_eq!(decide_put_back(&pair, now.map(oid).as_ref()), expected, "{row}");
    }
}
