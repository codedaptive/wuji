use std::path::Path;

use gitio::Git;
use wuji_types::{zone_branch, Oid};

use super::ref_tip;
use verbs::report::{failure_report, Holder, Report};

pub fn read_tips(
    git: &Git,
    branch: &str,
    zone: &str,
    verb: &str,
    own: Option<&Path>,
) -> Result<(String, Oid, Oid), Report> {
    let branch_ref = format!("refs/heads/{branch}");
    let zone_ref = format!(
        "refs/heads/{}",
        zone_branch(zone)
            .map_err(|_| failure_report(verb, &format!("zone {zone} is not a name a branch can carry")))?
    );
    let branch_tip = ref_tip(git, &branch_ref, false, Holder::Request, verb, own)?;
    let zone_tip = ref_tip(git, &zone_ref, true, Holder::Request, verb, own)?;
    Ok((branch_ref, branch_tip, zone_tip))
}
