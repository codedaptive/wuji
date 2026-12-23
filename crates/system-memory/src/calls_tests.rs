// codechi:test zut
use crate::Memory;
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
use crate::{Method, RunCall};

#[test]
fn calls_include_failures_in_order() {
    let m = Memory::new();
    m.fail_once(Method::Run, std::io::Error::other("failed"));
    for name in ["/p", "/q"] {
        m.run(Path::new(name), &["arg".into()], Path::new("/d"), Duration::ZERO).unwrap_err();
    }
    assert_eq!(m.calls(), [
        RunCall { program: "/p".into(), argv: vec!["arg".into()], folder: "/d".into(), limit: Duration::ZERO },
        RunCall { program: "/q".into(), argv: vec!["arg".into()], folder: "/d".into(), limit: Duration::ZERO },
    ]);
}
