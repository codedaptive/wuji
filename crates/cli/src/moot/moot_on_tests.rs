// codechi:test zut
//! moot_on: CCWUJI_MOOT 1 or 0 decides; any other value or none leaves the config's moot.

use std::ffi::OsStr;

use super::moot_on;

#[test]
fn env_one_or_zero_decides_else_the_config() {
    let configs = [None, Some(false), Some(true)];
    // (CCWUJI_MOOT, answer for config None, Some(false), Some(true))
    let rows: [(Option<&str>, [bool; 3]); 7] = [
        (Some("1"), [true, true, true]),
        (Some("0"), [false, false, false]),
        (None, [false, false, true]),
        (Some(""), [false, false, true]),
        (Some("true"), [false, false, true]),
        (Some(" 1"), [false, false, true]),
        (Some("01"), [false, false, true]),
    ];
    for (env, answers) in rows {
        for (config, answer) in configs.into_iter().zip(answers) {
            assert_eq!(moot_on(config, env.map(OsStr::new)), answer, "env {env:?} config {config:?}");
        }
    }
}
