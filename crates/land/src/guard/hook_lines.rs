use wuji_types::Oid;

use super::guarded_push::guarded_push;
use super::hook_line::HookLine;
use super::hook_value::HookValue;
use super::read_line::read_line;
use super::read_value::read_value;
use super::GuardHook;
use crate::LandRefs;

pub(crate) fn hook_lines<'a>(hook: &GuardHook, input: &'a str, refs: &LandRefs) -> Vec<HookLine<'a>> {
    let lines = input.split('\n').filter(|line| !line.is_empty());
    match hook {
        GuardHook::ReferenceTransaction { state } if state == "prepared" => {
            lines.filter_map(transaction_line).collect()
        }
        GuardHook::PrePush { remote, url, push_urls }
            if guarded_push(remote, url, push_urls.as_deref(), &refs.remote) == Some(true) =>
        {
            lines.filter_map(push_line).collect()
        }
        _ => Vec::new(),
    }
}

fn transaction_line(line: &str) -> Option<HookLine<'_>> {
    let [old, new, refname] = read_line(line)?;
    Some(HookLine { refname, old: read_value(old)?, new: read_value(new)? })
}

fn push_line(line: &str) -> Option<HookLine<'_>> {
    let [_, local_oid, remote_ref, remote_oid] = read_line(line)?;
    let new = HookValue::Oid(Oid::parse(local_oid).ok()?);
    Some(HookLine { refname: remote_ref, old: HookValue::Oid(Oid::parse(remote_oid).ok()?), new })
}
