use wuji_types::Oid;

use super::{
    judge_line, settled_starts, CopyVerdict, IdSource, LineDecision, LineInput, LineRole, PinnedRole, Relation, Seen,
};

pub(crate) fn plan_line<E>(
    input: &LineInput,
    relate: &mut dyn FnMut(Seen<'_>, Seen<'_>) -> Result<Relation, E>,
) -> Result<LineDecision, E> {
    if input.given.is_some() || input.plan.is_some() {
        return settled(input, relate);
    }
    let record = &input.read.stores[1].ids;
    if let Some(held) = record.iter().map(Option::as_ref).collect::<Option<Vec<&Oid>>>() {
        let starts = input.roles.iter().zip(held).map(|(role, id)| pin(role, id, IdSource::LineRecord)).collect();
        return judged(input, starts, relate, None);
    }
    if input.read.stores.iter().any(|store| store.ids.iter().any(Option::is_some)) {
        return adopted(input, relate);
    }
    match input.defaults {
        Some(defaults) => judged(input, pins(input.roles, defaults, IdSource::NewInRun), relate, None),
        None => Ok(LineDecision::NoTag),
    }
}

fn settled<E>(
    input: &LineInput,
    relate: &mut dyn FnMut(Seen<'_>, Seen<'_>) -> Result<Relation, E>,
) -> Result<LineDecision, E> {
    let Some(starts) = settled_starts(input.roles, input.given, input.plan, input.defaults) else {
        return Ok(LineDecision::NoTag);
    };
    match judged(input, starts, relate, input.plan.map(|plan| plan.op_id.clone()))? {
        LineDecision::Write { judged, starts } if input.given.is_none() => {
            Ok(LineDecision::PartlyOpen { pinned: starts, judged })
        }
        decision => Ok(decision),
    }
}

fn judged<E>(
    input: &LineInput,
    starts: Vec<PinnedRole>,
    relate: &mut dyn FnMut(Seen<'_>, Seen<'_>) -> Result<Relation, E>,
    finishes: Option<String>,
) -> Result<LineDecision, E> {
    let judged = match judge_line(input.roles, input.read, &starts, relate)? {
        Ok(judged) => judged,
        Err(conflict) => return Ok(conflict),
    };
    if judged.iter().flat_map(|store| &store.copies).any(|copy| copy.verdict == CopyVerdict::Create) {
        return Ok(LineDecision::Write { judged, starts });
    }
    Ok(LineDecision::AlreadyOpen { judged, starts, finishes })
}

fn adopted<E>(
    input: &LineInput,
    relate: &mut dyn FnMut(Seen<'_>, Seen<'_>) -> Result<Relation, E>,
) -> Result<LineDecision, E> {
    let local = &input.read.stores[0].ids;
    let record = &input.read.stores[1].ids;
    let pinned = input.roles.iter().enumerate().map(|(i, role)| match (&record[i], &local[i]) {
        (Some(id), _) => Some(pin(role, id, IdSource::LineRecord)),
        (None, Some(id)) => Some(pin(role, id, IdSource::LocalCopy)),
        (None, None) => input.defaults.map(|defaults| pin(role, &defaults[i], IdSource::NewInRun)),
    });
    let Some(pinned) = pinned.collect::<Option<Vec<PinnedRole>>>() else {
        return Ok(LineDecision::NoTag);
    };
    let judged = match judge_line(input.roles, input.read, &pinned, relate)? {
        Ok(judged) | Err(LineDecision::CopyConflict { judged, .. }) => judged,
        Err(decision) => return Ok(decision),
    };
    Ok(LineDecision::PartlyOpen { pinned, judged })
}

fn pins(roles: &[LineRole], ids: &[Oid], source: IdSource) -> Vec<PinnedRole> {
    roles.iter().zip(ids).map(|(role, id)| pin(role, id, source.clone())).collect()
}

fn pin(role: &LineRole, id: &Oid, source: IdSource) -> PinnedRole {
    PinnedRole { role: role.role.clone(), id: id.clone(), source }
}
