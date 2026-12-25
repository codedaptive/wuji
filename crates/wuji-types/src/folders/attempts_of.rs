use crate::{Oid, Worktree};

use super::{attempt_number, Attempt};

pub fn attempts_of(zone: &str, request: &str, refs: &[(Oid, String)], worktrees: &[Worktree]) -> Vec<Attempt> {
    let prefix = format!("refs/heads/try/{zone}/{request}/");
    let mut attempts: Vec<Attempt> = refs
        .iter()
        .filter_map(|(tip, name)| {
            Some(Attempt {
                k: attempt_number(name.strip_prefix(&prefix)?)?,
                branch: name.clone(),
                tip: tip.clone(),
                folder: worktrees
                    .iter()
                    .find(|w| w.branch.as_deref() == Some(name.as_str()))
                    .map(|w| w.path.clone()),
            })
        })
        .collect();
    attempts.sort_by_key(|a| a.k);
    attempts
}
