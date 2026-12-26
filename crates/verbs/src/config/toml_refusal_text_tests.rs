// codechi:test zut

use std::path::Path;

use super::toml_refusal_text;

#[test]
fn the_text_is_the_path_then_the_reason() {
    let rows = [
        ("/repo/.git/wuji/config.toml", "line 3 is not a table", "/repo/.git/wuji/config.toml: line 3 is not a table"),
        (".git/wuji/config.toml", "merge: no file", ".git/wuji/config.toml: merge: no file"),
    ];
    for (path, reason, expected) in rows {
        assert_eq!(toml_refusal_text(Path::new(path), reason), expected, "{path}");
    }
}
