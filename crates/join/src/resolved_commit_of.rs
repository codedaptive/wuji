use wuji_api::GitObjects;
use crate::resolved_commit_of_in::resolved_commit_of_in;
use crate::JoinError;
use wuji_types::Oid;

pub fn resolved_commit_of<G: ?Sized + GitObjects>(git: &G, commit: &Oid, replayed_tip: &Oid, resolved_tree: &Oid) -> Result<Oid, JoinError> {
    resolved_commit_of_in(git, commit, replayed_tip, resolved_tree)
}
