// codechi:test rit
use crate::{json::Value, support::Fixture};
use std::fs;

#[test]
fn dot_path_does_not_bypass_save_refusal() {
    let f = Fixture::new();
    f.write("src/.env", b"secret\n");
    let head = f.head();
    let report = f.report(&["--json", "save", "Save work", "--path", "."], "save", 3, "refused");
    assert_eq!(report.items("refused_paths"), &[Value::Object(vec![
        ("path".into(), Value::Text("src/.env".into())),
        ("why".into(), Value::Text("matches **/.env".into())),
    ])]);
    assert_eq!(report.strings("lines"), &[
        "refused: src/.env (matches **/.env)".to_string(),
        "nothing was committed and the branch did not move; the work is kept in the snapshot ref".to_string(),
    ]);
    assert_eq!(f.head(), head);
    assert_eq!(fs::read(f.request.join("src/.env")).unwrap(), b"secret\n");
}
