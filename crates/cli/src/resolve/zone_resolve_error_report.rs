//! zone_resolve_error_report: the answer of a resolve in a zone folder that land's resolve_zone_replay refused
//! (SPEC-cli 03, "In a zone folder").

use std::path::PathBuf;

use ::join::tree_refusal;
use land::ZoneResolveError;
use wuji_types::{JoinError, JoinRunError};

use super::resolve_refusal_report;
use crate::report::{commit_signing_report, failure_report, next_word, ExitCode, Report};

const VERB: &str = "resolve";
/// The resolve command the reused request reports' nexts name: resolve in a zone folder requires --actor.
const RESOLVE: &str = "ccwuji resolve --actor <name>";

/// Every answer but NothingToResolve and a signing failure is owned by the zone's coordinator. StateStale and NotOurs
/// are exit 3 "refused", land's text, the state file kept: next `remove <state> by hand, then ccwuji after-publish --move
/// <zone> --actor <name>`, and `mend that file by hand, then ccwuji resolve --actor <name>; or remove it, then ccwuji
/// after-publish --move <zone> --actor <name>`, the zone going in through report::next_word (one shell word in
/// plain, raw in --json) and the state path staying raw. NothingToResolve is exit 0 "nothing-to-resolve", next `ccwuji
/// status`. StillMarked, Join, Files, Tree, Git and Op answer as a request's resolve answers what each wraps
/// (resolve_refusal_report over the JoinRunError a request's resolve gives for it: StillMarked, Replay, the error
/// itself, join's tree refusal over `files`, the paused replay's conflicted paths, then Git and OpFailed), given
/// `ccwuji resolve --actor <name>` as the resolve command their nexts name, as resolve in a zone folder requires
/// --actor. Oplog, Write and Unencodable are failure_report with land's text. A Git or a Join's Git that is a signing
/// failure (the continued replay's or the resolved commit's) is commit_signing_report's, owned by whoever holds the
/// signing key.
pub fn zone_resolve_error_report(error: ZoneResolveError, zone: &str, files: &[PathBuf]) -> Report {
    let signing = match &error {
        ZoneResolveError::Git(git) | ZoneResolveError::Join(JoinError::Git(git)) => commit_signing_report(VERB, git, None),
        _ => None,
    };
    if let Some(report) = signing {
        return report;
    }
    let text = error.to_string();
    let refused = |next: String| Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![text.clone()],
        owner: None,
        next,
        fields: Vec::new(),
    };
    let zone = next_word(zone);
    let report = match error {
        ZoneResolveError::StateStale { state, .. } => {
            refused(format!("remove {} by hand, then ccwuji after-publish --move {zone} --actor <name>", state.display()))
        }
        ZoneResolveError::NotOurs { .. } => refused(format!(
            "mend that file by hand, then ccwuji resolve --actor <name>; or remove it, then ccwuji after-publish \
             --move {zone} --actor <name>"
        )),
        ZoneResolveError::NothingToResolve { .. } => {
            return Report {
                verb: VERB.to_string(),
                exit: ExitCode::Done,
                outcome: "nothing-to-resolve".to_string(),
                lines: vec!["no zone replay is paused in this folder; nothing to resolve".to_string()],
                owner: None,
                next: "ccwuji status".to_string(),
                fields: Vec::new(),
            };
        }
        ZoneResolveError::Oplog(_) | ZoneResolveError::Write(_) | ZoneResolveError::Unencodable { .. } => {
            failure_report(VERB, &text)
        }
        ZoneResolveError::StillMarked { files: marked } => {
            resolve_refusal_report(&JoinRunError::StillMarked(marked), None, RESOLVE)
        }
        ZoneResolveError::Join(error) => resolve_refusal_report(&JoinRunError::Replay(error), None, RESOLVE),
        ZoneResolveError::Files(error) => resolve_refusal_report(&error, None, RESOLVE),
        ZoneResolveError::Tree(error) => resolve_refusal_report(&tree_refusal(error, files), None, RESOLVE),
        ZoneResolveError::Git(error) => resolve_refusal_report(&JoinRunError::Git(error), None, RESOLVE),
        ZoneResolveError::Op(record) => resolve_refusal_report(&JoinRunError::OpFailed(record), None, RESOLVE),
    };
    Report { owner: Some("the zone's coordinator".to_string()), ..report }
}
