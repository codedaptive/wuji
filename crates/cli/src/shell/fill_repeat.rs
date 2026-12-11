//! fill_repeat: a report with THE_REPEAT in its next replaced by the command line as it was run.

use crate::report::{next_word, Report, THE_REPEAT};

/// Every THE_REPEAT in the next becomes "ccwuji" then each word of `argv` (without the program name, as run)
/// through next_word, space-separated.
pub(crate) fn fill_repeat(report: Report, argv: &[String]) -> Report {
    let repeat = std::iter::once("ccwuji".to_string()).chain(argv.iter().map(|word| next_word(word)));
    Report { next: report.next.replace(THE_REPEAT, &repeat.collect::<Vec<_>>().join(" ")), ..report }
}
