use crate::landing::LandingState;
use wuji_types::BatchMember;

pub(crate) fn batch_members(state: &LandingState) -> Vec<BatchMember> {
    state
        .members()
        .map(|member| BatchMember { change_id: member.change_id.clone(), zone: member.zone.clone() })
        .collect()
}
