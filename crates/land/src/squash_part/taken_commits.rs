use crate::squash_part::ZoneCommit;
use wuji_types::{Oid, SquashPart};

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
