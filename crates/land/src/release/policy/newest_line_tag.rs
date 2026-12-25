use super::tags_newest_first::tags_newest_first;
use super::{LineVersion, ReleasePolicy, VersionSource};
use wuji_api::GitRefs;
use wuji_types::{GitError, Oid};

pub(crate) fn newest_line_tag<G: ?Sized + GitRefs>(
    git: &G, policy: &ReleasePolicy, version: &LineVersion,
) -> Result<Option<Oid>, GitError> {
    let VersionSource::Tags { tag } = &policy.version_source else { return Ok(None) };
    let tags = tags_newest_first(tag, &git.list_refs("refs/tags/")?);
    match tags.iter().find(|(found, _)| found.major == version.major && found.minor == version.minor) {
        Some((_, refname)) => git.rev_parse(refname),
        None => Ok(None),
    }
}
