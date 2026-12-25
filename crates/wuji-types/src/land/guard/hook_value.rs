use crate::Oid;

pub enum HookValue {
    Oid(Oid),
    Symbolic,
}
