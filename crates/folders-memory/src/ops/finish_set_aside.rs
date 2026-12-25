use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{SetAside, SetAsideLeft};

pub(crate) fn finish_set_aside(memory: &FoldersMemory, set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
    memory.lock().calls.push(Call::FinishSetAside { set_aside: set_aside.to_vec() });
    memory.take("finish_set_aside", |answer| match answer {
        Answer::FinishSetAside(result) => Ok(result),
        other => Err(other),
    })
}
