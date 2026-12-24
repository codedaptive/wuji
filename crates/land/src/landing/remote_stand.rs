use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RemoteStand {
    Behind { found: Option<Oid> },
    Diverged { found: Oid },
}
