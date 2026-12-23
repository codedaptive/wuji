// codechi:test zut
use super::optional::optional;
use std::io::ErrorKind::{NotFound, PermissionDenied};

#[test]
fn optional_only_maps_not_found_to_none() {
    for (input, expected) in [
        (Ok(7), Ok(Some(7))),
        (Err(NotFound), Ok(None)),
        (Err(PermissionDenied), Err(PermissionDenied)),
    ] {
        assert_eq!(optional(input.map_err(Into::into)).map_err(|e| e.kind()), expected);
    }
}
