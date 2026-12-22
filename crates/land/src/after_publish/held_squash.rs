use crate::after_publish::SquashOfRead;
use gitio::Oid;

pub(crate) fn held_squash(squash: &Oid, read: &SquashOfRead) -> Option<Oid> {
    matches!(read, SquashOfRead::Found { held: Some(_), .. }).then(|| squash.clone())
}
