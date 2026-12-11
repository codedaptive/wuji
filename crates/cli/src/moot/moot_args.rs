//! moot_args: the arguments mootx01 is started with (SPEC-cli 01, "The MOOT-aware mode").

use super::{moot_kind_word, MootKind};

/// `query write_journal -- --content <record> --tags ccwuji,ccwuji-<kind>...`: the tags one argument, one
/// `ccwuji-<word>` for each kind in order.
pub fn moot_args(record: &str, kinds: &[MootKind]) -> Vec<String> {
    let tags = std::iter::once("ccwuji".to_string())
        .chain(kinds.iter().map(|kind| format!("ccwuji-{}", moot_kind_word(*kind))))
        .collect::<Vec<_>>()
        .join(",");
    ["query", "write_journal", "--", "--content", record, "--tags", &tags].map(str::to_string).to_vec()
}
