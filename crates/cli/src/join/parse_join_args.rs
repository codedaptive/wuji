//! parse_join_args: the partners `ccwuji join --with` names (SPEC-cli 03, ADR 0047). Tested by
//! parse_join_args_tests.rs.

use wuji_types::PartnerName;

use crate::args::partner_names;

/// Each `--with` partner in `rest`, in order (partner_names' forms); no words is no partners. The Err is the reason,
/// naming the word refused: partner_names' refusal, or the first word that is not a `--with`.
pub(crate) fn parse_join_args(rest: &[String]) -> Result<Vec<PartnerName>, String> {
    let (names, others) = partner_names(rest)?;
    match others.first() {
        Some(word) => Err(format!("join takes only --with <zone>|<zone>/<request>, not {word:?}")),
        None => Ok(names),
    }
}
