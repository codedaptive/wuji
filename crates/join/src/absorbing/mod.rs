//! absorbing: absorb, which folds a request folder's unsaved fixes into the request's own commits that last touched
//! those lines (SPEC-join WO-join-10). The bridge: declares the module's files and re-exports its public symbols.

mod lines;

mod absorb;
mod absorb_answer;
mod absorb_check;
mod absorb_op;
mod absorb_plan;
mod absorb_rewrite;
mod fold;
mod folded_tree;
mod homed_hunk;
mod hunk_home;
mod hunk_place;
mod kind_why;
mod left;
mod mismatch_answer;
mod own_commits;
mod own_selection;
mod path_text;
mod plan;
mod rewrite_round;
mod text_why;

pub use absorb::absorb;
pub use absorb_answer::AbsorbAnswer;
pub use fold::Fold;
pub use left::Left;

pub(crate) use absorb_check::absorb_check;
pub(crate) use absorb_op::absorb_op;
pub(crate) use absorb_plan::absorb_plan;
pub(crate) use absorb_rewrite::absorb_rewrite;
pub(crate) use folded_tree::folded_tree;
pub(crate) use homed_hunk::HomedHunk;
pub(crate) use hunk_home::hunk_home;
pub(crate) use hunk_place::HunkPlace;
pub(crate) use kind_why::kind_why;
pub(crate) use mismatch_answer::mismatch_answer;
pub(crate) use own_commits::own_commits;
pub(crate) use own_selection::OwnSelection;
pub(crate) use path_text::PathText;
pub(crate) use plan::Plan;
pub(crate) use rewrite_round::RewriteRound;
pub(crate) use text_why::text_why;

#[cfg(test)]
#[path = "absorb_tests.rs"]
mod absorb_tests;
#[cfg(test)]
#[path = "absorb_op_tests.rs"]
mod absorb_op_tests;
#[cfg(test)]
#[path = "hunk_home_tests.rs"]
mod hunk_home_tests;
#[cfg(test)]
#[path = "kind_why_tests.rs"]
mod kind_why_tests;
#[cfg(test)]
#[path = "mismatch_answer_tests.rs"]
mod mismatch_answer_tests;
#[cfg(test)]
#[path = "text_why_tests.rs"]
mod text_why_tests;
