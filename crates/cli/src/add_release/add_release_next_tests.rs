// codechi:test zut

use super::release_view_fixture::release_view_fixture;
use super::{add_release_next, ReleaseOutcome, ReleaseView};
use verbs::args::ADD_RELEASE_SPEC;

const PINNED: &str = "ccwuji add-release --version 1.3 --from develop=a1a1 --from candidate=b2b2 --policy-at p0p0";

fn with_next(next: Option<&str>) -> ReleaseView {
    ReleaseView { next: next.map(str::to_string), ..release_view_fixture() }
}

fn push_failed_on_origin() -> ReleaseView {
    let mut view = with_next(Some(PINNED));
    view.stores[1].result = Some(ReleaseOutcome::PushFailed);
    let mut backup = view.stores[1].clone();
    backup.store = "backup".to_string();
    view.stores.push(backup);
    view
}

#[test]
fn add_release_next_follows_the_outcome() {
    use ReleaseOutcome::*;
    let rows: Vec<(&str, ReleaseView, ReleaseOutcome, String)> = vec![
        ("opened", with_next(Some(PINNED)), Opened, "ccwuji releases --actor bob".to_string()),
        ("already open", with_next(None), AlreadyOpen, "ccwuji releases --actor bob".to_string()),
        ("dry run", with_next(None), DryRun, "repeat the same command without --dry-run".to_string()),
        ("dry run given a next", with_next(Some(PINNED)), DryRun, PINNED.to_string()),
        (
            "no version",
            with_next(Some(PINNED)),
            NoVersion,
            "ccwuji add-release --version <X.Y> --from <rev> --actor bob".to_string(),
        ),
        ("usage", with_next(Some(PINNED)), Usage, ADD_RELEASE_SPEC.usage.to_string()),
        (
            "push failed on origin",
            push_failed_on_origin(),
            PushFailed,
            format!("check git's line above and what origin holds now, then {PINNED}"),
        ),
        (
            "push failed with no store and no next",
            with_next(None),
            PushFailed,
            "check git's line above and what the remote holds now, then repeat the same command".to_string(),
        ),
        ("pin conflict", with_next(Some(PINNED)), PinConflict, PINNED.to_string()),
        ("kept changing", with_next(None), KeptChanging, "repeat the same command".to_string()),
        ("remote unreachable", with_next(Some(PINNED)), RemoteUnreachable, PINNED.to_string()),
    ];
    for (name, view, worst, expected) in rows {
        assert_eq!(add_release_next(&view, worst), expected, "{name}");
    }
}
