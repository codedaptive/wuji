// codechi:test zut

use super::link_target_path;
use std::io::ErrorKind;

type Row = (&'static str, &'static [u8], Result<&'static [u8], ErrorKind>);

#[test]
fn link_target_path_turns_the_link_bytes_into_its_path() {
    let rows: [Row; 3] = [
        ("plain name", b"real", Ok(b"real")),
        #[cfg(unix)]
        ("slashes", b"elsewhere/real", Ok(b"elsewhere/real")),
        #[cfg(windows)]
        ("slashes", b"elsewhere/real", Ok(b"elsewhere\\real")),
        #[cfg(unix)]
        ("non-UTF-8", b"\xffx", Ok(b"\xffx")),
        #[cfg(windows)]
        ("non-UTF-8", b"\xffx", Err(ErrorKind::InvalidData)),
    ];
    for (name, target, expected) in rows {
        match expected {
            Ok(bytes) => assert_eq!(
                link_target_path(target).unwrap().as_os_str().as_encoded_bytes(),
                bytes,
                "{name}"
            ),
            Err(kind) => assert_eq!(link_target_path(target).unwrap_err().kind(), kind, "{name}"),
        }
    }
}
