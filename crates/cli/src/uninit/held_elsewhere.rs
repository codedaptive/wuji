use gitio::{Git, GitError, Oid};

pub fn held_elsewhere(git: &Git, tip: &Oid, keepers: &[Oid]) -> Result<bool, GitError> {
    for keeper in keepers {
        if tip == keeper || git.is_ancestor(tip, keeper)? {
            return Ok(true);
        }
    }
    Ok(false)
}
