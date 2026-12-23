use crate::store::Store;
use wuji_types::GitError;

impl Store {
    pub(crate) fn maintenance(&self) -> Result<(), GitError> {
        Ok(())
    }
}
