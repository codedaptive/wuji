//! BUILT_IN_FOLDERS: the one list of build-output folder names every snapshot leaves out at any depth. folder_excludes
//! and left_out_by_folder both read it, so the snapshot and status agree. A constant only; folder_excludes_tests
//! exercises it through the excludes it builds.

/// Build output kept out of every snapshot, as folder names left out at any depth.
pub(crate) const BUILT_IN_FOLDERS: [&str; 3] = ["target", "node_modules", ".build"];
