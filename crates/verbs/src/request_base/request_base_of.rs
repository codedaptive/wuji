use wuji_types::{Partner, RecordedBase, RequestBase};

pub fn request_base_of(base: &RecordedBase) -> RequestBase {
    RequestBase {
        base: base.base.clone(),
        partners: base
            .partners
            .iter()
            .map(|partner| Partner {
                zone: partner.zone.clone(),
                tip: partner.tip.clone(),
                request: partner.request.clone(),
            })
            .collect(),
    }
}
