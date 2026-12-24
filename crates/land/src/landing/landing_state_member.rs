use crate::landing::{LandingMember, LandingState};
use wuji_types::Oid;

impl LandingState {
    pub(crate) fn member(&self, commit: &Oid) -> Option<&LandingMember> {
        self.members().find(|m| m.squash == *commit)
    }
}
