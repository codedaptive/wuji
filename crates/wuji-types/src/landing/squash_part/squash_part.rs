#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashPart {
    Fix { request: String },
    Without { requests: Vec<String> },
}
