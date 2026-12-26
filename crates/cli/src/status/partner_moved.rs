use verbs::report::partner_label;
use wuji_types::{Oid, RequestPartner};

pub fn partner_moved(partners: &[RequestPartner], current: &[Option<Oid>]) -> Vec<String> {
    partners
        .iter()
        .zip(current)
        .filter(|(partner, tip)| tip.as_ref() != Some(&partner.tip))
        .map(|(partner, _)| partner_label(&partner.zone, partner.request.as_deref()))
        .collect()
}
