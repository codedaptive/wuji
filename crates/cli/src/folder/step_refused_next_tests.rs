// codechi:test zut
//! step_refused_next: the next of a teardown step git refused.

use super::step_refused_next;

#[test]
fn a_refused_step_is_moved_out_of_the_way_then_repeated() {
    assert_eq!(step_refused_next(), "move what the step names out of the way, then repeat the same command");
}
