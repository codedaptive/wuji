//! LandWords: the words of `ccwuji land` after its globals, as parse_land_args reads them.
//! A bare type; parse_land_args_tests exercises it.

use wuji_types::Oid;

/// `commit` is the squash commit to land; `resolution` the commit given with `--resolution`, None without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LandWords {
    pub commit: Oid,
    pub resolution: Option<Oid>,
}
