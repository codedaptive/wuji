use wuji_types::{Oid, RefUpdate};

use super::is_wuji_ref;

pub fn wuji_ref_deletes(refs: &[(Oid, String)]) -> Vec<RefUpdate> {
    let mut deletes = Vec::new();
    for (oid, name) in refs.iter().filter(|(_, name)| is_wuji_ref(name)) {
        let Ok(new) = Oid::parse(&"0".repeat(oid.as_str().len())) else {
            unreachable!("zeroes of a validated object id's length are a valid object id");
        };
        deletes.push(RefUpdate { refname: name.clone(), new, old: Some(oid.clone()) });
    }
    deletes.sort_by(|a, b| a.refname.cmp(&b.refname));
    deletes
}
