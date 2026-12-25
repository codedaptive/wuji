// codechi:test zut
use std::ptr;

use super::{capacity_result, description, CapacityReply, Owned};

#[test]
fn capacity_result_maps_system_replies() {
    for (row, reply, expected) in [
        (
            "failed",
            CapacityReply::Failed("boom".to_string()),
            Err("boom"),
        ),
        (
            "missing",
            CapacityReply::Missing,
            Err("the system gave no figure"),
        ),
        (
            "not a number",
            CapacityReply::NotNumber,
            Err("the system's figure is not a number"),
        ),
        (
            "out of range",
            CapacityReply::OutOfRange,
            Err("the system's figure does not fit a 64-bit integer"),
        ),
        (
            "negative",
            CapacityReply::Figure(-3),
            Err("the system's figure is negative (-3)"),
        ),
        (
            "large figure",
            CapacityReply::Figure(4_000_000_000_000),
            Ok(4_000_000_000_000),
        ),
    ] {
        assert_eq!(
            capacity_result(reply),
            expected.map_err(String::from),
            "{row}"
        );
    }
}

#[test]
fn description_of_no_error_is_the_fallback_alone() {
    assert_eq!(
        description(&Owned(ptr::null())),
        "the system failed and gave no error"
    );
}
