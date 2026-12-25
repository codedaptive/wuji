#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbKind {
    Agent,
    Harness,
    Hook,
    ReadOnly,
    Setup,
}
