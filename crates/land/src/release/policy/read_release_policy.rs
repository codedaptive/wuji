use super::bad_policy::bad_policy;
use super::decode_release_policy::decode_release_policy;
use super::render_line_name::render_line_name;
use super::{LineVersion, PolicyRefusal, ReleasePolicy};
use crate::squash::LandRefs;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, GitRemote};
use wuji_types::{GitError, Oid};

pub(crate) fn read_release_policy<G: ?Sized + GitObjects + GitRefs + GitRemote>(
    git: &G, commit: &Oid, branch: &str, refs: &LandRefs,
) -> Result<Result<ReleasePolicy, PolicyRefusal>, GitError> {
    let tree = git.tree_of(commit)?;
    let Some(blob) = git.tree_entry(&tree, Path::new(".wuji/release.toml"))? else {
        return Ok(Err(PolicyRefusal::NoPolicy { branch: branch.to_string(), commit: commit.clone() }));
    };
    let Ok(text) = String::from_utf8(git.object_bytes(&[blob])?.concat()) else {
        return Ok(Err(bad_policy("", "is not valid TOML")));
    };
    let policy = match decode_release_policy(&text, refs) {
        Ok(policy) => policy,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let at = LineVersion { major: 1, minor: 2 };
    for (index, branch) in policy.branches.iter().enumerate() {
        if !git.check_ref_format(&format!("refs/heads/{}", render_line_name(&branch.name, &at)))? {
            return Ok(Err(bad_policy(format!("line.branch[{index}].name"), "does not give a valid ref name")));
        }
    }
    for remote in &policy.remotes {
        if !git.remote_push_urls(remote).is_ok_and(|urls| !urls.is_empty()) {
            let rule = format!("names {remote}, a remote this clone does not have");
            return Ok(Err(bad_policy("publish.remotes", rule)));
        }
    }
    Ok(Ok(policy))
}
