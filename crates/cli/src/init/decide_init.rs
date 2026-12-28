use super::InitDecision;
use verbs::config::Config;

pub fn decide_init(existing: Option<&Config>, wanted: &Config, replace: bool) -> InitDecision {
    let Some(old) = existing else {
        return InitDecision::Write;
    };
    let keys = [
        ("origin_branch", old.origin_branch.is_some() && old.origin_branch != wanted.origin_branch),
        (
            "integration_branch",
            old.integration_branch.is_some() && old.integration_branch != wanted.integration_branch,
        ),
        ("remote", old.remote.is_some() && old.remote != wanted.remote),
        ("zones", old.zones != wanted.zones),
        ("root_files", old.root_files != wanted.root_files),
        ("build_dirs", old.build_dirs != wanted.build_dirs),
        ("cap_bytes", old.cap_bytes != wanted.cap_bytes),
        ("floor_bytes", old.floor_bytes != wanted.floor_bytes),
        ("formatter", old.formatter != wanted.formatter),
        ("save_refuse", old.save_refuse != wanted.save_refuse),
        ("receipts", old.receipts != wanted.receipts),
        ("merge", old.merge != wanted.merge),
        ("join_wait_seconds", old.join_wait_seconds != wanted.join_wait_seconds),
        ("moot", old.moot.unwrap_or(false) != wanted.moot.unwrap_or(false)),
        ("checkpoint_remote", old.checkpoint_remote.is_some() && old.checkpoint_remote != wanted.checkpoint_remote),
    ]
    .into_iter()
    .filter(|(_, differs)| *differs)
    .map(|(key, _)| key.to_string())
    .collect::<Vec<_>>();
    let optional_changed = old.origin_branch != wanted.origin_branch
        || old.integration_branch != wanted.integration_branch
        || old.remote != wanted.remote
        || old.checkpoint_remote != wanted.checkpoint_remote
        || old.moot != wanted.moot;
    match (keys.is_empty(), replace) {
        (true, _) if optional_changed => InitDecision::Write,
        (true, _) => InitDecision::AlreadyDone,
        (false, true) => InitDecision::Replace { keys },
        (false, false) => InitDecision::Refused { keys },
    }
}
