//! SharedHooksPath: a core.hooksPath set in the system or global config, as guard_status reports it. A declaration
//! only; tests/guard_zit/shared_hooks.rs reaches it through guard_status.

use std::path::PathBuf;

use gitio::ConfigScope;

/// A core.hooksPath whose folder every repository using the config that sets it shares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SharedHooksPath {
    /// The value as written in the config.
    pub value: PathBuf,
    /// The scope of the file that sets it.
    pub scope: ConfigScope,
    /// The file that sets it.
    pub origin: PathBuf,
    /// The hooks folder git resolves the value to.
    pub folder: PathBuf,
}
