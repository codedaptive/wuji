use crate::landing::{LandingState, RemoteStand};
use wuji_types::Oid;

pub(crate) enum PublishGate<'a> {
    Publish { state: &'a LandingState },
    Fetched { found: &'a Oid },
    Stood { stand: &'a RemoteStand, expected: &'a Oid },
}
