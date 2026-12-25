use wuji_types::Oid;

use super::{IdSource, LineRole, PinnedRole, UnfinishedPlan};

pub(crate) fn settled_starts(
    roles: &[LineRole],
    given: Option<&[Oid]>,
    plan: Option<&UnfinishedPlan>,
    defaults: Option<&[Oid]>,
) -> Option<Vec<PinnedRole>> {
    let starts = roles.iter().enumerate().map(|(i, role)| {
        let (id, source) = match (given, plan) {
            (Some(given), _) => (&given[i], IdSource::NewInRun),
            (None, Some(plan)) => match plan.starts.iter().find(|(name, _)| *name == role.role) {
                Some((_, id)) => (id, IdSource::UnfinishedPlan { at: plan.at }),
                None => (&defaults?[i], IdSource::NewInRun),
            },
            (None, None) => return None,
        };
        Some(PinnedRole { role: role.role.clone(), id: id.clone(), source })
    });
    starts.collect()
}
