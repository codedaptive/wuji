//! Which of guard's sub-verbs a `ccwuji guard` line names.
//! A bare type; guard_sub_verb_tests exercises it.

/// `Install`: put guard.json, both guard hooks and, with a chain folder, a hook for each hook in it in place.
/// `Status`: say whether they are, writing nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardSub {
    Install,
    Status,
}
