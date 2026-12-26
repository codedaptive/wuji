use wuji_types::{landing_name, Oid, RequestPartner};

pub fn partner_moved(partners: &[RequestPartner], current: &[Option<Oid>]) -> Vec<String> {
    partners
        .iter()
        .zip(current)
        .filter(|(partner, tip)| tip.as_ref() != Some(&partner.tip))
        .map(|(partner, _)| landing_name(&partner.zone, partner.request.as_deref()))
        .collect()
}
