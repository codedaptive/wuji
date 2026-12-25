# snapshot-memory conditions

Setter and reader names for commit_paths: answer_commit_paths, calls.

## SnapshotMemory::new

- Start with no calls recorded and no answers set, needing no git and no file — src/snapshot_memory_new_tests.rs::new

## SnapshotMemory::answer_commit_paths

- Append one answer; set answers come back in the order set — src/snapshot_memory_answer_commit_paths_tests.rs::answer_commit_paths

## SnapshotMemory::calls

- Read back every call in order with its exact parent, paths and message, refused and empty calls included — src/snapshot_memory_calls_tests.rs::calls

## SnapshotMemory::commit_paths

- Refuse the first absolute named path in order as Paths(Absolute), using no set answer — src/impl_snapshot_ops_tests.rs::commit_paths[absolute]
- Refuse a named path with a `..` part as Paths(ParentPart), using no set answer — src/impl_snapshot_ops_tests.rs::commit_paths[parent part]
- Answer Same for no named paths, using no set answer — src/impl_snapshot_ops_tests.rs::commit_paths[empty]
- Answer the next set answer for relative named paths — src/impl_snapshot_ops_tests.rs::commit_paths[relative]
- Panic naming SnapshotMemory::commit_paths when no set answer is left — src/impl_snapshot_ops_tests.rs::commit_paths_with_no_answer_left_panics
- Refuse an absolute named path before anything is read — wuji-api contract::snapshot_ops::absolute_path_is_refused_before_reading
- Refuse a named path with a parent part before anything is read — wuji-api contract::snapshot_ops::parent_part_is_refused_before_reading
- Answer Same for no named paths — wuji-api contract::snapshot_ops::no_paths_are_the_same

## SnapshotMemory::save

- Answer the set answers in the order set — src/snapshot_memory_answer_save_tests.rs::answer_save
- Record each call with its exact arguments — src/snapshot_memory_save_calls_tests.rs::save_calls
- Panic naming SnapshotMemory::save when no set answer is left — src/impl_snapshot_ops_tests.rs::save_with_no_answer_left_panics

## SnapshotMemory::answer_save

- Append one answer to the save queue — src/snapshot_memory_answer_save_tests.rs::answer_save

## SnapshotMemory::save_calls

- Read back every save call in order with its exact arguments — src/snapshot_memory_save_calls_tests.rs::save_calls

## SnapshotMemory::save_from_snapshot

- Answer the set answers in the order set — src/snapshot_memory_answer_save_from_snapshot_tests.rs::answer_save_from_snapshot
- Record each call with its exact arguments — src/snapshot_memory_save_from_snapshot_calls_tests.rs::save_from_snapshot_calls
- Panic naming SnapshotMemory::save_from_snapshot when no set answer is left — src/impl_snapshot_ops_tests.rs::save_from_snapshot_with_no_answer_left_panics

## SnapshotMemory::answer_save_from_snapshot

- Append one answer to the save_from_snapshot queue — src/snapshot_memory_answer_save_from_snapshot_tests.rs::answer_save_from_snapshot

## SnapshotMemory::save_from_snapshot_calls

- Read back every save_from_snapshot call in order with its exact arguments — src/snapshot_memory_save_from_snapshot_calls_tests.rs::save_from_snapshot_calls

## SnapshotMemory::snapshot_folder

- Answer the set answers in the order set — src/snapshot_memory_answer_snapshot_folder_tests.rs::answer_snapshot_folder
- Record each call with its exact arguments — src/snapshot_memory_snapshot_folder_calls_tests.rs::snapshot_folder_calls
- Panic naming SnapshotMemory::snapshot_folder when no set answer is left — src/impl_snapshot_ops_tests.rs::snapshot_folder_with_no_answer_left_panics

## SnapshotMemory::answer_snapshot_folder

- Append one answer to the snapshot_folder queue — src/snapshot_memory_answer_snapshot_folder_tests.rs::answer_snapshot_folder

## SnapshotMemory::snapshot_folder_calls

- Read back every snapshot_folder call in order with its exact arguments — src/snapshot_memory_snapshot_folder_calls_tests.rs::snapshot_folder_calls

## SnapshotMemory::snapshot_folder_formatted

- Answer the set answers in the order set — src/snapshot_memory_answer_snapshot_folder_formatted_tests.rs::answer_snapshot_folder_formatted
- Record each call with its exact arguments — src/snapshot_memory_snapshot_folder_formatted_calls_tests.rs::snapshot_folder_formatted_calls
- Panic naming SnapshotMemory::snapshot_folder_formatted when no set answer is left — src/impl_snapshot_ops_tests.rs::snapshot_folder_formatted_with_no_answer_left_panics

## SnapshotMemory::answer_snapshot_folder_formatted

- Append one answer to the snapshot_folder_formatted queue — src/snapshot_memory_answer_snapshot_folder_formatted_tests.rs::answer_snapshot_folder_formatted

## SnapshotMemory::snapshot_folder_formatted_calls

- Read back every snapshot_folder_formatted call in order with its exact arguments — src/snapshot_memory_snapshot_folder_formatted_calls_tests.rs::snapshot_folder_formatted_calls

## SnapshotMemory::folder_saved_state

- Answer the set answers in the order set — src/snapshot_memory_answer_folder_saved_state_tests.rs::answer_folder_saved_state
- Record each call with its exact arguments — src/snapshot_memory_folder_saved_state_calls_tests.rs::folder_saved_state_calls
- Panic naming SnapshotMemory::folder_saved_state when no set answer is left — src/impl_snapshot_ops_tests.rs::folder_saved_state_with_no_answer_left_panics

## SnapshotMemory::answer_folder_saved_state

- Append one answer to the folder_saved_state queue — src/snapshot_memory_answer_folder_saved_state_tests.rs::answer_folder_saved_state

## SnapshotMemory::folder_saved_state_calls

- Read back every folder_saved_state call in order with its exact arguments — src/snapshot_memory_folder_saved_state_calls_tests.rs::folder_saved_state_calls

## SnapshotMemory::saved_paths

- Answer the set answers in the order set — src/snapshot_memory_answer_saved_paths_tests.rs::answer_saved_paths
- Record each call with its exact arguments — src/snapshot_memory_saved_paths_calls_tests.rs::saved_paths_calls
- Panic naming SnapshotMemory::saved_paths when no set answer is left — src/impl_snapshot_ops_tests.rs::saved_paths_with_no_answer_left_panics

## SnapshotMemory::answer_saved_paths

- Append one answer to the saved_paths queue — src/snapshot_memory_answer_saved_paths_tests.rs::answer_saved_paths

## SnapshotMemory::saved_paths_calls

- Read back every saved_paths call in order with its exact arguments — src/snapshot_memory_saved_paths_calls_tests.rs::saved_paths_calls
