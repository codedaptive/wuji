pub fn failed(error: impl std::fmt::Display) -> verbs::report::Report {
    verbs::report::failure_report("uninit", &error.to_string())
}
