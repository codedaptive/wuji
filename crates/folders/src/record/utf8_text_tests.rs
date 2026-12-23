// codechi:test zut
use std::io::ErrorKind;

use super::utf8_text;

#[test]
fn utf8_text_cases() {
    for (bytes, expected) in [
        (b"folder".to_vec(), Ok("folder")),
        (Vec::new(), Ok("")),
        ("zone \u{e9}".as_bytes().to_vec(), Ok("zone \u{e9}")),
        (vec![0xff], Err("stream did not contain valid UTF-8")),
        (vec![b'a', 0xc3], Err("stream did not contain valid UTF-8")),
    ] {
        let got = utf8_text(bytes.clone());
        match expected {
            Ok(text) => assert_eq!(got.unwrap(), text, "{bytes:?}"),
            Err(message) => {
                let error = got.unwrap_err();
                assert_eq!(error.kind(), ErrorKind::InvalidData, "{bytes:?}");
                assert_eq!(error.to_string(), message, "{bytes:?}");
            }
        }
    }
}
