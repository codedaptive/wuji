use super::IncomingLayout;
use wuji_types::{Oid, PushLease, PushRef};

pub(crate) fn incoming_pushes(new: &Oid, evidence: &[(String, Oid)], layout: IncomingLayout) -> Vec<PushRef> {
    let incoming = format!("refs/wuji/incoming/{new}");
    let prefix = match layout {
        IncomingLayout::Named => format!("refs/wuji/evidence/{new}/"),
        IncomingLayout::ByCommit => "refs/wuji/evidence/".into(),
    };
    let mut pushes = vec![PushRef {
        refname: format!("{incoming}/commit"),
        new: Some(new.clone()),
        lease: PushLease::Absent,
    }];
    for (refname, id) in evidence {
        if let Some(name) = refname.strip_prefix(&prefix) {
            pushes.push(PushRef {
                refname: format!("{incoming}/evidence/{name}"),
                new: Some(id.clone()),
                lease: PushLease::Absent,
            });
        }
    }
    pushes
}
