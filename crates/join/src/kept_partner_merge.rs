use wuji_types::{Oid, ResolvedBase};

pub fn kept_partner_merge(resolved: &ResolvedBase) -> Option<&Oid> {
    (resolved.left_partners.is_empty() && !resolved.base.partners.is_empty())
        .then_some(&resolved.base.base)
}
