use wuji_types::{Oid, PushRef};

use super::AfterPush;

pub(crate) fn after_failed_push(refs: &[PushRef], before: &[Option<Oid>], now: &[(Oid, String)]) -> AfterPush {
    let rows: Vec<(&PushRef, Option<&Oid>, Option<&Oid>)> = refs
        .iter()
        .zip(before)
        .map(|(sent, before)| {
            let read = now.iter().find(|(_, name)| *name == sent.refname).map(|(id, _)| id);
            (sent, read, before.as_ref())
        })
        .collect();
    let Some(first_moved) = rows.iter().find(|(_, read, before)| read != before) else {
        return AfterPush::AsBefore;
    };
    if rows.iter().all(|(sent, read, _)| *read == sent.new.as_ref()) {
        return AfterPush::AllSent;
    }
    let (changed, ..) = rows
        .iter()
        .find(|(sent, read, before)| read != before && *read != sent.new.as_ref())
        .unwrap_or(first_moved);
    AfterPush::Changed { refname: changed.refname.clone() }
}
