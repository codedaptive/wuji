// codechi:test zut
use crate::patch_lines::patch_lines as frame_patch_lines;

#[test]
fn patch_lines() {
    for (case, old, new, expected) in [
        ("replace", &b"a\nb\nc"[..], &b"a\nx\nc"[..], vec![&b" a\n-b\n+x\n c"[..]]),
        (
            "three each side",
            b"0\n1\n2\n3\na\n4\n5\n6\n7",
            b"0\n1\n2\n3\nx\n4\n5\n6\n7",
            vec![b" 1\n 2\n 3\n-a\n+x\n 4\n 5\n 6\n"],
        ),
        (
            "touching contexts",
            b"a\n1\n2\n3\n4\n5\n6\nb",
            b"x\n1\n2\n3\n4\n5\n6\ny",
            vec![b"-a\n+x\n 1\n 2\n 3\n 4\n 5\n 6\n-b+y"],
        ),
        (
            "separate contexts",
            b"a\n1\n2\n3\n4\n5\n6\n7\nb",
            b"x\n1\n2\n3\n4\n5\n6\n7\ny",
            vec![b"-a\n+x\n 1\n 2\n 3\n", b" 5\n 6\n 7\n-b+y"],
        ),
        ("create", b"", b"a\nb", vec![b"+a\n+b"]),
        ("delete", b"a\nb", b"", vec![b"-a\n-b"]),
        ("equal", b"a\nb", b"a\nb", vec![]),
        ("binary", b"\xff\nm\nb", b"\0\nm\nx\n", vec![b"-\xff\n+\0\n m\n-b+x\n"]),
    ] {
        let mut actual = Vec::new();
        for hunk in frame_patch_lines(old, new) {
            let mut text = Vec::new();
            for (tag, line) in hunk {
                text.push(tag);
                text.extend_from_slice(line);
            }
            actual.push(text);
        }
        assert_eq!(actual, expected, "{case}");
    }
}
