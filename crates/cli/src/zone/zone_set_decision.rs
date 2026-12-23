use super::ZoneSetChange;
use crate::config::Config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneSetDecision {
    Unknown,
    BadName,
    Write { config: Box<Config>, change: ZoneSetChange },
    AlreadySet(ZoneSetChange),
}
