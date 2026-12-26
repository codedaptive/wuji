use super::IncomingLayout;
use crate::evidence::evidence_prefix;
use wuji_types::{Oid, PushLease, PushRef, EVIDENCE_PREFIX};

pub(crate) fn incoming_pushes(new: &Oid, evidence: &[(String, Oid)], layout: IncomingLayout) -> Vec<PushRef> {
    let incoming = format!("refs/wuji/incoming/{new}");
    let prefix = match layout {
        IncomingLayout::Named => evidence_prefix(new),
        IncomingLayout::ByCommit => EVIDENCE_PREFIX.into(),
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
