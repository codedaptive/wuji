use crate::evidence::{
    encode_evidence_record, evidence_refname, is_evidence_detail, read_evidence_ref, utc_time_text,
};
use std::path::Path;
use wuji_api::{GitObjects, GitRefs, LogOps};
use wuji_types::{
    is_evidence_name, ApplyOutcome, EvidenceAttachment, EvidenceEntry, EvidenceError, EvidenceFile, EvidenceRecord,
    GitError, Oid, Op, RecordEvidenceAnswer, RefMove,
};

pub fn record_evidence<G: ?Sized + GitObjects + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    name: &str,
    commit: &Oid,
    actor: &str,
    detail: &str,
    file: Option<&EvidenceFile>,
) -> Result<RecordEvidenceAnswer, EvidenceError> {
    if !is_evidence_name(name) {
        return Err(EvidenceError::BadName { name: name.to_string() });
    }
    if !is_evidence_detail(detail) {
        return Err(EvidenceError::BadDetail { detail: detail.to_string() });
    }
    let tree = git.commit_info(commit).map_err(EvidenceError::Git)?.tree;
    let refname = evidence_refname(commit, name);
    let attachment = file.map(|file| git.write_blob(&file.bytes)).transpose().map_err(EvidenceError::Git)?;
    let standing = Standing { git, refname: &refname, commit, tree: &tree, detail, attachment: attachment.as_ref() };
    if let Some(record_commit) = git.read_ref(&refname).map_err(EvidenceError::Git)? {
        return standing.answer(&record_commit);
    }
    let now = log.unix_now();
    let record = EvidenceRecord {
        name: name.to_string(),
        commit: commit.clone(),
        tree: tree.clone(),
        actor: actor.to_string(),
        time: utc_time_text(now),
        detail: detail.to_string(),
        file: file.map(|file| EvidenceAttachment { name: file.name.clone(), size: file.bytes.len() as u64 }),
    };
    let message = format!("evidence {name} for {commit}");
    let record_commit = write_record(git, &record, attachment.as_ref(), &message).map_err(EvidenceError::Git)?;
    let op = Op {
        op_id: log.new_op_id(),
        key: format!("evidence-record:{refname}:{record_commit}"),
        kind: "evidence-record".to_string(),
        actor: actor.to_string(),
        reason: message,
        at: now,
        moves: vec![RefMove { refname: refname.clone(), old: None, new: record_commit }],
    };
    match log.apply(&op).map_err(EvidenceError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(RecordEvidenceAnswer::Recorded { refname }),
        ApplyOutcome::Failed(_) | ApplyOutcome::Repeated(_) => {
            match git.read_ref(&refname).map_err(EvidenceError::Git)? {
                Some(record_commit) => standing.answer(&record_commit),
                None => Err(EvidenceError::Git(GitError::refusal(
                    Vec::new(),
                    format!("{refname} was absent after the op log found it taken; nothing was recorded"),
                ))),
            }
        }
    }
}

fn write_record<G: ?Sized + GitObjects>(
    git: &G,
    record: &EvidenceRecord,
    attachment: Option<&Oid>,
    message: &str,
) -> Result<Oid, GitError> {
    let mut files = vec![("evidence.json".to_string(), git.write_blob(encode_evidence_record(record).as_bytes())?)];
    files.extend(attachment.map(|blob| ("attachment".to_string(), blob.clone())));
    git.commit_tree(&git.tree_of_files(&files)?, &[], message, None, None)
}

struct Standing<'a, G: ?Sized> {
    git: &'a G,
    refname: &'a str,
    commit: &'a Oid,
    tree: &'a Oid,
    detail: &'a str,
    attachment: Option<&'a Oid>,
}

impl<G: ?Sized + GitObjects> Standing<'_, G> {
    fn answer(&self, record_commit: &Oid) -> Result<RecordEvidenceAnswer, EvidenceError> {
        let refname = self.refname.to_string();
        let entry = read_evidence_ref(self.git, self.refname, record_commit, self.commit, Some(self.tree));
        let same = match &entry {
            EvidenceEntry::Record(record) if record.detail == self.detail => {
                let record_tree = self.git.commit_info(record_commit).map_err(EvidenceError::Git)?.tree;
                let standing =
                    self.git.tree_entry(&record_tree, Path::new("attachment")).map_err(EvidenceError::Git)?;
                standing.as_ref() == self.attachment
            }
            _ => false,
        };
        Ok(if same {
            RecordEvidenceAnswer::AlreadyRecorded { refname }
        } else {
            RecordEvidenceAnswer::Differs { refname, standing: entry }
        })
    }
}
