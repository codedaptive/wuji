use wuji_types::Oid;

pub(crate) fn on_first_parent_line(base: &Oid, tip: &Oid, line: &[Oid], oldest_first_parent: Option<&Oid>) -> bool {
    match line.is_empty() {
        true => base == tip,
        false => oldest_first_parent == Some(base),
    }
}
