use crate::backup::{backup_ref, local_ref, PushPlan};
use wuji_types::{Oid, PushLease, PushRef};

pub(crate) fn plan_backup(prefix: &str, local: &[(Oid, String)], remote: &[(Oid, String)]) -> PushPlan {
    let backups: Vec<(String, &Oid, &String)> = remote
        .iter()
        .filter_map(|(oid, name)| local_ref(prefix, name).map(|local_name| (local_name, oid, name)))
        .collect();
    let mut plan = PushPlan { push: Vec::new(), unchanged: Vec::new() };
    for (oid, name) in local {
        let lease = match backups.iter().find(|(local_name, _, _)| local_name == name) {
            None => PushLease::Absent,
            Some((_, backup, _)) if *backup == oid => {
                plan.unchanged.push(name.clone());
                continue;
            }
            Some((_, backup, _)) => PushLease::At((*backup).clone()),
        };
        let refname = backup_ref(prefix, name);
        plan.push.push((name.clone(), PushRef { refname, new: Some(oid.clone()), lease }));
    }
    for (local_name, oid, refname) in backups {
        if local.iter().all(|(_, name)| *name != local_name) {
            let delete = PushRef { refname: refname.clone(), new: None, lease: PushLease::At(oid.clone()) };
            plan.push.push((local_name, delete));
        }
    }
    plan
}
