use super::PlanError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedPathsChecked {
    pub clean: Vec<String>,
    pub refused: Vec<(String, PlanError)>,
}
