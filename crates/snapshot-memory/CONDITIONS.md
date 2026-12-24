# snapshot-memory conditions

Setter and reader names: answer_commit_paths, calls.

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
