// codechi:test zut
use crate::OplogError;

#[test]
fn ref_format_verdict() {
    for (name, well_formed, expected) in [
        ("refs/a", true, None),
        ("refs/a..b", false, Some("is not a valid ref name (git check-ref-format refused it)")),
    ] {
        match (super::ref_format_verdict(name, well_formed), expected) {
            (Ok(()), None) => (),
            (Err(OplogError::BadMove { refname, reason }), Some(want)) => {
                assert_eq!((refname.as_str(), reason.as_str()), (name, want));
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}
