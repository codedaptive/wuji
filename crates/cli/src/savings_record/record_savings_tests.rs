//! record_savings has no unit test: it reads the environment, the clock, the repository and the user's config file,
//! and writes the savings log. Its decisions are unit-tested where they live: savings_session_tests.rs,
//! tokens_saved_env_tests.rs, savings_line_on_tests.rs, savings_line_shown_tests.rs and savings_log_line_tests.rs.
//! The integration tests in tests/status_need_runs/savings.rs (their fixtures set CODETEAM_SESSION=harness) cover the
//! rest: the line and log on plain and --json status with the repository's common dir as `repo`, the switch off in
//! ~/.config and in $XDG_CONFIG_HOME, an unparsable config not answering, the switch order with a log line written in
//! every case (savings_switch_order_decides_the_plain_line_and_every_answer_is_logged), $XDG_STATE_HOME over
//! ~/.local/state, and no log on a usage error, a save or ccwuji log
//! (savings_usage_refusal_and_act_have_no_metadata_or_log).
