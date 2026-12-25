// codechi:test zut
use wuji_types::{FolderError, Oid};

use super::checkout_move_refusal_report;

#[test]
fn a_checkouts_refused_move_names_the_checkouts_branch() {
    let oid = |digit: &str| Oid::parse(&digit.repeat(40)).unwrap();
    let rows = [
        (
            FolderError::MoveRefused { path: "/w/a".into(), paths: vec!["the request branch.txt".into()] },
            vec![
                "rebased: work-a moved",
                "the folder could not move; these files stand in the way:",
                "  the request branch.txt",
                "the checkout's branch already stands at the new tip; the next ccwuji join, ccwuji resolve, ccwuji save \
                 or ccwuji undo finishes the move first",
            ],
            "this checkout's folder",
            "move those files out of the way, then ccwuji join",
        ),
        (
            FolderError::BranchElsewhere {
                branch: "refs/heads/work-a".into(),
                at: None,
                old: oid("1"),
                new: oid("2"),
            },
            vec![
                "rebased: work-a moved",
                "branch refs/heads/work-a is at no commit, neither the move's old tip \
                 1111111111111111111111111111111111111111 nor its new tip 2222222222222222222222222222222222222222",
            ],
            "this checkout's folder",
            "put the checkout's branch back where Wuji left it, then ccwuji join",
        ),
        (
            FolderError::NotAFolder { path: "/w/a".into(), reason: "its HEAD names no branch".into() },
            vec!["rebased: work-a moved", "/w/a is not a Wuji folder: its HEAD names no branch"],
            "this checkout",
            "make the checkout again with ccwuji folder new",
        ),
    ];
    for (error, lines, owner, next) in rows {
        let report = checkout_move_refusal_report("resolve", &error, vec!["rebased: work-a moved".to_string()], None);
        assert_eq!(report.verb, "resolve");
        assert_eq!(report.lines, lines, "{error:?}");
        assert_eq!(report.owner.as_deref(), Some(owner), "{error:?}");
        assert_eq!(report.next, next, "{error:?}");
    }
}
