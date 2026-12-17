use gitio::{Oid, PushLease, PushRef};

pub(crate) fn incoming_pushes(hotfix: &Oid, evidence: &[(String, Oid)]) -> Vec<PushRef> {
    let incoming = format!("refs/wuji/incoming/{hotfix}");
    let prefix = format!("refs/wuji/evidence/{hotfix}/");
    let mut pushes = vec![PushRef {
        refname: format!("{incoming}/commit"),
        new: Some(hotfix.clone()),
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
