//! read_guard_config: the branches the guard protects, as guard.json names them. It runs git and reads a file, so
//! it has no unit test. tests/land_rit/guard_codec.rs reads present files and reaches these BadConfig refusals,
//! each naming the path, and no others: a missing, repeated or unknown key; a key that is not a string; no ':' after
//! a key; a value that is not a string, has no closing quote or holds a raw control char; no ',' or '}' after a
//! member; text after the object. tests/land_rit/guard_installation.rs checks a missing guard.json giving Ok(None)
//! and a config with a missing key refused; tests/guard_zit/chain.rs reads the branches of a config with a chain.

use gitio::Git;

use super::read_guard_file::read_guard_file;
use super::GuardError;
use crate::LandRefs;

/// read_guard_file's branches: None when the guard is not installed; BadConfig naming the file when its text is not
/// UTF-8 or not a guard config. `ccwuji guard-hook` reads this before guard_decide.
pub fn read_guard_config(git: &Git) -> Result<Option<LandRefs>, GuardError> {
    Ok(read_guard_file(git)?.map(|(refs, _)| refs))
}
