// codechi:test zut
use crate::union_tables::union_tables;

#[test]
fn base_order_one_sided_edits_shared_additions_and_multiline_values() {
    let base = b"# checks\n[[job]]\nid='b'\nx=1\n[[job]]\nid='a'\n";
    let ours = b"# checks\n[[job]]\nid='a'\n[[job]]\nid='b'\nx=2\n[[job]]\nid='z'\n[[job]]\nid='y'\n";
    let theirs =
        b"# checks\n[[job]]\nid='b'\nx=1\n[[job]]\nid='a'\nx=3\n[[job]]\nid='y'\n[[job]]\nid='c'\nx='''\n[[job]]\n'''";
    assert_eq!(union_tables("job", base, ours, theirs).unwrap(),
        "# checks\n[[job]]\nid='b'\nx=2\n[[job]]\nid='a'\nx=3\n[[job]]\nid='z'\n[[job]]\nid='y'\n[[job]]\nid='c'\nx='''\n[[job]]\n'''");
}

#[test]
fn comments_before_additions_travel_with_their_tables() {
    let base = "# checks\n[[job]]\nid='base'\n";
    let a = "\n# unit\n[[job]]\nid='a'\n";
    let b = "\n# integration\n[[job]]\nid='b'\n";
    assert_eq!(
        union_tables(
            "job",
            base.as_bytes(),
            format!("{base}{a}").as_bytes(),
            format!("{base}{b}").as_bytes()
        )
        .unwrap(),
        format!("{base}{a}{b}")
    );
}

#[test]
fn divergent_ids_and_unsafe_inputs_remain_conflicts() {
    let ours = b"[[job]]\nid='z'\nx=1\n";
    for base in [b"".as_slice(), b"[[job]]\nid='z'\nx=0\n"] {
        assert!(union_tables("job", base, ours, b"[[job]]\nid='z'\nx=2\n")
            .unwrap_err()
            .contains("\"z\""));
    }
    for bad in [
        b"[[job]]\nx=1".as_slice(),
        b"[[job]]\nid='q'\n[[job]]\nid='q'",
        b"[oops",
        b"# different\n[[job]]\nid='z'",
    ] {
        assert!(union_tables("job", b"", ours, bad).is_err());
    }
}
