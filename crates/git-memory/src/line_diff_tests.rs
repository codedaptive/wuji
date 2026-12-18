// codechi:test zut
use crate::line_diff;

#[test]
fn line_diff() {
    for (case, old, new, removed, added) in [
        ("replace", &b"a\nb\nc"[..], &b"a\nx\nc"[..], &b"b\n"[..], &b"x\n"[..]),
        ("create", b"", b"a\nb", b"", b"a\nb"),
        ("delete", b"a\nb", b"", b"a\nb", b""),
        ("equal", b"a\nb", b"a\nb", b"", b""),
        ("binary", b"\xff\nm\nb", b"\0\nm\nx\n", b"\xff\nb", b"\0\nx\n"),
    ] {
        let (minus, plus) = line_diff::line_diff(old, new);
        assert_eq!((minus.as_slice(), plus.as_slice()), (removed, added), "{case}");
    }
}
