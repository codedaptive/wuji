// codechi:test zut
use std::fmt::Display;
use std::io::{Error, ErrorKind};

use super::clonefile_refused;

#[test]
fn clonefile_refused_names_why() {
    let text = "Permission denied (os error 13)".to_string();
    let error = Error::from(ErrorKind::PermissionDenied);
    let rows: [(&str, &dyn Display, &str); 2] = [
        ("a text why", &text, "clonefile refused: Permission denied (os error 13)"),
        ("an io error why", &error, "clonefile refused: permission denied"),
    ];
    for (name, why, want) in rows {
        assert_eq!(clonefile_refused(why), want, "{name}");
    }
}
