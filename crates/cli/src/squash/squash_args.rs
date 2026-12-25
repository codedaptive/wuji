use wuji_types::SquashPart;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquashArgs {
    pub zone: String,
    pub message: Option<String>,
    pub part: Option<SquashPart>,
    pub only: Option<String>,
}
