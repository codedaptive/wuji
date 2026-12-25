// codechi:test zut
use std::path::{Path, PathBuf};

use verbs::report::OutValue;
use wuji_types::Oid;

use super::fresh_replay;

#[test]
fn fresh_replay_names_what_to_put_back_and_remove() {
    let tip = Oid::parse("123456789abcdef0123456789abcdef012345678").unwrap();
    let files = ["src/b.rs", "docs/a.md", "src/b.rs"].map(PathBuf::from);
    let state = Path::new("/g/worktrees/fix-1/wuji-join.json");
    let rows = [
        (
            "the pause read",
            Some((&files[..], state)),
            "ccwuji join",
            "put docs/a.md, src/b.rs back as 123456789abc has them (remove those it lacks), remove \
             /g/worktrees/fix-1/wuji-join.json by hand, then ccwuji join",
            OutValue::Texts(vec!["docs/a.md".to_string(), "src/b.rs".to_string()]),
            OutValue::Text("/g/worktrees/fix-1/wuji-join.json".to_string()),
        ),
        (
            "no pause to read",
            None,
            "repeat the same command",
            "put the files the paused replay wrote back as 123456789abc has them (remove those it lacks), remove its \
             state file by hand, then repeat the same command",
            OutValue::Null,
            OutValue::Null,
        ),
    ];
    for (name, written, then, next, files, state) in rows {
        let value = OutValue::Object(vec![
            ("tip".to_string(), OutValue::Text("123456789abcdef0123456789abcdef012345678".to_string())),
            ("files".to_string(), files),
            ("state".to_string(), state),
        ]);
        let expected = (next.to_string(), ("fresh_replay".to_string(), value));
        assert_eq!(fresh_replay(&tip, written, then), expected, "{name}");
    }
}
