//! The lines ccwuji help adds about tokens saved.

const LINES: [&str; 9] = [
    "",
    "Tokens saved: an answer that replaces reading git output can open with a \"[ccwuji] tokens saved\" line,",
    "and its --json always carries a \"savings\" object. The number is an upper bound: it counts as if the whole",
    "git output the answer replaces would have been read.",
    "The line is off unless switched on. The first switch that answers decides: CCWUJI_TOKENS_SAVED=1 or 0",
    "for the run; then \"savings_line\": true or false in $XDG_CONFIG_HOME/ccwuji/config.json",
    "(else ~/.config/ccwuji/config.json); then $CODETEAM_SESSION set and not empty, which turns it on.",
    "Every such answer is recorded whatever the switches say, in $XDG_STATE_HOME/ccwuji/savings.jsonl",
    "(else ~/.local/state/ccwuji/savings.jsonl); ccwuji stats --since <when> sums the record.",
];

/// An empty line, then what the "[ccwuji] tokens saved" line and the --json "savings" object are, that the number is
/// an upper bound, that the line is off unless switched on and the three switches in the order they are read
/// (CCWUJI_TOKENS_SAVED, savings_line in the user config file, CODETEAM_SESSION), and that every such answer is
/// recorded in the savings file whatever the switches say, which ccwuji stats --since sums.
pub fn savings_help_lines() -> Vec<String> {
    LINES.iter().map(|line| line.to_string()).collect()
}
