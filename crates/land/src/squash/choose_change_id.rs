use crate::squash::PriorSquash;
use wuji_types::ChangeId;

pub(crate) fn choose_change_id(prior: Option<&PriorSquash>) -> Option<ChangeId> {
    prior.filter(|prior| !prior.in_origin).and_then(|prior| prior.change_id.clone())
}
