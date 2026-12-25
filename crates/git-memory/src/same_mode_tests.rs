// codechi:test zut
use wuji_types::TreeEntryKind::{ExecutableFile, File, Link};

#[test]
fn same_mode() {
    for (walked, kind, expected) in [
        (None, Link, true),
        (Some(File), Link, false),
        (Some(ExecutableFile), File, false),
        (Some(File), File, true),
        (Some(Link), File, false),
    ] {
        assert_eq!(crate::same_mode::same_mode(walked, kind), expected, "{walked:?} {kind:?}");
    }
}
