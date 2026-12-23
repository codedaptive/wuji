use super::formatter_wait::FormatterWait;
use std::time::Duration;

pub(crate) fn decide_formatter_wait(elapsed: Duration, limit: Duration, exited: bool) -> FormatterWait {
    if exited {
        return FormatterWait::Done;
    }
    if elapsed >= limit {
        return FormatterWait::Kill;
    }
    FormatterWait::Wait
}
