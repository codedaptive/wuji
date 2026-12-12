pub fn failed(error: impl std::fmt::Display) -> crate::report::Report {
    crate::report::failure_report("uninit", &error.to_string())
}
