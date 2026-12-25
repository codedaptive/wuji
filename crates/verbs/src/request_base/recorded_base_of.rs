use wuji_types::{RecordedBase, RequestBase, RequestPartner};

pub fn recorded_base_of(base: &RequestBase) -> RecordedBase {
    RecordedBase {
        base: base.base.clone(),
        partners: base
            .partners
            .iter()
            .map(|partner| RequestPartner {
                zone: partner.zone.clone(),
                tip: partner.tip.clone(),
                request: partner.request.clone(),
            })
            .collect(),
    }
}
