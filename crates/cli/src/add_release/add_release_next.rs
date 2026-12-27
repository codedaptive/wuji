use super::{ReleaseOutcome, ReleaseView};
use verbs::args::ADD_RELEASE_SPEC;

pub(crate) fn add_release_next(view: &ReleaseView, worst: ReleaseOutcome) -> String {
    let given = |otherwise: &str| view.next.clone().unwrap_or_else(|| otherwise.to_string());
    match worst {
        ReleaseOutcome::Opened | ReleaseOutcome::AlreadyOpen => format!("ccwuji releases --actor {}", view.actor),
        ReleaseOutcome::DryRun => given("repeat the same command without --dry-run"),
        ReleaseOutcome::NoVersion => {
            format!("ccwuji add-release --version <X.Y> --from <rev> --actor {}", view.actor)
        }
        ReleaseOutcome::Usage => ADD_RELEASE_SPEC.usage.to_string(),
        ReleaseOutcome::PushFailed => {
            let failed = view.stores.iter().find(|store| store.result == Some(ReleaseOutcome::PushFailed));
            let store = failed.map_or("the remote", |store| store.store.as_str());
            format!("check git's line above and what {store} holds now, then {}", given("repeat the same command"))
        }
        _ => given("repeat the same command"),
    }
}
