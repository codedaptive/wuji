use wuji_types::Oid;

pub enum Step {
    MoveBefore(Oid),
    DeleteAfterRead(Oid),
    ErrorAfter,
    MoveThenError(Oid),
    MoveThenHook(Oid),
    AtomicOnly,
    MoveThenAtomicOnly(Oid),
}
