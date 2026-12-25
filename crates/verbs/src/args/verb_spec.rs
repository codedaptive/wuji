use super::{LockNeed, VerbKind};

#[derive(Debug, PartialEq, Eq)]
pub struct VerbSpec {
    pub name: &'static str,
    pub kind: VerbKind,
    pub lock: LockNeed,
    pub needs_config: bool,
    pub usage: &'static str,
}
