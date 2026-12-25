use wuji_api::{GitRefs, GitRemote};

use super::RemoteFailure;
use crate::release::plan::{LineRead, LineRole, ReleaseStore, StoreRead};

pub(crate) fn read_line<G: ?Sized + GitRefs + GitRemote>(
    git: &G,
    roles: &[LineRole],
    remotes: &[String],
) -> Result<LineRead, RemoteFailure> {
    let refnames: Vec<String> = roles.iter().map(|role| format!("refs/heads/{}", role.branch)).collect();
    let local = refnames
        .iter()
        .map(|refname| git.read_ref(refname))
        .collect::<Result<Vec<_>, _>>()
        .map_err(RemoteFailure::Git)?;
    let mut stores = vec![StoreRead { store: ReleaseStore::Local, ids: local }];
    for remote in remotes {
        let listed = git.ls_remote(remote, &[]).map_err(|error| RemoteFailure::from_read(remote, error))?;
        let ids = refnames
            .iter()
            .map(|refname| listed.iter().find(|(_, name)| name == refname).map(|(id, _)| id.clone()))
            .collect();
        stores.push(StoreRead { store: ReleaseStore::Remote(remote.clone()), ids });
    }
    Ok(LineRead { stores })
}
