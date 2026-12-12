use super::SharedHooksPath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedRemoval {
    pub setting: SharedHooksPath,
    pub hooks: Vec<String>,
}
