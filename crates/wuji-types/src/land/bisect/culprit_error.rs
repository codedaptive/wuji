use crate::{Oid, WujiTrailerError};

#[derive(Debug)]
pub enum CulpritError {
    NotALanding { commit: Oid, parents: usize },
    Trailers(WujiTrailerError),
}
