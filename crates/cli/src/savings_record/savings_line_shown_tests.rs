// codechi:test zut
//! savings_line_shown: the run's env over the config, the config over the session, the session on, nothing off.

use super::savings_line_shown;

#[test]
fn savings_line_shown_order() {
    // (env, config, session, shown)
    let rows = [
        (Some(true), Some(false), false, true),
        (Some(false), Some(true), true, false),
        (Some(true), None, false, true),
        (Some(false), None, true, false),
        (None, Some(true), false, true),
        (None, Some(false), true, false),
        (None, None, true, true),
        (None, None, false, false),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter(|(env, config, session, shown)| savings_line_shown(*env, *config, *session) != *shown)
        .collect();
    assert!(failures.is_empty(), "rows that differ: {failures:?}");
}
