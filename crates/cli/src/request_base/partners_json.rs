use wuji_types::{write_json_string, RequestPartner};

pub(crate) fn partners_json(partners: &[RequestPartner]) -> Vec<String> {
    partners
        .iter()
        .map(|partner| {
            let mut out = String::from("{\"zone\":");
            write_json_string(&mut out, &partner.zone);
            if let Some(request) = &partner.request {
                out.push_str(",\"request\":");
                write_json_string(&mut out, request);
            }
            out.push_str(",\"tip\":\"");
            out.push_str(partner.tip.as_str());
            out.push_str("\"}");
            out
        })
        .collect()
}
