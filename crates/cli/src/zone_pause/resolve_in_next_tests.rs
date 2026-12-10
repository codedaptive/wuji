//! resolve_in_next: the next step naming resolve in a paused zone's folder, with the --actor placeholder resolve
//! requires there (SPEC-cli 01 Output, 03 "In a zone folder").
//! Unit tests: resolve_in_next is pure.

use std::path::Path;

use super::resolve_in_next;

#[test]
fn resolve_in_next_names_the_actor_and_folder() {
    let rows = [(Path::new("/w/zone-a"), "ccwuji resolve --actor <name> in /w/zone-a")];
    for (folder, expected) in rows {
        assert_eq!(resolve_in_next(folder), expected, "{}", folder.display());
    }
}
