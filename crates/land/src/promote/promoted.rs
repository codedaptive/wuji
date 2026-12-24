use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Promoted {
    Moved { from: Option<Oid>, to: Oid, pushed: bool },
    Pushed { from: Option<Oid>, to: Oid },
    Held { to: Oid },
}
