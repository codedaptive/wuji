// codechi:test zut
use std::io::{self, ErrorKind};
use std::path::Path;

#[test]
fn measure_entry_error() {
    let rows = [
        ("permission denied", ErrorKind::PermissionDenied, "denied", "/a/b: denied"),
        ("not found", ErrorKind::NotFound, "missing", "/a/b: missing"),
        ("other", ErrorKind::Other, "custom message", "/a/b: custom message"),
    ];
    let mut failures = Vec::new();
    for (name, kind, message, expected) in rows {
        if std::panic::catch_unwind(|| {
            let error = crate::measure_entry_error(Path::new("/a/b"), io::Error::new(kind, message));
            assert_eq!(error.kind(), kind, "{name}");
            assert_eq!(error.to_string(), expected, "{name}");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
