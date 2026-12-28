use wuji_types::{LandRefs, Oid};

use crate::landing::remote_stand_refusal;
use verbs::report::Report;

pub(crate) fn hotfix_remote_stand_report(
    refs: &LandRefs,
    hotfix: &Oid,
    found: Option<&Oid>,
    expected: &Oid,
    diverged: bool,
) -> Report {
    let next = if diverged {
        format!(
            "decide which line stands (Wuji moves origin only forward), then ccwuji publish-hotfix {hotfix} \
             --actor <name>"
        )
    } else {
        format!(
            "ccwuji publish-hotfix {hotfix} --catch-up --actor <name>, to push the unpushed commits with the fix, \
             once they are meant for the remote"
        )
    };
    remote_stand_refusal("publish-hotfix", refs, found, expected, diverged, "nothing was pushed or moved", &next)
}
