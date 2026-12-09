//! GuardChainState: what guard_chain_status found. A bare type. tests/guard_zit/chain.rs compares whole values of it
//! from guard_chain_status: chained and installed, a chain file added since, and no chain.

/// The chain guard.json records (None without one), and each chain file named as a git hook with no hook of Wuji's
/// to run it, in githooks(5) order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardChainState {
    pub chain: Option<String>,
    pub unrun: Vec<String>,
}
