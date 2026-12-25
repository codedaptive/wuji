use wuji_api::GitRefs;
use wuji_types::{op_label, GitError, Oid, RefUpdate};

pub(crate) fn sweep_scratch<G: ?Sized + GitRefs>(
    git: &G,
    op_id: &str,
    fetched: &[(String, Oid)],
) -> Result<(), GitError> {
    let label = op_label(op_id);
    for (refname, id) in fetched {
        let new = Oid::parse(&"0".repeat(id.as_str().len()))?;
        let delete = RefUpdate { refname: refname.clone(), new, old: Some(id.clone()) };
        git.update_refs_labelled(&[delete], Some(&label))?;
    }
    Ok(())
}
