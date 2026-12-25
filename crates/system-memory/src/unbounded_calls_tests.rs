// codechi:test zut
use crate::{Memory, UnboundedCall};
use std::path::Path;
use wuji_api::Runner;

#[test]
fn unbounded_calls_keep_order_input_and_failures() {
    let m = Memory::new();
    let folder = Path::new("/dir");
    m.start_detached(Path::new("/start"), &["arg".into()], folder).unwrap();
    let mut expected = vec![UnboundedCall::Detached {
        program: "/start".into(), argv: vec!["arg".into()], folder: "/dir".into(),
    }];
    for input in [None, Some(&[][..]), Some(&[0, 255][..])] {
        m.run_attached(Path::new("/hook"), &["a".into()], folder, input).unwrap_err();
        expected.push(UnboundedCall::Attached {
            program: "/hook".into(), argv: vec!["a".into()], folder: "/dir".into(),
            input: input.map(Vec::from),
        });
        assert_eq!(m.unbounded_calls(), expected, "{input:?}");
    }
}
