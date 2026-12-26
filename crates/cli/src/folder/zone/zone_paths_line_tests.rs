// codechi:test zut

use std::path::Path;
use super::zone_paths_line;

#[test]
fn zone_paths_line_describes_the_paths_change() {
    let paths = vec!["a".to_string(), "b".to_string()];
    let rows = [
        ("changed", true, "set the zone folder /w/cli's paths to: a, b"),
        ("unchanged", false, "the zone folder /w/cli already holds zone cli's paths"),
    ];
    for (case, changed, expected) in rows {
        assert_eq!(zone_paths_line("cli", Path::new("/w/cli"), &paths, changed), expected, "{case}");
    }
}
