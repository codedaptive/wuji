//! Every path of a need list sorted into the clean and the refused, as check_need_paths returns it.
//! A bare type; check_need_paths_tests exercises it through check_need_paths.

use crate::plan::PlanError;

/// `clean` holds the cleaned paths, each once, in the order first given. `refused` holds each refused path as
/// given, once, with need_path's reason, in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedPathsChecked {
    pub clean: Vec<String>,
    pub refused: Vec<(String, PlanError)>,
}
