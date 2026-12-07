//! NO_RULE_SET: the line when the config has no `evidence` key, shared by land's and publish's NoRule refusal and by
//! `ccwuji evidence list` (SPEC-land 10 "The rule").
//! A bare const; the tests of the reports that use it pin it.

/// The config has no evidence rule; a missing key never means "none".
pub const NO_RULE_SET: &str = "no evidence rule is set";
