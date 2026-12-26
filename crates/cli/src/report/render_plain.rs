use verbs::report::{fill_next_words, Report};

use super::shell_word;
use crate::savings::{answer_chars, report_savings, savings_line};
use crate::status::prints_no_next;

pub fn render_plain(report: &Report) -> String {
    let mut out = String::new();
    if let Some(savings) = report_savings(report) {
        out.push_str(&savings_line(savings, answer_chars(report)));
        out.push_str("\n\n");
    }
    for line in &report.lines {
        out.push_str(&fill_next_words(line, shell_word));
        out.push('\n');
    }
    if let Some(owner) = &report.owner {
        out.push_str(&format!("owner: {owner}\n"));
    }
    if !prints_no_next(report) {
        out.push_str(&format!("next: {}\n", fill_next_words(&report.next, shell_word)));
    }
    out
}
