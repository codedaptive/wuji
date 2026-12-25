use wuji_types::{JoinError, MappedReplay, Settled};

pub(crate) type Replay = Result<Settled<MappedReplay>, JoinError>;
