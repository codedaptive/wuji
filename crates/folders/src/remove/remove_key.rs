use wuji_types::Oid;

pub(crate) fn remove_key(branch_ref: &str, tip: &Oid) -> String {
    format!("folders:remove:{branch_ref}@{}", tip.as_str())
}
