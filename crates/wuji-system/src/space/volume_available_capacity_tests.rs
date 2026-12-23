// codechi:test zut
use std::ptr;

use super::{description, Owned};

#[test]
fn description_of_no_error_is_the_fallback_alone() {
    assert_eq!(description(&Owned(ptr::null())), "the system failed and gave no error");
}
