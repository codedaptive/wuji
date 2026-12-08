//! whole_tree_refusal: `.` itself, with any trailing '/'s, is refused naming the whole tree; every other path is
//! left to sparse_paths.

use folders::plan::PlanError;

use super::whole_tree_refusal;

#[test]
fn only_dot_itself_is_refused_as_the_whole_tree() {
    let refused = Some(PlanError { reason: "\".\" is the whole tree; need adds one path inside it".to_string() });
    let rows = [
        (".", refused.clone()),
        ("./", refused.clone()),
        (".//", refused),
        ("src", None),
        ("./src", None),
        ("..", None),
        ("a/.", None),
    ];
    for (raw, expected) in rows {
        assert_eq!(whole_tree_refusal(raw), expected, "{raw:?}");
    }
}
