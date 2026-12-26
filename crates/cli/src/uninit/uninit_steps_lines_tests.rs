// codechi:test zut
use super::{uninit_steps_lines, UninitRemoval};
use wuji_types::SetAsideLeft;

#[test]
fn uninit_steps_lines_cases() {
    for (tail, guard_line, set_aside_left, expected) in [
        ("", None, vec![], vec!["removed the guard's 1 hooks, 2 folders, 0 branches and 3 hidden refs"]),
        (
            "; the state is kept",
            Some("guard kept".into()),
            vec![SetAsideLeft { path: "aside".into(), why: "busy".into() }],
            vec![
                "removed the guard's 1 hooks, 2 folders, 0 branches and 3 hidden refs; the state is kept",
                "guard kept",
                "left files set aside at aside: busy; delete it yourself",
            ],
        ),
    ] {
        let removal = UninitRemoval {
            hooks: vec!["pre-push".into()], folders: vec!["a".into(), "b".into()], branches: vec![],
            refs: vec!["x".into(), "y".into(), "z".into()], guard_line, set_aside_left,
            worktree_config: true, remote: Some("origin".into()),
        };
        assert_eq!(uninit_steps_lines(&removal, tail), expected, "tail: {tail}");
    }
}
