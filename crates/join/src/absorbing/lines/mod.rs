mod apply_hunks;
mod line_origins;
mod new_side;

pub(crate) use apply_hunks::apply_hunks;
pub(crate) use line_origins::line_origins;
pub(crate) use new_side::new_side;

#[cfg(test)]
#[path = "apply_hunks_tests.rs"]
mod apply_hunks_tests;
#[cfg(test)]
#[path = "line_origins_tests.rs"]
mod line_origins_tests;
#[cfg(test)]
#[path = "new_side_tests.rs"]
mod new_side_tests;
