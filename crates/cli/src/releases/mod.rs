mod line_role_view;
mod line_view;
mod parse_releases_args;
mod releases_report;
mod releases_view;
mod releases_view_from;
mod run_releases;
mod store_id_view;

#[cfg(test)]
mod parse_releases_args_tests;
#[cfg(test)]
mod releases_report_tests;
#[cfg(test)]
mod releases_view_from_tests;

pub(crate) use line_role_view::LineRoleView;
pub(crate) use line_view::LineView;
use parse_releases_args::parse_releases_args;
pub(crate) use releases_report::releases_report;
pub(crate) use releases_view::ReleasesView;
use releases_view_from::releases_view_from;
pub(crate) use run_releases::run_releases;
pub(crate) use store_id_view::StoreIdView;

const VERB: &str = "releases";
