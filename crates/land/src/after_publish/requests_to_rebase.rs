use wuji_types::{Oid, OpenRequest};

pub(crate) fn requests_to_rebase(requests: &[OpenRequest], tip: &Oid) -> Vec<OpenRequest> {
    requests.iter().filter(|request| request.base != *tip).cloned().collect()
}
