use wuji_types::Oid;

use super::RefFacts;

pub(crate) fn pack_line(packs: &[RefFacts], refname: &str, old: &Oid, new: &Oid) -> bool {
    let Some(facts) = packs.iter().find(|f| f.refname == refname) else {
        return false;
    };
    match (old.is_zero(), new.is_zero()) {
        (true, false) => facts.resolved.as_ref() == Some(new),
        (false, true) => facts.packed.as_ref() == Some(old),
        _ => false,
    }
}
