## the dependency check

- A workspace package missing from kinds.txt fails, naming it — tests/layers/main.rs::check_names_each_breach[missing_kind]
- A kinds.txt line naming no package fails, naming it — tests/layers/main.rs::check_names_each_breach[kind_names_no_package]
- A kinds.txt line with an unknown kind fails, naming it — tests/layers/main.rs::check_names_each_breach[unknown_kind]
- A forbidden dependency missing from allowlist.txt fails, naming it — tests/layers/main.rs::check_names_each_breach[forbidden_not_allowed]
- An allowlist line that is no longer a dependency fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_not_a_dependency]
- An allowlist line now allowed by the table fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_now_allowed]
- A package named on more than one kinds.txt line fails, naming it — tests/layers/main.rs::check_names_each_breach[kind_named_twice]
- An allowlist.txt line out of sorted order fails, naming it — tests/layers/main.rs::check_names_each_breach[allowlist_unsorted]
- A clean graph with matching files passes — tests/layers/main.rs::check_names_each_breach[clean]
- The workspace itself keeps the table — tests/layers/main.rs::workspace_keeps_the_table
