//! partner_moved: which partners moved since a request folder's base was made.

use folders::RequestPartner;
use wuji_types::Oid;

/// The partners, in the order of `partners`, whose current side (`current[i]` is the tip read for `partners[i]` as
/// join reads its side; None when its zone ref is gone) differs from the recorded tip: a zone partner named
/// `<zone>`, a request partner `<zone>/<request>`.
pub fn partner_moved(partners: &[RequestPartner], current: &[Option<Oid>]) -> Vec<String> {
    partners
        .iter()
        .zip(current)
        .filter(|(partner, tip)| tip.as_ref() != Some(&partner.tip))
        .map(|(partner, _)| match &partner.request {
            Some(request) => format!("{}/{request}", partner.zone),
            None => partner.zone.clone(),
        })
        .collect()
}
