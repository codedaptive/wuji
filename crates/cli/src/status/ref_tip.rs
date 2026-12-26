use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::Oid;

use super::missing_branch_report;
use verbs::report::{failure_report, Holder, Report};

pub fn ref_tip(git: &Git, refname: &str, zone: bool, holder: Holder, verb: &str) -> Result<Oid, Report> {
    git.read_ref(refname)
        .map_err(|_| failure_report(verb, &format!("git could not read {refname}")))?
        .ok_or_else(|| missing_branch_report(verb, refname, zone, holder))
}
