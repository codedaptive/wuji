//! report_field: a report's extra member by its name.

use crate::report::{OutValue, Report};

/// The value of the first field named `name`; None when the report has none.
pub fn report_field<'a>(report: &'a Report, name: &str) -> Option<&'a OutValue> {
    report.fields.iter().find(|(field, _)| field == name).map(|(_, value)| value)
}
