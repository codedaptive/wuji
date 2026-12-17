//! partner_names: the partners a line names with `--with`, for `ccwuji folder request` and `ccwuji join`
//! (SPEC-cli 03 and 05, ADR 0047).

use folders::plan::{request_branch, zone_branch};
use join::PartnerName;

/// Each `--with <value>` or `--with=<value>` in `words`, in order, read as `<zone>` or `<zone>/<request>`, and the
/// other words in order. The Err is the reason and names the word refused: a --with with no value, an empty or
/// dashed value, a value with more than one '/', or a zone or request name folders' check rule refuses (an empty
/// side among them).
pub(crate) fn partner_names(words: &[String]) -> Result<(Vec<PartnerName>, Vec<String>), String> {
    read_partners(words, partner_name)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CutPartner {
    pub name: PartnerName,
    pub pin: Option<String>,
}

pub(crate) fn cut_partners(words: &[String]) -> Result<(Vec<CutPartner>, Vec<String>), String> {
    read_partners(words, |word, value| {
        let Some((zone, commit)) = value.split_once('@') else {
            return Ok(CutPartner { name: partner_name(word, value)?, pin: None });
        };
        if !(4..=64).contains(&commit.len()) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("--with {value:?} needs <zone>@<commit> with a hexadecimal commit id"));
        }
        zone_branch(zone).map_err(|e| format!("--with {value:?}: {}", e.reason))?;
        Ok(CutPartner {
            name: PartnerName { zone: zone.into(), request: None },
            pin: Some(commit.to_ascii_lowercase()),
        })
    })
}

fn read_partners<T>(
    words: &[String],
    parse: impl Fn(&str, &str) -> Result<T, String>,
) -> Result<(Vec<T>, Vec<String>), String> {
    let (mut names, mut rest) = (Vec::new(), Vec::new());
    let mut words = words.iter();
    while let Some(word) = words.next() {
        let value = match (word.as_str(), word.strip_prefix("--with=")) {
            ("--with", _) => words.next().map(String::as_str).ok_or("--with needs <zone> or <zone>/<request>")?,
            (_, Some(value)) => value,
            _ => {
                rest.push(word.clone());
                continue;
            }
        };
        names.push(parse(word, value)?);
    }
    Ok((names, rest))
}

/// `value`, given by the word `word`, read as one partner.
fn partner_name(word: &str, value: &str) -> Result<PartnerName, String> {
    if value.is_empty() {
        return Err(format!("{word} needs <zone> or <zone>/<request>"));
    }
    if value.starts_with('-') {
        return Err(format!("--with needs <zone> or <zone>/<request>, not {value:?}"));
    }
    let checked = match value.split('/').collect::<Vec<_>>()[..] {
        [zone] => zone_branch(zone).map(|_| PartnerName { zone: zone.to_string(), request: None }),
        [zone, request] => request_branch(zone, request)
            .map(|_| PartnerName { zone: zone.to_string(), request: Some(request.to_string()) }),
        _ => return Err(format!("--with {value:?} holds more than one '/'")),
    };
    checked.map_err(|refusal| format!("--with {value:?}: {}", refusal.reason))
}
