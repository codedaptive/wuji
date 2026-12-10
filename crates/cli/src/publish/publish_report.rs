//! The report of a `ccwuji publish` that land's publish_with_push_judged_recorded answered as Checked, with `pushed`
//! on every answer (land's: true only when this publish's push intent closed done, so the published commit is on the
//! remote by this publish's push or an earlier one of this landing's).

use std::path::Path;

use gitio::Oid;
use land::{LandRefs, PublishAnswer};

use super::origin_moved_report;
use crate::report::{next_word, ExitCode, OutValue, Report};

const VERB: &str = "publish";

/// `pushed` is land's PublishOutcome's; `push` is false for `ccwuji publish --no-push`. Every answer carries the field
/// pushed (a boolean).
/// `zones` are the published batch's zones in landing order and `resolutions` its members that landed on a resolution
/// (change ID and resolution commit, in landing order), both read before land removed the state (empty when it was
/// already gone).
/// - Published: exit 0 "published", the landing state and the squash refs removed (removed_line), then a line
///   `<change id> was landed on the resolution <commit>` for each resolution; fields origin and resolutions (a list of
///   objects change_id and commit, empty when none). When pushed, its first line says the remote's and the local
///   origin branch are at `origin`; otherwise it names only the local origin branch and says this publish pushed
///   nothing to the remote. Next names `ccwuji after-publish` for each zone (after_publish_next), each zone a fill-in
///   word.
/// - OriginMoved: exit 3 "origin-moved", nothing published; the local origin branch and integration are on `found`,
///   the squash kept, and `folder` (the integration folder moved onto `found`, if any) is named. Push on: someone
///   else moved the remote's origin branch to `found`, owned by whoever pushed it. Push off: someone else moved the
///   local origin branch to `found`, nothing was fetched, owned by whoever moved it. Next lands the squash again onto
///   `found` with `ccwuji land <commit>`, then publishes with the same setting. Fields found, integration (also
///   `found`) and folder (its path, or null).
/// - NothingToPublish: exit 0 "nothing-to-publish", no landing waiting.
pub fn publish_report(
    answer: &PublishAnswer,
    pushed: bool,
    push: bool,
    refs: &LandRefs,
    zones: &[String],
    resolutions: &[(String, Oid)],
    folder: Option<&Path>,
) -> Report {
    let remote = &refs.remote;
    let origin_branch = &refs.origin_branch;
    let pushed_field = ("pushed".to_string(), OutValue::Bool(pushed));
    match answer {
        PublishAnswer::Published { origin } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "published".to_string(),
            lines: [
                if pushed {
                    format!("published {origin}: {remote}'s {origin_branch} and the local {origin_branch} are at it")
                } else {
                    format!(
                        "published {origin}: the local {origin_branch} is at it; this publish pushed nothing to \
                         {remote}"
                    )
                },
                removed_line(zones),
            ]
            .into_iter()
            .chain(resolutions.iter().map(|(id, commit)| format!("{id} was landed on the resolution {commit}")))
            .collect(),
            owner: None,
            next: after_publish_next(zones),
            fields: vec![
                ("origin".to_string(), OutValue::Text(origin.to_string())),
                ("resolutions".to_string(), resolutions_list(resolutions)),
                pushed_field,
            ],
        },
        PublishAnswer::OriginMoved { found } => {
            let mut report = origin_moved_report(found, push, refs, folder);
            report.fields.push(pushed_field);
            report
        }
        PublishAnswer::NothingToPublish => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "nothing-to-publish".to_string(),
            lines: vec!["no landing is waiting to be published".to_string()],
            owner: None,
            next: "nothing to do".to_string(),
            fields: vec![pushed_field],
        },
    }
}

/// Published's second line. A batch of one (or a state already gone) keeps the single-zone wording; a batch of more
/// names its zones.
fn removed_line(zones: &[String]) -> String {
    if zones.len() > 1 {
        format!("the landing state and the squash refs of zones {} are removed", zones.join(", "))
    } else {
        "the landing state and the zone's squash ref are removed".to_string()
    }
}

/// Published's next: `ccwuji after-publish` for each zone in landing order, each zone a fill-in word
/// (report::next_word: one shell word in plain, raw in --json); with no zones read, the general form.
fn after_publish_next(zones: &[String]) -> String {
    if zones.is_empty() {
        return "ccwuji after-publish <zone> --actor <name> for each zone this landing published".to_string();
    }
    zones
        .iter()
        .map(|zone| format!("ccwuji after-publish {} --actor <name>", next_word(zone)))
        .collect::<Vec<_>>()
        .join(", then ")
}

/// Published's resolutions field: one object of change_id and commit for each resolution, in landing order.
fn resolutions_list(resolutions: &[(String, Oid)]) -> OutValue {
    OutValue::List(
        resolutions
            .iter()
            .map(|(change_id, commit)| {
                OutValue::Object(vec![
                    ("change_id".to_string(), OutValue::Text(change_id.clone())),
                    ("commit".to_string(), OutValue::Text(commit.to_string())),
                ])
            })
            .collect(),
    )
}
