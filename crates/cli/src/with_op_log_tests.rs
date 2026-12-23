use std::path::Path;

use gitio::Git;

use crate::with_op_log;

#[test]
fn calls_once_and_returns_the_result() {
    let common = Path::new("op-log-test");
    let git = Git::new(common);
    for value in [Ok(0), Ok(42), Err("stopped")] {
        let mut calls = 0;
        let result = with_op_log(&git, common, |_| {
            calls += 1;
            value
        });
        assert_eq!(calls, 1, "{value:?}");
        assert_eq!(result, value);
    }
}
