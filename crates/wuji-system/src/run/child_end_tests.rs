// codechi:test zut
use super::child_end::child_end;
use wuji_types::ChildEnd;

#[test]
fn child_end_distinguishes_code_signal_and_neither() {
    for (code, signal, expected) in [
        (Some(0), None, ChildEnd::Code(0)),
        (Some(7), None, ChildEnd::Code(7)),
        #[cfg(unix)]
        (None, Some(9), ChildEnd::Signal(9)),
        (None, None, ChildEnd::NoCode),
    ] {
        assert_eq!(child_end(code, signal), expected, "{code:?}, {signal:?}");
    }
}
