mod canonical;
mod copy_tree;
mod guards;
mod has_children;
mod impl_file_system;
mod is_folder;
mod lock;
mod make_link;
mod move_entry;
mod parents;
mod repo;
mod resolve;
mod runnable;
mod set_mtime;
mod sparse_worktree;
mod stamp;
mod test_files;
mod tree_size;
mod write_file;
mod write_link;

pub(crate) use test_files::TestFiles;

#[cfg(test)]
mod canonical_tests;

#[cfg(test)]
mod copy_tree_tests;

#[cfg(test)]
mod has_children_tests;

#[cfg(test)]
mod impl_file_system_tests;

#[cfg(test)]
mod is_folder_tests;

#[cfg(test)]
mod make_link_tests;

#[cfg(test)]
mod move_entry_tests;

#[cfg(test)]
mod parents_tests;

#[cfg(test)]
mod resolve_tests;

#[cfg(test)]
mod runnable_tests;

#[cfg(test)]
mod set_mtime_tests;

#[cfg(test)]
mod stamp_tests;

#[cfg(test)]
mod tree_size_tests;
