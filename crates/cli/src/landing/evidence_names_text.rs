//! evidence_names_text: how an answer's next names missing evidence when any name has alternatives, shared by
//! evidence_refusal_report and evidence_list_report. evidence_names_text_tests covers it.

use wuji_types::evidence_items_text;

/// Some(the names as land::evidence_items_text reads them) when any name contains '|', else None, so the caller
/// keeps its plain wording for a list of plain names.
pub(crate) fn evidence_names_text(names: &[String]) -> Option<String> {
    names.iter().any(|name| name.contains('|')).then(|| evidence_items_text(names))
}
