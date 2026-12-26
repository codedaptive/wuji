// codechi:test zut
use std::fmt::Display;
use std::io::{Error, ErrorKind};
use std::path::Path;

use super::{clone_folder_not_opened, DENIED};

#[test]
fn clone_folder_not_opened_names_the_folder() {
    let error = Error::from(ErrorKind::PermissionDenied);
    let rows: [(&str, &str, &dyn Display, &str); 2] = [
        (
            "a text why, a path with a space",
            "/w/out dir/build",
            &DENIED,
            &format!("could not open /w/out dir/build: {DENIED}; nothing copied"),
        ),
        (
            "an io error why, a nested path",
            "/w/a/b/c",
            &error,
            "could not open /w/a/b/c: permission denied; nothing copied",
        ),
    ];
    for (name, folder, why, want) in rows {
        assert_eq!(clone_folder_not_opened(Path::new(folder), why), want, "{name}");
    }
}
