use gitio::Git;
use wuji_types::LandRefs;

use super::{after_publish_error_report, squash_published_report};
use verbs::report::Report;

pub(crate) fn refuse_published_squashes(
    git: &Git,
    refs: &LandRefs,
    moves: &[String],
    integration_branch: &str,
) -> Result<(), Report> {
    let mut published = Vec::new();
    for zone in moves {
        if let Some(commit) = land::published_zone_squash(git, refs, zone)
            .map_err(|error| after_publish_error_report(&error, integration_branch))?
        {
            published.push((zone.clone(), commit));
        }
    }
    if !published.is_empty() {
        return Err(squash_published_report(&published));
    }
    Ok(())
}
