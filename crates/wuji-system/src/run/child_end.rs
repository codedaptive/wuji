use wuji_types::ChildEnd;

pub(super) fn child_end(code: Option<i32>, signal: Option<i32>) -> ChildEnd {
    match (code, signal) {
        (Some(code), _) => ChildEnd::Code(code),
        (None, Some(signal)) => ChildEnd::Signal(signal),
        (None, None) => ChildEnd::NoCode,
    }
}
