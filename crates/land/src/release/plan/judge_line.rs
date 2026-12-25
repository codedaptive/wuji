use wuji_types::Oid;

use super::{
    judge_copy, CopyVerdict, JudgedCopy, JudgedStore, LineDecision, LineRead, LineRole, PinnedRole, Relation,
    ReleaseStore, Seen, StoreRead,
};

static LOCAL: ReleaseStore = ReleaseStore::Local;

type Relate<'r, E> = dyn FnMut(Seen<'_>, Seen<'_>) -> Result<Relation, E> + 'r;

pub(crate) fn judge_line<E>(
    roles: &[LineRole],
    read: &LineRead,
    starts: &[PinnedRole],
    relate: &mut Relate<'_, E>,
) -> Result<Result<Vec<JudgedStore>, LineDecision>, E> {
    let record = &read.stores[1];
    let pin = pin_conflict(roles, record, starts, relate)?;
    let mut judged = Vec::with_capacity(read.stores.len());
    for store in &read.stores {
        let copies = judge_store(roles, record, store, starts, relate)?;
        judged.push(JudgedStore { store: store.store.clone(), copies });
    }
    if let Some((branch, pinned, found)) = pin {
        return Ok(Err(LineDecision::PinConflict { branch, pinned, found, starts: starts.to_vec(), judged }));
    }
    Ok(match copy_conflict(record, &judged) {
        Some((store, branch, planned, found)) => {
            Err(LineDecision::CopyConflict { store, branch, planned, found, starts: starts.to_vec(), judged })
        }
        None => Ok(judged),
    })
}

fn pin_conflict<E>(
    roles: &[LineRole],
    record: &StoreRead,
    starts: &[PinnedRole],
    relate: &mut Relate<'_, E>,
) -> Result<Option<(String, Oid, Oid)>, E> {
    for ((role, start), held) in roles.iter().zip(starts).zip(&record.ids) {
        let Some(found) = held else { continue };
        let pinned = Seen { id: &start.id, store: &LOCAL, branch: &role.branch };
        let seen = Seen { id: found, store: &record.store, branch: &role.branch };
        if matches!(relation(pinned, seen, relate)?, Relation::Behind | Relation::Diverged) {
            return Ok(Some((role.branch.clone(), start.id.clone(), found.clone())));
        }
    }
    Ok(None)
}

fn copy_conflict(record: &StoreRead, judged: &[JudgedStore]) -> Option<(ReleaseStore, String, Oid, Oid)> {
    judged.iter().find_map(|store| {
        store.copies.iter().zip(&record.ids).find_map(|(copy, held)| match (held, copy.verdict, &copy.found) {
            (None, CopyVerdict::Divergent, Some(found)) => {
                Some((store.store.clone(), copy.branch.clone(), copy.reference.clone(), found.clone()))
            }
            _ => None,
        })
    })
}

fn judge_store<E>(
    roles: &[LineRole],
    record: &StoreRead,
    store: &StoreRead,
    starts: &[PinnedRole],
    relate: &mut Relate<'_, E>,
) -> Result<Vec<JudgedCopy>, E> {
    let mut copies = Vec::with_capacity(roles.len());
    for (i, (role, start)) in roles.iter().zip(starts).enumerate() {
        let held = record.ids[i].as_ref();
        let reference = match held {
            Some(id) => Seen { id, store: &record.store, branch: &role.branch },
            None => Seen { id: &start.id, store: &LOCAL, branch: &role.branch },
        };
        let found = store.ids[i].as_ref();
        let related = match found {
            Some(id) => relation(reference, Seen { id, store: &store.store, branch: &role.branch }, relate)?,
            None => Relation::Unknown,
        };
        copies.push(JudgedCopy {
            role: role.role.clone(),
            branch: role.branch.clone(),
            reference: reference.id.clone(),
            found: found.cloned(),
            verdict: judge_copy(found, related, held.is_some()).unwrap_or(CopyVerdict::Divergent),
        });
    }
    Ok(copies)
}

fn relation<E>(reference: Seen<'_>, found: Seen<'_>, relate: &mut Relate<'_, E>) -> Result<Relation, E> {
    if reference.id == found.id {
        return Ok(Relation::Same);
    }
    relate(reference, found)
}
