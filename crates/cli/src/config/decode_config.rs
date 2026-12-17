//! The config's JSON text back to the config.

use oplog::{parse_json, JsonError, JsonValue};

use super::{
    decode_evidence, decode_formatter, decode_zones, take_members, take_name, take_number, take_strings, Config, ConfigError,
};

/// The keys of the config, in the order encode_config writes them; the last six may be absent.
const KEYS: [&str; 15] = [
    "origin_branch",
    "integration_branch",
    "remote",
    "zones",
    "root_files",
    "build_dirs",
    "cap_bytes",
    "floor_bytes",
    "formatter",
    "evidence",
    "save_refuse",
    "receipts",
    "moot",
    "merge",
    "join_wait_seconds",
];

/// The config in `text`, the strict inverse of encode_config: one JSON object with its nine required keys and
/// the optional evidence (with its optional hotfix list), save_refuse, receipts, moot, merge and join_wait_seconds, each once,
/// in any order, whitespace allowed around tokens.
/// Every refusal names the key (or byte) and what is wrong; text that stops before the config is complete says so.
pub fn decode_config(text: &str) -> Result<Config, ConfigError> {
    config(text).map_err(|reason| ConfigError { reason })
}

fn config(text: &str) -> Result<Config, String> {
    let value = parse_json(text).map_err(|e| match e {
        JsonError::EndOfInput => "the text ends before the config is complete".to_string(),
        JsonError::Invalid(reason) => reason,
    })?;
    let [origin, integration, remote, zones, root_files, build_dirs, cap, floor, formatter, evidence, save_refuse,
        receipts, moot, merge, wait] = take_members(value, KEYS, "the config")?;
    let (evidence, hotfix) = decode_evidence(evidence)?;
    Ok(Config {
        origin_branch: take_name(origin, "origin_branch")?,
        integration_branch: take_name(integration, "integration_branch")?,
        remote: take_name(remote, "remote")?,
        zones: decode_zones(zones)?,
        root_files: take_strings(root_files, "root_files")?,
        build_dirs: take_strings(build_dirs, "build_dirs")?,
        cap_bytes: take_number(cap, "cap_bytes")?,
        floor_bytes: take_number(floor, "floor_bytes")?,
        formatter: decode_formatter(formatter)?,
        evidence,
        hotfix,
        save_refuse: match save_refuse {
            None => None,
            slot => Some(take_strings(slot, "save_refuse")?),
        },
        receipts: match receipts {
            None => None,
            slot => Some(take_strings(slot, "receipts")?),
        },
        join_wait_seconds: wait.map(|n| take_number(Some(n), "join_wait_seconds")).transpose()?,
        merge: super::decode_merge::decode_merge(merge)?,
        moot: match moot {
            None => None,
            Some(JsonValue::Bool(on)) => Some(on),
            Some(_) => return Err("moot is not a boolean".to_string()),
        },
    })
}
