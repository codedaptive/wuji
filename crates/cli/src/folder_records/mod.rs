//! The Wuji folders git lists, each with its git dir and folder record: shared by after_publish and zone_pause.

mod read_folder_records;

pub(crate) use read_folder_records::read_folder_records;
