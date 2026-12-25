use wuji_types::Oid;

use super::RoundEnd;
use crate::release::plan::{ReleaseError, StoreWrite};

#[derive(Debug)]
pub(crate) struct Pushed {
    pub end: Result<(RoundEnd, StoreWrite), ReleaseError>,
    pub seen: Option<Vec<Option<Oid>>>,
}
