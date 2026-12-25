use crate::evidence::{evidence_prefix, read_evidence_ref};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{EvidenceEntry, GitError, Oid};

pub fn evidence_for<G: ?Sized + GitObjects + GitRefs>(git: &G, commit: &Oid) -> Result<Vec<EvidenceEntry>, GitError> {
    let refs = git.list_refs(&evidence_prefix(commit))?;
    if refs.is_empty() {
        return Ok(Vec::new());
    }
    let tree = match git.rev_parse(commit.as_str())? {
        Some(_) => Some(git.commit_info(commit)?.tree),
        None => None,
    };
    Ok(refs
        .iter()
        .map(|(record_commit, refname)| read_evidence_ref(git, refname, record_commit, commit, tree.as_ref()))
        .collect())
}
