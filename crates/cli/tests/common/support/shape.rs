use super::OwnDir;
use std::path::Path;

pub trait Shape: 'static {
    type Built;
    const MAIN: &'static str;
    fn fresh() -> Self::Built;
    fn root(built: &Self::Built) -> &Path;
    fn open(copy: OwnDir) -> Self::Built;
}
