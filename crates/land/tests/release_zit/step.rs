use wuji_types::Oid;

pub enum Step {
    MoveBefore(Oid),
    DeleteAfter(Oid),
    ErrorAfter,
    MoveThenError(Oid),
    MoveThenHook(Oid),
    AtomicOnly,
    MoveThenAtomicOnly(Oid),
}
