//! taken_commits: which of a zone's commits a squash of part of it takes. taken_commits_tests covers it.

use crate::squash_part::{SquashPart, ZoneCommit};
use gitio::Oid;

/// One flag per commit of `commits`, in order. Without: a commit is taken unless its request is among `requests`;
/// the first of `requests` that no commit carries is Err with its name. Fix: every commit at or behind `held` (the
/// zone commit standing for the squash's source; none when `held` is not among `commits`), and every commit whose
/// request is the fix's; a fix request no commit carries is Err with its name.
pub(crate) fn taken_commits(commits: &[ZoneCommit], part: &SquashPart, held: Option<&Oid>) -> Result<Vec<bool>, String> {
    let carried = |name: &String| commits.iter().any(|c| c.request.as_ref() == Some(name));
    match part {
        SquashPart::Without { requests } => match requests.iter().find(|name| !carried(name)) {
            Some(missing) => Err(missing.clone()),
            None => Ok(commits.iter().map(|c| !c.request.as_ref().is_some_and(|r| requests.contains(r))).collect()),
        },
        SquashPart::Fix { request } if !carried(request) => Err(request.clone()),
        SquashPart::Fix { request } => {
            let behind = held.and_then(|held| commits.iter().position(|c| &c.commit == held));
            Ok(commits
                .iter()
                .enumerate()
                .map(|(i, c)| behind.is_some_and(|at| i <= at) || c.request.as_ref() == Some(request))
                .collect())
        }
    }
}
