//! Whether sweep_refs may delete a ref its caller named.

use gitio::Oid;
use oplog::ProtectedRef;

use super::ExtraRef;
use crate::plan::DROPPED_REF_PREFIX;

/// Namespaces Wuji, git and the remotes own; a caller's ref list never reaches into them, except Wuji's dropped refs.
const REFUSED_PREFIXES: [&str; 3] = ["refs/heads/", "refs/wuji/", "refs/remotes/"];

/// Refuse "is under <prefix>" for a name under refs/heads/, refs/wuji/ or refs/remotes/, then "is protected by
/// <by>" for a name in `protected`; both before the ref is looked up, so a bad name is reported even when absent.
/// A name under DROPPED_REF_PREFIX is not refused for its namespace: a dropped ref goes only when its caller names
/// it. Then Skip when `refs` (list_refs' shape) does not hold it, or else Accept its id.
pub fn extra_ref_verdict(refname: &str, refs: &[(Oid, String)], protected: &[ProtectedRef]) -> ExtraRef {
    let refused = REFUSED_PREFIXES.iter().find(|prefix| refname.starts_with(*prefix));
    if let Some(prefix) = refused.filter(|_| !refname.starts_with(DROPPED_REF_PREFIX)) {
        return ExtraRef::Refuse(format!("is under {prefix}"));
    }
    if let Some(guard) = protected.iter().find(|guard| guard.refname == refname) {
        return ExtraRef::Refuse(format!("is protected by {}", guard.by));
    }
    match refs.iter().find(|(_, name)| name == refname) {
        Some((oid, _)) => ExtraRef::Accept(oid.clone()),
        None => ExtraRef::Skip,
    }
}
