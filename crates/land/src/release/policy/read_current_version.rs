use super::tags_newest_first::tags_newest_first;
use super::version_in_toml::version_in_toml;
use super::{FullVersion, ReleasePolicy, VersionSource};
use std::path::Path;
use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::{GitError, Oid};

pub(crate) fn read_current_version<G: ?Sized + GitRefs + GitHistory + GitObjects>(
    git: &G, policy: &ReleasePolicy, base_id: &Oid,
) -> Result<Option<FullVersion>, GitError> {
    match &policy.version_source {
        VersionSource::Tags { tag } => {
            for (version, refname) in tags_newest_first(tag, &git.list_refs("refs/tags/")?) {
                let Some(id) = git.rev_parse(&refname)? else { continue };
                if id == *base_id || git.is_ancestor(&id, base_id)? {
                    return Ok(Some(version));
                }
            }
            Ok(None)
        }
        VersionSource::File { path, key } => {
            let tree = git.tree_of(base_id)?;
            let Some(blob) = git.tree_entry(&tree, Path::new(path))? else { return Ok(None) };
            let bytes = git.object_bytes(&[blob])?.concat();
            Ok(std::str::from_utf8(&bytes).ok().and_then(|text| version_in_toml(text, key)))
        }
    }
}
