//! Where a dropped request's kept tips live. dropped_ref builds names under it and extra_ref_verdict accepts a name
//! under it, so the namespace is named once here for both.

/// The namespace of dropped requests' kept refs: `refs/wuji/dropped/<zone>/<request>/<op id>/<leaf>`.
pub(crate) const DROPPED_REF_PREFIX: &str = "refs/wuji/dropped/";
