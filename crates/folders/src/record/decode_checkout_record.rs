use wuji_types::{CheckoutRecord, Oid, RecordError};

use super::record_fields::record_fields;
use super::record_members::record_members;
use super::record_volume::record_volume;
use super::take_string::take_string;
use super::take_strings::take_strings;
use super::CheckoutRead;

const KEYS: [&str; 7] = ["kind", "branch", "parent", "base", "paths", "actor", "volume"];

pub(crate) fn decode_checkout_record(text: &str) -> Result<CheckoutRead, RecordError> {
    checkout(text).map_err(|reason| RecordError { reason })
}

fn checkout(text: &str) -> Result<CheckoutRead, String> {
    let [kind, branch, parent, base, paths, actor, volume] = record_fields(record_members(text)?, &KEYS)?;
    let kind = take_string(kind, "kind")?;
    if kind != "checkout" {
        return Err(format!("kind {kind:?} is not \"checkout\""));
    }
    let base = take_string(base, "base")?;
    let record = CheckoutRecord {
        branch: take_string(branch, "branch")?,
        parent: take_string(parent, "parent")?,
        base: Oid::parse(&base).map_err(|_| format!("base {base:?} is not a git object id"))?,
        paths: take_strings(paths, "paths")?,
        actor: take_string(actor, "actor")?,
    };
    Ok(CheckoutRead { record, volume: record_volume(volume)? })
}
