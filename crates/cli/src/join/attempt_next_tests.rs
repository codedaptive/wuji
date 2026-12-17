// codechi:test zut
//! attempt_next: absorb is run again in the request's folder (as built); join and resolve going on with a join there
//! (SPEC-cli 05 folder refresh, the attempt folder's next) are proved by attempt_refusal_tests.

use super::attempt_next;

#[test]
fn absorb_goes_on_with_absorb() {
    let rows = [("absorb", "keep or drop the attempts, then ccwuji absorb in the request's folder")];
    for (verb, expected) in rows {
        assert_eq!(attempt_next(verb), expected, "verb {verb}");
    }
}
