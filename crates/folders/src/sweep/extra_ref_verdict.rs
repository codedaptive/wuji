use wuji_types::{Oid, ProtectedRef};

use super::ExtraRef;
use crate::plan::{DROPPED_REF_PREFIX, KEPT_REF_PREFIX};

const REFUSED_PREFIXES: [&str; 3] = ["refs/heads/", "refs/wuji/", "refs/remotes/"];
const NAMED_PREFIXES: [&str; 2] = [DROPPED_REF_PREFIX, KEPT_REF_PREFIX];

pub fn extra_ref_verdict(refname: &str, refs: &[(Oid, String)], protected: &[ProtectedRef]) -> ExtraRef {
    let refused = REFUSED_PREFIXES.iter().find(|prefix| refname.starts_with(*prefix));
    if let Some(prefix) = refused.filter(|_| !NAMED_PREFIXES.iter().any(|prefix| refname.starts_with(prefix))) {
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
