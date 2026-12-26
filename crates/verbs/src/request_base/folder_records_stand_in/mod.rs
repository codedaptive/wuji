#[allow(clippy::module_inception)]
mod folder_records_stand_in;
mod impl_folder_records;
mod read_checkout_record;
mod read_recorded_base;
mod rewrite_checkout_base;
mod rewrite_request_base;
mod unreadable;

#[cfg(test)]
mod impl_folder_records_tests;
#[cfg(test)]
mod read_checkout_record_tests;
#[cfg(test)]
mod read_recorded_base_tests;
#[cfg(test)]
mod rewrite_checkout_base_tests;
#[cfg(test)]
mod rewrite_request_base_tests;

pub use folder_records_stand_in::FolderRecordsStandIn;
