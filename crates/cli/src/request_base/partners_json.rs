//! partners_json: a request folder's partners as JSON objects, for the `partners` member of a report.

use folders::RequestPartner;
use wuji_types::write_json_string;

/// One encoded object per partner, in the order given, for `OutValue::Raw`: `{"zone":..,"tip":".."}` with the
/// tip's full hex, and `"request":..` between them for a request partner; no partners gives an empty Vec.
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
