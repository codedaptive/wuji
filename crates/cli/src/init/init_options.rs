//! What `ccwuji init` was asked to do.
//! A bare type; parse_init_args_tests exercises it.

use crate::config::Config;

/// `config` is the config to write, except that its receipts None means --receipts was not given: run_init then
/// keeps the stored list. `replace` is --replace: write it over a config holding other values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InitOptions {
    pub config: Config,
    pub replace: bool,
}
