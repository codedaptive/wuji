use gitio::Git;
use land::read_squash;
use wuji_api::GitRefs;
use wuji_types::{ChangeId, Oid, Squash};

use super::{pick_squash_ref, squash_error_report, squash_pick_report, SquashName};
use verbs::report::{failure_report, Report};

const SQUASH_PREFIXES: [&str; 2] = ["refs/wuji/squash/", "refs/wuji/request-squash/"];

pub fn resolve_squash(git: &Git, verb: &str, name: &SquashName) -> Result<Squash, Report> {
    match name {
        SquashName::Commit(commit) => read_squash(git, commit).map_err(|error| squash_error_report(verb, &error)),
        SquashName::Change(change) => squash_by_change(git, verb, change),
    }
}

fn squash_refs(git: &Git, verb: &str) -> Result<Vec<(Oid, String)>, Report> {
    let mut refs = Vec::new();
    for prefix in SQUASH_PREFIXES {
        let Ok(listed) = git.list_refs(prefix) else {
            return Err(failure_report(verb, &format!("git could not list the squash refs under {prefix}")));
        };
        refs.extend(listed);
    }
    Ok(refs)
}

fn squash_by_change(git: &Git, verb: &str, change: &ChangeId) -> Result<Squash, Report> {
    let read: Vec<(String, Oid, Option<Squash>)> = squash_refs(git, verb)?
        .into_iter()
        .map(|(commit, refname)| {
            let squash = read_squash(git, &commit).ok();
            (refname, commit, squash)
        })
        .collect();
    let squashes: Vec<(String, Oid, Option<ChangeId>)> = read
        .iter()
        .map(|(refname, commit, squash)| {
            (refname.clone(), commit.clone(), squash.as_ref().map(|squash| squash.change_id.clone()))
        })
        .collect();
    if let Some(refusal) = squash_pick_report(verb, change, &pick_squash_ref(change, &squashes)) {
        return Err(refusal);
    }
    read.into_iter()
        .find_map(|(_, _, squash)| squash.filter(|squash| squash.change_id == *change))
        .ok_or_else(|| failure_report(verb, "the squash carrying the change ID was not among the refs read"))
}
