use crate::backup::local_ref;
use wuji_types::{Oid, Restored};

pub(crate) fn restore_plan(prefix: &str, remote: &[(Oid, String)], local: &[(Oid, String)]) -> Vec<(String, Restored)> {
    remote
        .iter()
        .filter_map(|(backup, name)| {
            let refname = local_ref(prefix, name)?;
            let restored = match local.iter().find(|(_, here)| *here == refname) {
                None => Restored::Created { refname, oid: backup.clone() },
                Some((here, _)) if here == backup => Restored::Same { refname },
                Some((here, _)) => Restored::Differs { refname, local: here.clone(), backup: backup.clone() },
            };
            Some((name.clone(), restored))
        })
        .collect()
}
