//! NO_RULE_NEXT: the next step when the config has no `evidence` key, shared by land's and publish's NoRule refusal
//! and by `ccwuji evidence list` (SPEC-land 10 "The rule").
//! A bare const; the tests of the reports that use it pin it.

/// Set a rule, or require nothing explicitly (SPEC-land 10's next, word for word).
pub const NO_RULE_NEXT: &str = "set one with ccwuji init --require-land <name> --require-publish <name> --replace, \
                                or --require-none";
