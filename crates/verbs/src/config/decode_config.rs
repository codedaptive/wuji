use wuji_types::{parse_json, JsonError, JsonValue};

use super::{
    decode_evidence, decode_formatter, decode_zones, take_members, take_name, take_name_optional, take_number,
    take_strings, Config, ConfigError,
};
use crate::args::dash_led;

const KEYS: [&str; 16] = [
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
    "checkpoint_remote",
];

pub fn decode_config(text: &str) -> Result<Config, ConfigError> {
    config(text).map_err(|reason| ConfigError { reason })
}

fn config(text: &str) -> Result<Config, String> {
    let value = parse_json(text).map_err(|e| match e {
        JsonError::EndOfInput => "the text ends before the config is complete".to_string(),
        JsonError::Invalid(reason) => reason,
    })?;
    let [origin, integration, remote, zones, root_files, build_dirs, cap, floor, formatter, evidence, save_refuse,
        receipts, moot, merge, wait, checkpoint_remote] = take_members(value, KEYS, "the config")?;
    let (evidence, hotfix) = decode_evidence(evidence)?;
    Ok(Config {
        origin_branch: take_name_optional(origin, "origin_branch")?,
        integration_branch: take_name_optional(integration, "integration_branch")?,
        remote: take_name_optional(remote, "remote")?,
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
        checkpoint_remote: match checkpoint_remote {
            None => None,
            slot => match take_name(slot, "checkpoint_remote")? {
                name if dash_led(&name) => {
                    return Err(format!("checkpoint_remote {name:?} starts with -; it must name a remote"))
                }
                name => Some(name),
            },
        },
        merge: super::decode_merge::decode_merge(merge)?,
        moot: match moot {
            None => None,
            Some(JsonValue::Bool(on)) => Some(on),
            Some(_) => return Err("moot is not a boolean".to_string()),
        },
    })
}
