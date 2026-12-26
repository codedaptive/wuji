use wuji_types::{landing_name, RequestPartner};

pub fn partners_line(partners: &[RequestPartner]) -> String {
    if partners.is_empty() {
        return "partners: none".to_string();
    }
    let listed: Vec<String> = partners
        .iter()
        .map(|partner| format!("{} at {}", landing_name(&partner.zone, partner.request.as_deref()), partner.tip))
        .collect();
    format!("partners: {}", listed.join(", "))
}
