use wuji_types::RequestPartner;

pub fn partners_line(partners: &[RequestPartner]) -> String {
    if partners.is_empty() {
        return "partners: none".to_string();
    }
    let listed: Vec<String> = partners
        .iter()
        .map(|partner| match &partner.request {
            Some(request) => format!("{}/{request} at {}", partner.zone, partner.tip),
            None => format!("{} at {}", partner.zone, partner.tip),
        })
        .collect();
    format!("partners: {}", listed.join(", "))
}
