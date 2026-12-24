use wuji_types::{parse_json_string, JsonError};

use super::guard_file::GuardFile;
use crate::LandRefs;

const KEYS: [&str; 5] = ["origin_branch", "integration_branch", "remote", "chain", "protected"];

#[derive(Default)]
struct Members {
    strings: [Option<String>; 4],
    protected: Option<Vec<String>>,
}

pub(crate) fn parse_guard_config(text: &str) -> Result<GuardFile, String> {
    let bytes = text.as_bytes();
    let start = skip_ws(bytes, 0);
    if bytes.get(start) != Some(&b'{') {
        return Err("it is not a JSON object".to_string());
    }
    let (values, end) = members(text, skip_ws(bytes, start + 1))?;
    let rest = skip_ws(bytes, end);
    if rest < bytes.len() {
        return Err(format!("text after the object at byte {rest}"));
    }
    let [origin_branch, integration_branch, remote, chain] = values.strings;
    let take = |value: Option<String>, key: &str| value.ok_or_else(|| format!("key \"{key}\" is missing"));
    let refs = LandRefs {
        origin_branch: take(origin_branch, KEYS[0])?,
        integration_branch: take(integration_branch, KEYS[1])?,
        remote: take(remote, KEYS[2])?,
    };
    Ok(GuardFile { refs, chain, protected: values.protected.unwrap_or_default() })
}

fn members(text: &str, mut pos: usize) -> Result<(Members, usize), String> {
    let bytes = text.as_bytes();
    let mut values = Members::default();
    if bytes.get(pos) == Some(&b'}') {
        return Ok((values, pos + 1));
    }
    loop {
        let (key, end) = string_at(text, pos).map_err(|why| format!("a key at byte {pos}: {why}"))?;
        pos = skip_ws(bytes, end);
        if bytes.get(pos) != Some(&b':') {
            return Err(format!("no ':' after key {key:?} at byte {pos}"));
        }
        let end = read_member(&mut values, &key, text, skip_ws(bytes, pos + 1))?;
        pos = skip_ws(bytes, end);
        match bytes.get(pos) {
            Some(b'}') => return Ok((values, pos + 1)),
            Some(b',') => pos = skip_ws(bytes, pos + 1),
            _ => return Err(format!("no ',' or '}}' after a member at byte {pos}")),
        }
    }
}

fn read_member(values: &mut Members, key: &str, text: &str, pos: usize) -> Result<usize, String> {
    let slot = KEYS.iter().position(|k| *k == key).ok_or_else(|| format!("unknown key {key:?}"))?;
    if let Some(value) = values.strings.get_mut(slot) {
        if value.is_some() {
            return Err(format!("key {key:?} appears twice"));
        }
        let (string, end) = string_at(text, pos)
            .map_err(|why| format!("the value of {key:?} is not a string: {why}"))?;
        *value = Some(string);
        return Ok(end);
    }
    if values.protected.is_some() {
        return Err(format!("key {key:?} appears twice"));
    }
    let (names, end) = protected_at(text, pos)?;
    values.protected = Some(names);
    Ok(end)
}

fn protected_at(text: &str, mut pos: usize) -> Result<(Vec<String>, usize), String> {
    let bytes = text.as_bytes();
    if bytes.get(pos) != Some(&b'[') {
        return Err(format!("protected is not an array at byte {pos}"));
    }
    pos = skip_ws(bytes, pos + 1);
    let mut names = Vec::new();
    if bytes.get(pos) == Some(&b']') {
        return Ok((names, pos + 1));
    }
    loop {
        let (name, end) = string_at(text, pos).map_err(|why| format!("invalid protected name: {why}"))?;
        if names.contains(&name) {
            return Err(format!("protected name {name:?} appears twice"));
        }
        names.push(name);
        pos = skip_ws(bytes, end);
        match bytes.get(pos) {
            Some(b']') => return Ok((names, pos + 1)),
            Some(b',') => pos = skip_ws(bytes, pos + 1),
            _ => return Err(format!("no ',' or ']' after a protected name at byte {pos}")),
        }
    }
}

fn string_at(text: &str, pos: usize) -> Result<(String, usize), String> {
    if text.as_bytes().get(pos) != Some(&b'"') {
        return Err(format!("no string at byte {pos}"));
    }
    parse_json_string(text, pos + 1).map_err(|e| match e {
        JsonError::EndOfInput => "the text ends inside a string".to_string(),
        JsonError::Invalid(why) => why,
    })
}

fn skip_ws(bytes: &[u8], pos: usize) -> usize {
    pos + bytes[pos.min(bytes.len())..].iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r')).count()
}
