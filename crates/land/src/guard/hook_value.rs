use wuji_types::Oid;

pub(crate) enum HookValue {
    Oid(Oid),
    Symbolic,
}
