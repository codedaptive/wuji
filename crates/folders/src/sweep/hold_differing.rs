//! hold_differing: which gone, joined folders a ref sweep tears down and which it holds.
//! No unit test: it runs git; tests/folders/sweeps.rs covers it.

use gitio::{Git, Oid};

use super::{snapshot_of, HeldFolder, Leftover};
use crate::drop_request::gone_snapshot_differs;
use crate::make::FolderError;
use crate::teardown::Teardown;

/// Why a folder whose last snapshot's tree differs from its branch tip's is held.
const SNAPSHOT_DIFFERS: &str = "its last snapshot holds work its branch lacks";

/// For each of `gone` (a branch and the Teardown that would remove its folder), in order, whose branch is among
/// `joined`: compares the tree of its snapshot ref (snapshot_of in `refs`) with its tip's through
/// gone_snapshot_differs. Equal, or no snapshot ref: its Teardown is kept. Different: held, why SNAPSHOT_DIFFERS.
/// A Git error reading either commit: held, why that error's text, and the rest go on. A held folder's leftover is
/// taken out of `joined`, so neither its branch nor its snapshot ref is picked. A gone folder whose branch is not
/// among `joined` is in neither list. Any other error is returned.
pub(crate) fn hold_differing(
    git: &Git,
    refs: &[(Oid, String)],
    gone: Vec<(String, Teardown)>,
    joined: &mut Vec<Leftover>,
) -> Result<(Vec<Teardown>, Vec<HeldFolder>), FolderError> {
    let mut teardowns = Vec::new();
    let mut held = Vec::new();
    for (branch, teardown) in gone {
        let Some(at) = joined.iter().position(|leftover| leftover.branch == branch) else {
            continue;
        };
        let snap = snapshot_of(&branch, refs).map(|(_, oid)| oid);
        let why = match gone_snapshot_differs(git, true, snap.as_ref(), &joined[at].tip) {
            Ok(false) => {
                teardowns.push(teardown);
                continue;
            }
            Ok(true) => SNAPSHOT_DIFFERS.to_string(),
            Err(FolderError::Git(e)) => e.to_string(),
            Err(e) => return Err(e),
        };
        joined.remove(at);
        held.push(HeldFolder { path: teardown.path, why });
    }
    Ok((teardowns, held))
}
