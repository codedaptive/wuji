use wuji_types::HooksPathSetting;

use super::SharedRemoval;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardRemoved {
    pub removed: Vec<String>,
    pub chain: Option<String>,
    pub hooks_path: Option<HooksPathSetting>,
    pub shared: Option<SharedRemoval>,
}
