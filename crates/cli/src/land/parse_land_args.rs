//! The words of `ccwuji land` after its globals, read into the squash commit it lands and the resolution it may
//! land on.

use gitio::Oid;
use oplog::ChangeId;

use super::LandWords;

/// The first word is the squash's full commit id; then `--resolution <commit>` at most once, its word a full commit
/// id. The Err is the reason: no word, a commit word that is a change ID (named, with would-merge as the way to find
/// its commit, since land takes the reviewed commit only) or any other word that is not a full commit id (named),
/// `--resolution` with no word after it or given twice, a resolution word that is not a full commit id (named), or
/// any other word (named). Oid's and ChangeId's own parse errors are never printed.
pub fn parse_land_args(rest: &[String]) -> Result<LandWords, String> {
    let Some((word, mut words)) = rest.split_first() else {
        return Err("land needs the squash's commit id".to_string());
    };
    let commit = Oid::parse(word).map_err(|_| match ChangeId::parse(word) {
        Ok(_) => format!(
            "{word:?} is a change ID; land takes the squash's commit id only (find it with ccwuji would-merge {word} \
             --actor <name>)"
        ),
        Err(_) => not_a_commit(word),
    });
    let mut resolution = None;
    while let Some((flag, after)) = words.split_first() {
        if flag != "--resolution" {
            return Err(format!("unexpected word {flag:?} after the commit"));
        }
        if resolution.is_some() {
            return Err("--resolution is given twice".to_string());
        }
        let Some((value, after)) = after.split_first() else {
            return Err("--resolution needs the resolution's commit id".to_string());
        };
        resolution = Some(Oid::parse(value).map_err(|_| not_a_commit(value))?);
        words = after;
    }
    Ok(LandWords { commit: commit?, resolution })
}

fn not_a_commit(word: &str) -> String {
    format!("{word:?} is not a full commit id (40 or 64 lowercase hex characters)")
}
