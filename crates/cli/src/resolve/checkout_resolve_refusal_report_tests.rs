// codechi:test zut
use verbs::report::ExitCode;
use wuji_types::{JoinRunError, Oid};

use super::checkout_resolve_refusal_report;

#[test]
fn a_checkouts_resolve_refusal_names_the_checkout_and_its_branch() {
    let oid = |digit: &str| Oid::parse(&digit.repeat(40)).unwrap();
    let rows = [
        (
            JoinRunError::StateStale {
                request_ref: "refs/heads/work-a".into(),
                expected: oid("1"),
                actual: Some(oid("2")),
                state: "/r/wuji-join.json".into(),
            },
            ExitCode::Refused,
            "work-a is at 2222222222222222222222222222222222222222, not at 1111111111111111111111111111111111111111 \
             where the paused join left it, so /r/wuji-join.json no longer describes the checkout; the state file was \
             kept and join moved no ref",
            Some("this checkout"),
            "put refs/heads/work-a back at 1111111111111111111111111111111111111111, then ccwuji resolve",
        ),
        (
            JoinRunError::NothingToResolve { state: "/r/wuji-join.json".into() },
            ExitCode::Done,
            "no join is paused in this folder; nothing to resolve",
            None,
            "ccwuji join",
        ),
        (
            JoinRunError::RequestMissing("refs/heads/work-a".into()),
            ExitCode::Refused,
            "work-a does not exist; nothing to join",
            Some("this checkout"),
            "make the checkout again, then ccwuji join",
        ),
    ];
    for (error, exit, line, owner, next) in rows {
        let report = checkout_resolve_refusal_report(&error, "work-a", "main", None, None);
        assert_eq!((report.verb.as_str(), report.exit), ("resolve", exit), "{error:?}");
        assert_eq!(report.lines, [line], "{error:?}");
        assert_eq!(report.owner.as_deref(), owner, "{error:?}");
        assert_eq!(report.next, next, "{error:?}");
    }
}
