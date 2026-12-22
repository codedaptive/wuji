// codechi:test zut
//! PUBLISH_AGAIN: SPEC-cli 06's plain publish as the next step, with the --actor publish requires.

use super::PUBLISH_AGAIN;

#[test]
fn publish_again_is_a_plain_publish_with_its_actor() {
    assert_eq!(PUBLISH_AGAIN, "ccwuji publish --actor <name>");
}
