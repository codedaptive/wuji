// codechi:test zut
use crate::named_parts::named_parts;
use std::path::PathBuf;

#[test]
fn named_parts_cases() {
    #[cfg(unix)]
    use std::os::unix::ffi::OsStringExt;

    for (paths, expected) in [
        (
            vec![PathBuf::from("a/X/f"), PathBuf::from("b")],
            Some(vec![vec!["a".into(), "X".into(), "f".into()], vec!["b".into()]]),
        ),
        (vec![PathBuf::from("ok"), PathBuf::new()], None),
        (vec![PathBuf::from("./f")], None),
        (vec![PathBuf::from("a/../f")], None),
        (vec![PathBuf::from("/f")], None),
        (vec![PathBuf::from("a/é")], Some(vec![vec!["a".into(), "é".into()]])),
        #[cfg(unix)]
        (vec![PathBuf::from(std::ffi::OsString::from_vec(vec![0xff]))], None),
        #[cfg(windows)]
        (vec![PathBuf::from("C:f")], None),
    ] {
        assert_eq!(named_parts(&paths), expected, "{paths:?}");
    }
}
