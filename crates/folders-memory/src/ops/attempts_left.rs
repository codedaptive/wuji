use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::FolderError;

pub(crate) fn attempts_left(memory: &FoldersMemory, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
    memory.lock().calls.push(Call::AttemptsLeft { zone: zone.into(), request: request.into() });
    memory.take("attempts_left", |answer| match answer {
        Answer::AttemptsLeft(result) => Ok(result),
        other => Err(other),
    })
}
