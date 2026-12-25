use crate::{OpRecord, OplogError, RecoverStopped};

pub fn recover_fold(
    settled: Vec<Result<OpRecord, OplogError>>,
    held: Result<(), OplogError>,
) -> Result<Vec<OpRecord>, RecoverStopped> {
    let mut closed = Vec::new();
    let mut first_error = None;
    for result in settled {
        match result {
            Ok(record) => closed.push(record),
            Err(error) => {
                first_error.get_or_insert(error);
            }
        }
    }
    match first_error.or(held.err()) {
        None => Ok(closed),
        Some(error) => Err(RecoverStopped { closed, error }),
    }
}
