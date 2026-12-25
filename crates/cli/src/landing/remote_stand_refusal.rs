//! remote_stand_refusal: the report of a remote whose origin branch stands away from the local one, behind it or
//! diverged from it, shared by publish and publish-hotfix (SPEC-cli 06, their RemoteBehind and RemoteDiverged).

use land::LandRefs;
use wuji_types::Oid;

use crate::report::{ExitCode, OutValue, Report};

const OWNER: &str = "whoever publishes this repository";

/// Exit 3 as `verb`, outcome "remote-diverged" when `diverged`, else "remote-behind". Its first line says where the
/// remote's origin branch stands: at `found` and diverged from the local one at `expected`, at `found` and behind it,
/// or absent (`found` None, which only a behind remote can be), the local one holding commits never pushed. `still`
/// is the second line, `next` the next step; owned by whoever publishes the repository, with fields found (null when
/// absent), expected and pushed (false).
pub fn remote_stand_refusal(
    verb: &str,
    refs: &LandRefs,
    found: Option<&Oid>,
    expected: &Oid,
    diverged: bool,
    still: &str,
    next: &str,
) -> Report {
    let remote = &refs.remote;
    let branch = &refs.origin_branch;
    let line = match (found, diverged) {
        (Some(found), true) => {
            format!("{remote}'s {branch} at {found} and the local {branch} at {expected} have each moved apart")
        }
        (Some(found), false) => format!(
            "{remote}'s {branch} at {found} is behind the local {branch} at {expected}, which holds commits never \
             pushed"
        ),
        (None, _) => format!("{remote} has no {branch}; the local {branch} at {expected} holds commits never pushed"),
    };
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: if diverged { "remote-diverged" } else { "remote-behind" }.to_string(),
        lines: vec![line, still.to_string()],
        owner: Some(OWNER.to_string()),
        next: next.to_string(),
        fields: vec![
            ("found".to_string(), found.map_or(OutValue::Null, |found| OutValue::Text(found.to_string()))),
            ("expected".to_string(), OutValue::Text(expected.to_string())),
            ("pushed".to_string(), OutValue::Bool(false)),
        ],
    }
}
