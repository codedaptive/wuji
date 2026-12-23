// codechi:test zut
use std::{io, path::Path};

#[test]
fn io_refusal() {
    let error = crate::io_refusal::io_refusal(Path::new("dir/file"))(io::Error::other("write failed"));
    assert_eq!(error.stderr, "dir/file: write failed");
    assert_eq!(error.code, None);
}
