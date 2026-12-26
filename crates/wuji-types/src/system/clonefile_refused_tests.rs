// codechi:test zut
use std::fmt::Display;
use std::io::{Error, ErrorKind};

use super::{clonefile_refused, DENIED};

#[test]
fn clonefile_refused_names_why() {
    let error = Error::from(ErrorKind::PermissionDenied);
    let rows: [(&str, &dyn Display, &str); 2] = [
        ("a text why", &DENIED, &format!("clonefile refused: {DENIED}")),
        ("an io error why", &error, "clonefile refused: permission denied"),
    ];
    for (name, why, want) in rows {
        assert_eq!(clonefile_refused(why), want, "{name}");
    }
}
