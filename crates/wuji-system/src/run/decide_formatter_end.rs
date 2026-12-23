use super::formatter_end::FormatterEnd;
use super::formatter_wait::FormatterWait;

pub(crate) fn decide_formatter_end(step: FormatterWait, leader_reaped: bool) -> Option<FormatterEnd> {
    match (step, leader_reaped) {
        (FormatterWait::Wait, _) => None,
        (FormatterWait::Done, _) => Some(FormatterEnd::Exited),
        (FormatterWait::Kill, true) => Some(FormatterEnd::ExitedPipeHeld),
        (FormatterWait::Kill, false) => Some(FormatterEnd::TimedOut),
    }
}
