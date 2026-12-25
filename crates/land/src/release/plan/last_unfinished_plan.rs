use std::collections::HashSet;

use wuji_types::{Oid, ValuedLog, ValuedRecord};

use super::UnfinishedPlan;
use crate::release::policy::LineVersion;

pub(crate) fn last_unfinished_plan(log: &ValuedLog, version: &LineVersion) -> Option<UnfinishedPlan> {
    let records: Vec<&ValuedRecord> = log.records.iter().filter(|r| r.record.kind == "add-release").collect();
    let version = format!("{}.{}", version.major, version.minor);
    let plans: HashSet<&str> = records
        .iter()
        .filter(|r| has(r, "release.step", "write") && has(r, "release.version", &version))
        .map(|r| r.record.op_id.as_str())
        .collect();
    let op_id = &records.iter().rev().find(|r| plans.contains(r.record.op_id.as_str()))?.record.op_id;
    let run: Vec<&ValuedRecord> = records.iter().copied().filter(|r| r.record.op_id == *op_id).collect();
    let ended = run.iter().any(|r| {
        has(r, "release.step", "end") && (has(r, "release.ending", "opened") || has(r, "release.ending", "already-open"))
    });
    if ended || records.iter().any(|r| has(r, "release.finishes", op_id)) {
        return None;
    }
    let write = run.iter().find(|r| has(r, "release.step", "write"))?;
    let policy = values(write, "release.policy").next()?;
    let starts = values(write, "release.start")
        .map(|start| start.rsplit_once('=').and_then(|(role, id)| Some((role.to_string(), Oid::parse(id).ok()?))))
        .collect::<Option<Vec<(String, Oid)>>>()?;
    Some(UnfinishedPlan {
        op_id: op_id.clone(),
        at: run.first()?.record.at,
        policy_commit: Oid::parse(policy).ok()?,
        remotes: values(write, "release.remote").map(str::to_string).collect(),
        starts,
    })
}

fn has(record: &ValuedRecord, key: &str, value: &str) -> bool {
    values(record, key).any(|v| v == value)
}

fn values<'a>(record: &'a ValuedRecord, key: &'a str) -> impl Iterator<Item = &'a str> {
    record.values.iter().filter(move |(k, _)| k == key).map(|(_, v)| v.as_str())
}
