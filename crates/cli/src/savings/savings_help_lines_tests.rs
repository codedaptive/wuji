// codechi:test zut
//! savings_help_lines: the exact lines ccwuji help adds after its groups.

use super::savings_help_lines;

#[test]
fn the_exact_lines() {
    assert_eq!(
        savings_help_lines(),
        vec![
            "",
            "Tokens saved: an answer that replaces reading git output can open with a \"[ccwuji] tokens saved\" line,",
            "and its --json always carries a \"savings\" object. The number is an upper bound: it counts as if the whole",
            "git output the answer replaces would have been read.",
            "The line is off unless switched on. The first switch that answers decides: CCWUJI_TOKENS_SAVED=1 or 0",
            "for the run; then \"savings_line\": true or false in $XDG_CONFIG_HOME/ccwuji/config.json",
            "(else ~/.config/ccwuji/config.json); then $CODETEAM_SESSION set and not empty, which turns it on.",
            "Every such answer is recorded whatever the switches say, in $XDG_STATE_HOME/ccwuji/savings.jsonl",
            "(else ~/.local/state/ccwuji/savings.jsonl); ccwuji stats --since <when> sums the record.",
        ]
    );
}

#[test]
fn every_line_is_short() {
    for line in savings_help_lines() {
        assert!(line.chars().count() <= 110, "{line}");
    }
}
