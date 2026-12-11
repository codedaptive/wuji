//! MootFacts: what the shell knew about a run, for its MOOT record (SPEC-cli 01, "The MOOT-aware mode").
//! A bare type; moot_record_tests exercises it.

use std::path::PathBuf;

/// `repo` is the repository's common git dir and `folder` the top of the folder the verb ran in (None when not
/// known); `zone` and `request` from the folder record, else the verb's arguments; `actor` who the verb acted as;
/// `config_moot` whether the loaded config turns the mode on (None when the shell loaded no config).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MootFacts {
    pub repo: Option<PathBuf>,
    pub folder: Option<PathBuf>,
    pub zone: Option<String>,
    pub request: Option<String>,
    pub actor: String,
    pub config_moot: Option<bool>,
}
