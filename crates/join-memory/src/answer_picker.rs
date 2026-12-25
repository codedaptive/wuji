macro_rules! answer_picker {
    ($name:ident) => {
        |answer| match answer {
            $crate::JoinMemoryAnswer::$name(result) => Ok(result),
            other => Err(other),
        }
    };
}

pub(crate) use answer_picker;
