use std::path::Path;

use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::Oid;

use super::missing_branch_report;
use verbs::report::{own_git_failure, Holder, Report};

pub fn ref_tip(
    git: &Git,
    refname: &str,
    zone: bool,
    holder: Holder,
    verb: &str,
    own: Option<&Path>,
) -> Result<Oid, Report> {
    git.read_ref(refname)
        .map_err(|error| own_git_failure(verb, &error, own, &format!("git could not read {refname}")))?
        .ok_or_else(|| missing_branch_report(verb, refname, zone, holder))
}
