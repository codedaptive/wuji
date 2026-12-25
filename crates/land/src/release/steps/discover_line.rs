use wuji_api::{GitHistory, GitObjects};
use wuji_types::{GitError, Oid};

use super::{FoundBranch, FoundCopy, FoundLine};
use crate::release::plan::ReleaseStore;
use crate::release::policy::{render_line_name, LineBranch, LineVersion};

pub(crate) fn discover_line<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    branches: &[LineBranch],
    stores: &[(ReleaseStore, Vec<(Oid, String)>)],
    version: &LineVersion,
) -> Result<FoundLine, GitError> {
    let mut found = Vec::with_capacity(branches.len());
    for branch in branches {
        let name = render_line_name(&branch.name, version);
        let refname = format!("refs/heads/{name}");
        let ids: Vec<Option<Oid>> = stores
            .iter()
            .map(|(_, listed)| listed.iter().find(|(_, listed)| *listed == refname).map(|(id, _)| id.clone()))
            .collect();
        let mut copies = Vec::with_capacity(stores.len());
        for ((store, _), id) in stores.iter().zip(&ids) {
            let holds_record = match (&ids[1], id) {
                (Some(record), Some(id)) => holds(git, record, id)?,
                _ => None,
            };
            copies.push(FoundCopy { store: store.clone(), id: id.clone(), holds_record });
        }
        found.push(FoundBranch { role: branch.role.clone(), branch: name, stores: copies });
    }
    let whole = found.iter().all(|branch| branch.stores[1].id.is_some());
    Ok(FoundLine { version: version.clone(), branches: found, whole })
}

fn holds<G: ?Sized + GitObjects + GitHistory>(git: &G, record: &Oid, id: &Oid) -> Result<Option<bool>, GitError> {
    if record == id {
        return Ok(Some(true));
    }
    if git.commit_info(record).is_err() || git.commit_info(id).is_err() {
        return Ok(None);
    }
    Ok(Some(git.is_ancestor(record, id)?))
}
