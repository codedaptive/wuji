//! Teardown: removing folders, present or gone, in one journalled op whose step takes each lock file off and has
//! git remove the worktree (SPEC-folders WO-folders-8 "The teardown's order").

mod apply_teardown;
mod step_why;
mod tear_down_folders;
mod teardown;
mod teardown_for;
mod teardown_values;

#[cfg(test)]
mod step_why_tests;
#[cfg(test)]
mod teardown_values_tests;

pub(crate) use apply_teardown::apply_teardown;
pub(crate) use step_why::step_why;
pub(crate) use tear_down_folders::tear_down_folders;
pub(crate) use teardown::Teardown;
pub(crate) use teardown_for::teardown_for;
pub(crate) use teardown_values::teardown_values;
