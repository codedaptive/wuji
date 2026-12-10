//! attempt_next: join and resolve go on with a join in the request's folder (SPEC-cli 05 folder refresh, the
//! attempt folder's next); absorb is run again there (as built).

use super::attempt_next;

#[test]
fn absorb_goes_on_with_absorb_and_every_other_verb_with_join() {
    let rows = [
        ("absorb", "keep or drop the attempts, then ccwuji absorb in the request's folder"),
        ("join", "keep or drop the attempts, then ccwuji join in the request's folder"),
        ("resolve", "keep or drop the attempts, then ccwuji join in the request's folder"),
    ];
    for (verb, expected) in rows {
        assert_eq!(attempt_next(verb), expected, "verb {verb}");
    }
}
