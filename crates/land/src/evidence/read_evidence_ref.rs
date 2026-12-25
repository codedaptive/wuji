use crate::evidence::{decode_evidence_record, evidence_prefix};
use std::path::Path;
use wuji_api::GitObjects;
use wuji_types::{EvidenceEntry, EvidenceRecord, Oid};

pub(crate) fn read_evidence_ref<G: ?Sized + GitObjects>(
    git: &G,
    refname: &str,
    record_commit: &Oid,
    commit: &Oid,
    tree: Option<&Oid>,
) -> EvidenceEntry {
    let name = refname.strip_prefix(&evidence_prefix(commit)).unwrap_or(refname).to_string();
    match read_record(git, record_commit).and_then(|record| bound(record, &name, commit, tree)) {
        Ok(record) => EvidenceEntry::Record(record),
        Err(why) => EvidenceEntry::Unreadable { name, refname: refname.to_string(), why },
    }
}

fn read_record<G: ?Sized + GitObjects>(git: &G, record_commit: &Oid) -> Result<EvidenceRecord, String> {
    let commit_bytes = one_object(git, record_commit, "record commit")?;
    let tree = commit_bytes
        .split(|b| *b == b'\n')
        .next()
        .and_then(|line| line.strip_prefix(b"tree "))
        .and_then(|hex| std::str::from_utf8(hex).ok())
        .and_then(|hex| Oid::parse(hex).ok())
        .ok_or_else(|| format!("the record commit {record_commit} has no tree line"))?;
    let blob = git
        .tree_entry(&tree, Path::new("evidence.json"))
        .map_err(|error| format!("the record tree {tree} cannot be read: {error}"))?
        .ok_or_else(|| format!("the record tree {tree} holds no evidence.json"))?;
    let text = String::from_utf8(one_object(git, &blob, "evidence.json")?)
        .map_err(|_| format!("evidence.json {blob} is not UTF-8"))?;
    decode_evidence_record(&text)
}

fn one_object<G: ?Sized + GitObjects>(git: &G, id: &Oid, what: &str) -> Result<Vec<u8>, String> {
    git.object_bytes(std::slice::from_ref(id))
        .map_err(|error| format!("the {what} {id} cannot be read: {error}"))?
        .pop()
        .ok_or_else(|| format!("git answered nothing for the {what} {id}"))
}

fn bound(record: EvidenceRecord, name: &str, commit: &Oid, tree: Option<&Oid>) -> Result<EvidenceRecord, String> {
    let Some(tree) = tree else {
        return Err(format!("{commit} names no commit in this repository"));
    };
    if record.name != name {
        return Err(format!("the record is named {:?}, not {name:?}", record.name));
    }
    if record.commit != *commit {
        return Err(format!("the record is for commit {}, not {commit}", record.commit));
    }
    if record.tree != *tree {
        return Err(format!("the record names tree {}, but {commit}'s tree is {tree}", record.tree));
    }
    Ok(record)
}
