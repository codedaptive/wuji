# land conditions

## Land

- Land::new keeps every handle it was given, with an origin and without one — src/land/land_new_tests.rs::keeps_every_handle_it_was_given
- record_evidence on Land refuses a bad name — tests/land_ops/main.rs, wuji-api contract::land_ops::record_evidence_refuses_a_bad_name
- record_evidence on Land checks the name before the detail — tests/land_ops/main.rs, wuji-api contract::land_ops::record_evidence_checks_the_name_before_the_detail
- record_evidence on Land refuses a bad detail — tests/land_ops/main.rs, wuji-api contract::land_ops::record_evidence_refuses_a_bad_detail
- restore_backup on Land refuses a bad host — tests/land_ops/main.rs, wuji-api contract::land_ops::restore_backup_refuses_a_bad_host
- promote on Land refuses an unprotected branch — tests/land_ops/main.rs, wuji-api contract::land_ops::promote_refuses_an_unprotected_branch
- Every other LandOps method is one call of the land function its row in SPEC-api's LandOps table names, whose own tests prove it

## push_branch

- Settle only open intents of the plan's kind for this remote and branch, in log order — src/backup/checkpoint_intent_closes_tests.rs::settles_only_open_matching_pushes_of_the_kind_in_log_order
- Even before AlreadyThere, close matching intents Done if every ref landed or Failed with each mismatch and its remote id — tests/push_branch_zit/checkpoint_cases.rs::open_intents_are_settled_before_an_already_there_answer
- Settle a rewrite intent using both the branch and kept ref on the remote — tests/push_branch_zit/checkpoint_cases.rs::an_open_rewrite_intent_settles_from_both_refs
- Refuse a name outside refs/heads/ as not a branch without reading, pushing or recording an intent — tests/push_branch_zit/checkpoint_cases.rs::a_name_outside_refs_heads_is_refused_with_nothing_read_or_pushed
- An intent of the plan's kind already open, done or failed, and a name that is not a branch, answer Failed naming it — src/backup/refused_checkpoint_tests.rs::names_what_was_refused
- Return AlreadyThere without opening an intent when the remote already holds the tip — tests/push_branch_zit/checkpoint_cases.rs::first_push_fast_forward_and_repeat
- Lease a first push on branch absence and a fast-forward on the observed remote id — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip
- First pushes and fast-forwards return Pushed without a kept ref and close the remote intent Done — tests/push_branch_zit/checkpoint_cases.rs::first_push_fast_forward_and_repeat
- Only the newest Done record of the plan's kind for this remote and branch identifies the last verified checkpoint — src/backup/last_verified_checkpoint_tests.rs::only_the_newest_done_push_of_the_kind_remote_and_branch_counts
- A rewrite returns Diverged if only an older checkpoint or a plain save matches the remote tip — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip
- The kept ref is the caller's prefix followed by the remote id in full hex — tests/push_branch_zit/checkpoint_cases.rs::replay_keeps_the_previous_checkpoint_and_repeat_is_idle
- Lease a rewrite on the verified remote tip and create the kept ref only if absent; a verified R whose objects are absent here answers Diverged — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip, tests/push_branch_zit/checkpoint_cases.rs::a_verified_checkpoint_missing_here_is_diverged_and_nothing_is_pushed
- A verified checkpoint missing here is Diverged, settles its intent Done and leaves the remote unchanged without opening a new intent — tests/push_branch_zit/checkpoint_cases.rs::a_verified_checkpoint_missing_here_is_diverged_and_nothing_is_pushed
- A close failure after a verified push still answers Pushed and leaves the intent open until the next run's settle — tests/push_branch_zit/checkpoint_cases.rs::a_close_failure_after_a_verified_push_still_answers_pushed
- An open intent is settled before the last verified checkpoint is read — tests/push_branch_zit/checkpoint_cases.rs::an_unclosed_verified_push_is_settled_before_the_keep_decision
- Record the branch move first and the kept ref creation second in one operation of the plan's kind, its key and reason naming that kind — src/backup/checkpoint_op_tests.rs::records_the_branch_and_the_kept_ref_in_push_order
- Replay moves the branch and preserves the previous checkpoint, and a repeat leaves the log and kept ref unchanged — tests/push_branch_zit/checkpoint_cases.rs::replay_keeps_the_previous_checkpoint_and_repeat_is_idle
- Return Diverged with another clone’s unrelated tip without changing the remote or log — tests/push_branch_zit/checkpoint_cases.rs::another_clone_moves_the_remote_and_diverges
- Return Pushed only when every accepted or up-to-date ref matches its expected id on the remote — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A missing or mismatched ref after an accepted push returns NotVerified with the remote branch id or none — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A stale lease or non-fast-forward refusal takes precedence and returns Diverged with the latest remote branch id — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- RemoteRefused reports the specific refusal rather than the generic atomic push failure — src/backup/checkpoint_answer_tests.rs::verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons
- A pre-receive refusal returns RemoteRefused and closes the intent Failed with the missing branch — owed by Nagatha's RIT (a real remote's pre-receive hook)
- A pre-push refusal returns LocalHookRefused with only the hook output and closes the intent Failed without refs — src/backup/error_checkpoint_tests.rs::follows_the_git_error_readings for the answer; the close Failed without refs is owed by the program's end-to-end (a real pre-push hook)
- Unreachable preserves git’s stderr and unclassified git errors return Failed with the error text — src/backup/error_checkpoint_tests.rs::follows_the_git_error_readings
- After an Unreachable result, retrying against the repaired remote pushes the same commit — tests/push_branch_zit/checkpoint_cases.rs::unreachable_remote_can_be_retried_with_the_same_commit
- With kind push and no kept prefix, publish and fast-forward a branch outside req/ under push intents closed Done — tests/push_branch_zit/push_cases.rs::push_first_publication_and_fast_forward_outside_req
- With no kept prefix, a rewritten branch is Diverged and the remote and log are unchanged — tests/push_branch_zit/push_cases.rs::push_rewritten_branch_is_diverged_and_the_remote_keeps_it
- With no kept prefix, a remote past the tip is RemoteAhead and the remote and log are unchanged — tests/push_branch_zit/push_cases.rs::push_remote_past_tip_is_remote_ahead
- A remote past the tip is RemoteAhead only with no kept prefix; with one, it is Diverged unless it is the last verified push — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip
- With no kept prefix the last verified push never counts: a remote at it is Diverged with missing_here false, whether or not it is here — src/backup/decide_checkpoint_tests.rs::leases_every_update_and_keeps_only_a_rewritten_verified_tip

## record_evidence

- A detail holding a line feed or carriage return answers BadDetail naming the detail, with nothing written — tests/evidence_zit/recording.rs::record_evidence_refuses_a_detail_with_a_line_break

## restore_backup

- A host holding a slash answers BadHost naming the host, with nothing written — tests/backup_zit.rs::restore_backup_refuses_a_host_with_a_slash

## attached_checkouts

- List the paths of worktrees whose branch is refs/heads/<branch>, in the list's order — src/checkout/attached_paths_tests.rs::checked_out_attached_paths
- Leave out the bare entry and a prunable one — src/checkout/attached_paths_tests.rs::checked_out_attached_paths
- A detached worktree is not attached — src/checkout/attached_paths_tests.rs::checked_out_attached_paths
- A worktree_list failure is the verb's Git error, with nothing pushed or moved — tests/publish_zit/checked_out.rs::checked_out_worktree_list_fails

## publish_with_push_judged_recorded

- With push on and with push off, a worktree attached to the origin branch answers CheckedOut naming the branch and its path, with nothing pushed or moved, no intent opened and the landing in flight — tests/publish_zit/checked_out.rs::checked_out_push_attached, tests/publish_zit/checked_out.rs::checked_out_no_push_attached
- The same worktree detached lets the publish through, with the main folder attached to integration — tests/publish_zit/checked_out.rs::checked_out_push_detached, tests/publish_zit/checked_out.rs::checked_out_no_push_detached
- NothingToPublish makes no check, even with the origin branch checked out — tests/publish_zit/checked_out.rs::checked_out_nothing_to_publish
- Into a guarded origin on this machine, a worktree of the origin attached to its branch answers CheckedOut with the path in the origin, nothing written in either repository — tests/publish_zit/guarded_origin.rs::checked_out_guarded_publish
- A repeat makes the check too: a landing whose origin already holds the squash answers CheckedOut with the op log and the landing unchanged — tests/publish_zit/checked_out.rs::checked_out_publish_repeat

## publish_hotfix_recorded

- A worktree attached to the origin branch answers CheckedOut naming the branch and its path, with nothing pushed or moved and no intent opened; the same worktree detached lets the hotfix through — tests/hotfix_zit/checked_out.rs::checked_out_hotfix_attached, tests/hotfix_zit/checked_out.rs::checked_out_hotfix_detached
- Into a guarded origin on this machine, a worktree of the origin attached to its branch answers CheckedOut with the path in the origin, nothing written in either repository — tests/hotfix_zit/guarded_origin.rs::checked_out_hotfix_guarded_origin
- A repeat makes the check too: a hotfix already on the origin answers CheckedOut with the op log unchanged — tests/hotfix_zit/checked_out.rs::checked_out_hotfix_repeat

## promote

- When the local branch would move, a worktree attached to it answers CheckedOut naming the branch and its path, with nothing pushed or moved and no intent opened; the same worktree detached lets the promote through — tests/promote_zit/checked_out.rs::checked_out_promote_attached, tests/promote_zit/checked_out.rs::checked_out_promote_detached

## add_release

- Answer RemoteUnreachable for an unreachable line read or scratch fetch before writes, give the plan and the pinned next from the --from ids, record refused, and preserve other git errors — tests/release_zit/unreachable.rs::add_release_remote_unreachable_rows
- Answer RemoteUnreachable for an unreachable line read with no --from, giving the plan and the pinned next from the unfinished plan's ids — tests/release_zit/unreachable.rs::unfinished_plan_is_pinned_when_line_read_is_unreachable
- Answer RemoteUnreachable for an unreachable read-back after a failed push, keep earlier writes, mark the push failed and later store not reached, record stopped, and preserve other git errors — tests/release_zit/unreachable.rs::add_release_remote_unreachable_rows
- Open a remote-marked intent with the run's id and the sent guards and creates for each push, then close it Done — tests/release_zit/intents.rs::add_release_remote_intent_rows
- Close a push's intent Failed with each sent ref at the run's newest read of that remote (the read-back, else the line read), and with no refs when the read-back failed — tests/release_zit/intents.rs::add_release_remote_intent_rows
- Open no remote intent for a dry run, a policy refusal or the local write — tests/release_zit/intents.rs::add_release_remote_intent_rows

- Without a policy pin, refuse a missing origin branch as RefMissing with its full ref name, no plan or next, no base or remote reads and no ref writes, recording the refusal — tests/release_zit/policy.rs::missing_origin_refuses_before_base_or_remote_reads
- Refuse NoPolicy naming the origin branch and the policy commit when the policy commit holds no policy file, before any branch is read — tests/release_zit/policy.rs::missing_policy_refuses_before_branch_reads
- Refuse a policy whose version is not 1 with BadPolicy on version, before any branch is read — tests/release_zit/policy.rs::version_two
- Refuse a version written as a string with BadPolicy on version — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse an unknown top-level key with BadPolicy naming the key, before any branch is read — tests/release_zit/policy.rs::unknown_key
- Refuse an unknown key inside version_source, line, line.branch or publish with BadPolicy naming its full key — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a key of the other version source kind (path under tags, tag under file) — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse text that is not TOML with BadPolicy — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a missing version, version_source.kind, version_source.tag, version_source.key, line.base, line.branch, branch role or publish.remotes as required — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a version_source.kind other than tags or file — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a tag, base or role that is not a string — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse publish.remotes that is not a list of strings, or is empty — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Accept a file version source with path and key — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Accept a name template that only begins with main — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a name template without {major} and {minor}, before any branch is read — tests/release_zit/policy.rs::missing_minor
- Refuse a repeated role, before any branch is read — tests/release_zit/policy.rs::repeated_role
- Refuse a name template that does not give a valid ref name, before any branch is read — tests/release_zit/policy.rs::invalid_branch_ref
- Refuse a template that gives the same name as an earlier one, written alike or rendered alike — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a template that can give the base branch — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a template that can give the integration branch — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a template that can give the origin branch — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows
- Refuse a publish remote this clone does not have, before any branch is read — tests/release_zit/policy.rs::missing_remote
- Take the policy at the origin branch's tip when no policy commit is given — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- Name the next line 3.3 for Feature and 4.0 for Major on 3.2.4 — src/release/policy/next_line_version_tests.rs::next_line_version_rows
- Name X.Y for Version(X.Y) with or without a current version — src/release/policy/next_line_version_tests.rs::next_line_version_rows
- Give no next line for Feature or Major without a current version, or when the next number overflows — src/release/policy/next_line_version_tests.rs::next_line_version_rows
- Answer NoVersion for Feature or Major naming what was looked for, the base and its id, when base has no matching tag, no version file, no version key or a version not {major}.{minor}.{patch}, before any line branch or remote is read and writing no ref or label — tests/release_zit/policy.rs::no_version_refuses_before_line_reads_and_writes
- Refuse Feature with a missing base branch as RefMissing with its full ref name, no plan or next, no line branch or remote reads and no ref writes, recording the refusal — tests/release_zit/policy.rs::feature_with_no_base_branch_refuses_before_line_reads
- Refuse Major with a missing base branch the same way — tests/release_zit/policy.rs::major_with_no_base_branch_refuses_before_line_reads
- Never read base for Version(X.Y): with a missing base branch and no tag for X.Y, answer NoTagForVersion — tests/release_zit/policy.rs::version_never_reads_a_missing_base_branch
- Open 3.3 for Feature from tag v3.2.4 with every role starting at base's id — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- Number the next line from the newest matching tag base reaches, leaving out a newer tag it does not reach, with every role starting at base's id — tests/release_zit/open.rs::numbering_skips_newer_unreachable_tags
- Start every role for Version(X.Y) at the newest tag matching X.Y, even one base does not reach, leaving out a tag of another line — tests/release_zit/open.rs::explicit_version_defaults_each_role_to_newest_matching_tag
- Start every role at the from revision and a role named in from_roles at its own, answering UnknownRole for a role the policy lacks and UnknownRevision for a revision that does not resolve — tests/release_zit/open.rs::from_revisions_set_roles_and_refuse_unknown_inputs
- Sort the tags matching the template newest version first, leaving out other names and refs outside refs/tags/ — src/release/policy/tags_newest_first_tests.rs::tags_newest_first_rows
- Read a tag's version only when it matches the template exactly, with no leading zeros and all three numbers — src/release/policy/parse_tag_version_tests.rs::parse_tag_version_rows
- Read a file version only from a {major}.{minor}.{patch} string at the key — src/release/policy/version_in_toml_tests.rs::version_in_toml_rows
- Read a full version only as three decimal numbers with no leading zeros and nothing around them — src/release/policy/parse_full_version_tests.rs::parse_full_version_rows
- Render a branch name by filling every {major} and {minor} and keeping other text as written — src/release/policy/render_line_name_tests.rs::render_line_name_rows
- With an unfinished plan and the record holding every branch at its ids, answer AlreadyOpen finishing the plan — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan: the record holding every branch at the plan's ids is AlreadyOpen, finishing it"]
- With an unfinished plan, keep its ids even when the record holds every branch, and answer LinePartlyOpen for an absent copy — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan: kept even when the record holds every branch; an absent copy is LinePartlyOpen"]
- With an unfinished plan, answer PinConflict for a record branch that does not contain the plan's id — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan rule 1: a record branch that does not contain the plan's id is PinConflict"]
- With an unfinished plan and no record branch, answer CopyConflict for a diverged copy — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan rule 2: with no record branch, a diverged copy is CopyConflict"]
- With an unfinished plan, judge a copy behind the plan's id stale, never CopyConflict — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan rule 2: a copy behind the plan's id is stale, never CopyConflict"]
- With an unfinished plan, judge a copy ahead present and answer AlreadyOpen when nothing is absent — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan rule 3: a copy ahead is present; nothing absent is AlreadyOpen"]
- Give a role the plan lacks the default start with the default's own source, here new in this run — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan: a role the plan lacks takes the default, new in this run"]
- Answer NoTagForVersion for a role the plan lacks with no default — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["plan: a role the plan lacks with no default is NoTag"]
- With no plan and the record holding every branch, make the absent copies at the record's ids — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan: the record holds every branch; absent copies are made at its ids"]
- With no plan, the record holding every branch and nothing absent, answer AlreadyOpen finishing nothing — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan: the record holds every branch and nothing is absent: AlreadyOpen"]
- With no plan, judge a copy diverged from the record divergent and one behind it stale, and go on — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan: against the record, a diverged copy is divergent and one behind is stale; the line goes on"]
- With no plan and the record not whole, answer LinePartlyOpen pinning the record's id, else the default with its own source, here new in this run, never a backup copy's — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, record not whole: the record's id, else new in this run (a backup copy is not adopted)"]
- With no plan and the record not whole, adopt the local copy where the record lacks the branch — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, record not whole: the local copy is adopted where the record lacks the branch"]
- With no plan and the record not whole, answer NoTagForVersion for a role with no id anywhere and no default — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, record not whole: a role with no id anywhere and no default is NoTag"]
- Make the first-ever line at the start ids — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, no store holds any: the first-ever line is made at the start ids"]
- Make the first-ever Feature or Major line at base's id, keeping base as each id's source — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, no store holds any: a first-ever line starting at base keeps base as its ids' source"]
- Answer NoTagForVersion for the first-ever line with no default — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["no plan, no store holds any, no default: NoTag"]
- Accept a record id descending from the pin and judge and make copies at the record's id — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pin: a record id descending from P holds the pin; copies are judged and made at R"]
- Answer PinConflict for a record id behind the pin — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pin: a record id behind P is PinConflict"]
- Answer PinConflict on the first role in policy order for a rewritten record, whole or not — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pin: a rewritten record is PinConflict on the first role in policy order, record whole or not"]
- Let unknown ancestry pass the pin and judge a copy of unknown ancestry unknown — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pin: unknown ancestry passes the pin; a copy of unknown ancestry is unknown"]
- Judge a copy behind the pin stale and make the record at the pin — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["copy against P: one behind is stale and the record is made at P"]
- Answer CopyConflict for a copy diverged from the pin — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["copy against P: one diverged is CopyConflict"]
- With pins and nothing absent, answer AlreadyOpen finishing the logged plan — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pinned, nothing absent, a plan logged: AlreadyOpen finishing it"]
- With pins, nothing absent and no plan, answer AlreadyOpen finishing nothing — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["pinned, nothing absent, no plan: AlreadyOpen finishing nothing"]
- Check every role's pin before any copy — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["order: every role's pin is checked before any copy"]
- Check copies store by store, then role by role — src/release/plan/plan_line_tests.rs::plan_line_decides_each_row_of_the_spec["order: copies store by store, then role by role"]
- Make an absent copy, whether or not the record holds the branch — src/release/plan/judge_copy_tests.rs::judge_copy_names_each_copy_state["absent is made"]
- Judge a copy at or ahead of the reference present — src/release/plan/judge_copy_tests.rs::judge_copy_names_each_copy_state["ahead of the reference is present"]
- Judge a copy behind the reference stale — src/release/plan/judge_copy_tests.rs::judge_copy_names_each_copy_state["behind the reference is stale"]
- Judge a diverged copy divergent when the record holds the branch, and a conflict when it does not — src/release/plan/judge_copy_tests.rs::judge_copy_names_each_copy_state["diverged with no record holding is a conflict"]
- Judge a copy of unknown ancestry unknown — src/release/plan/judge_copy_tests.rs::judge_copy_names_each_copy_state["unknown ancestry is unknown"]
- Open a new line on the local store and both remotes at the start ids, recording a write step and the ending opened — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- Answer the plan's version, policy commit, remote order and each role's branch and start id — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- Answer AlreadyOpen for Feature asked again, writing no ref or label and answering line_whole_at_read true — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- Answer line_whole_at_read false when a push guarded a remote branch read present — tests/release_zit/open.rs::push_guarding_a_present_remote_branch_is_not_whole_at_read
- Fill absent copies without moving a present copy ahead, then answer AlreadyOpen on a rerun — tests/release_zit/open.rs::copies_fill_without_moving_present_ahead_branch
- Answer a dry run DryRun with no ref, label or object written, a remote-only commit Unknown, and the ending dry-run with no write step — tests/release_zit/discovery.rs::dry_run_records_one_end_and_reports_remote_only_commit_unknown
- For a refusal, a dry run or AlreadyOpen, write no ref and log one intent and one done record under one key with no moves, the done record holding step end and its ending — tests/release_zit/open.rs::no_ref_write_has_one_end_record_with_no_moves
- Fetch remote-only commits before making copies at them — tests/release_zit/scratch.rs::own_fetch_is_removed_and_other_runs_keep_scratch_with_or_without_an_intent
- Delete only this run's scratch refs at their fetched ids, leaving other runs' refs at the same ids with or without open intents — tests/release_zit/scratch.rs::own_fetch_is_removed_and_other_runs_keep_scratch_with_or_without_an_intent
- Name scratch refs refs/wuji/release-scratch/<op id>/<remote>/<branch> — src/release/steps/scratch_ref_tests.rs::scratch_ref_names_the_run_the_remote_and_the_branch
- Write locally a create for each absent branch and a guard at the read id for every present copy — src/release/steps/local_moves_tests.rs::local_moves_create_the_absent_and_guard_each_present_copy_at_its_id
- Push each absent branch leased absent and each present copy at its id leased at it — src/release/steps/push_refs_tests.rs::push_refs_create_the_absent_leased_absent_and_send_each_present_copy_leased_at_its_id
- Key each push's remote intent add-release/<op id>/<sequence>/push/<remote>, naming each sent ref from its lease to its sent id — src/release/steps/push_intent_op_tests.rs::push_intent_op_names_the_run_the_write_the_remote_and_each_sent_ref
- Close a push's intent Done when it landed, else Failed naming each sent ref as last read, and no ref when the read-back failed — src/release/steps/push_close_tests.rs::push_close_is_done_when_landed_else_failed_naming_each_sent_ref_as_last_read
- Read a remote's failure as unreachable only by GitError::is_unreachable, keeping any other error — src/release/steps/remote_failure_from_read_tests.rs::remote_failure_from_read_names_an_unreachable_remote_and_keeps_any_other_error
- Answer an unreachable remote RemoteUnreachable and return any other git error as it is — src/release/steps/remote_failure_outcome_tests.rs::remote_failure_outcome_answers_unreachable_and_returns_a_git_error_as_it_is
- When a remote read fails, end refused before any write and stopped after one, keeping this run's writes — src/release/steps/unread_end_tests.rs::unread_end_is_refused_before_a_write_and_keeps_this_runs_writes_after_one
- Settle only the copies a push had to make, each in the state its ref is given — src/release/steps/settle_store_tests.rs::settle_store_adds_each_absent_copy_in_the_state_its_ref_is_given
- Count a create pushed as created and one already at its id as not created — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["a create pushed beside its guard is created"]
- Read a push answer short of the refs sent as a mismatch — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["an answer short of the refs sent is a mismatch"]
- Name a stale lease over an atomic sibling as the next round's cause — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["a stale lease is named over an atomic sibling"]
- Name a ref refused by a hook, non-fast-forward or another reason with git's words, over an atomic sibling — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["another refusal keeps git's words"]
- Never name the atomic collateral refusal over another refusal's own words — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["git's words are named over an atomic sibling"]
- With only atomic collateral refusals and none stale, name no ref and no cause: read the push as a failed push carrying the words atomic push failed — src/release/steps/read_push_tests.rs::read_push_reads_the_remotes_answer_per_ref["only atomic refusals are read as a failed push with the atomic words"]
- Give a failed push's line as git's first stderr line with words, else the git error's text, never empty — src/release/steps/push_failure_line_tests.rs::push_failure_line_is_the_first_stderr_line_with_words_else_the_errors_text
- Answer PushFailed with the git error's text when the failed push wrote no stderr — tests/release_zit/retry.rs::failed_push_with_no_stderr_gives_the_git_errors_text
- Answer each store's result, local first then remotes in policy order: written, failed with git's line, not reached when an earlier store's failure stopped the run before writing to it — tests/release_zit/retry.rs::failed_push_keeps_the_first_stderr_line
- Answer each store written and name the branches a write sent as same-id guards on that store — tests/release_zit/open.rs::push_guarding_a_present_remote_branch_is_not_whole_at_read
- Answer every store nothing to write on AlreadyOpen — tests/release_zit/open.rs::new_line_is_opened_then_already_open_without_ref_writes
- When the run stops before the line is read, report every store NotReached, none written — src/release/steps/untouched_stores_tests.rs::untouched_stores_distinguish_complete_stores_from_stores_left_to_write["stopped before the line read"]
- After the line is read, report a store this run wrote nothing to as NothingToWrite when the last read shows every branch there, whatever the outcome, and as NotReached when it has a branch left to write that the run stopped before writing — src/release/steps/untouched_stores_tests.rs::untouched_stores_distinguish_complete_stores_from_stores_left_to_write["absent, partial, complete"], tests/release_zit/retry.rs::partly_open_reports_complete_stores_after_read
- On a pinned dry run report NothingToWrite for complete local and record stores and NotReached for a later remote with a missing branch left to write — tests/release_zit/discovery.rs::pinned_dry_run_distinguishes_complete_stores_from_a_missing_copy
- Keep a store's write and its guards for the rest of the run, replaced only by that store's own later write, refused or failed result, never by nothing to write, not reached or stale — src/release/steps/merge_store_write_tests.rs::merge_store_write_keeps_an_earlier_write_unless_the_store_writes_again
- After a failed push, read the remote as before when the line's branches are as read — src/release/steps/after_failed_push_tests.rs::after_failed_push_reads_the_remote_against_the_read_and_the_push["as read, other refs aside"]
- After a failed push, read every sent ref at its sent id as all sent — src/release/steps/after_failed_push_tests.rs::after_failed_push_reads_the_remote_against_the_read_and_the_push["each sent ref at the id sent"]
- After a failed push, name the first branch in any other state as changed — src/release/steps/after_failed_push_tests.rs::after_failed_push_reads_the_remote_against_the_read_and_the_push["the guarded sibling deleted"]
- Answer PushFailed with the remote and git's first stderr line when the remote is as read, writing nothing to later remotes — tests/release_zit/retry.rs::failed_push_keeps_the_first_stderr_line
- Open the line in the next round after a branch appears between the read and the write — tests/release_zit/races.rs::branch_appears_between_read_and_write
- Open the line in the next round, keeping the moved branch, after a branch moves between the read and the write — tests/release_zit/races.rs::branch_moves_between_read_and_write
- Make the branch again in the next round after it is deleted between the read and the write — tests/release_zit/races.rs::branch_is_deleted_between_read_and_write
- Answer KeptChanging naming the branch after three stale rounds, publishing nothing — tests/release_zit/races.rs::three_stale_rounds_name_the_changing_branch
- Keep the unfinished plan's ids after base moves; a pinned rerun opens the line at them — tests/release_zit/retry.rs::unfinished_plan_stays_pinned_after_base_moves
- Answer a bare Version or Feature after a failed push LinePartlyOpen naming the plan's ids and policy commit, listing a copy behind the plan's id stale — tests/release_zit/retry.rs::unfinished_plan_stays_pinned_after_base_moves
- Answer PolicyChanged on every bare rerun under a changed policy, naming the first plan — tests/release_zit/retry.rs::changed_policy_requires_consent_and_preserves_first_plan
- Open the line under the pinned policy when the policy has since changed, adding a note naming both commits — tests/release_zit/retry.rs::changed_policy_requires_consent_and_preserves_first_plan
- Go on under the new policy when it is given as the policy commit — tests/release_zit/retry.rs::changed_policy_requires_consent_and_preserves_first_plan
- Answer PolicyChanged only for a plan under another policy commit or remote order with no policy commit given — src/release/plan/policy_changed_tests.rs::policy_changed_refuses_a_plan_under_another_policy
- Make the remote at the plan's id and leave a local copy moved ahead after a failed push — tests/release_zit/retry.rs::moved_local_copy_stays_ahead_when_pinned_retry_publishes
- With no plan, answer LinePartlyOpen naming the adopted local id and "takes <id> from <base>" for a Feature role with none, publishing nothing — tests/release_zit/retry.rs::adoption_without_a_plan_names_the_local_and_base_ids
- A role omitted from a role-only --from keeps its default's wording in the pinned next: new in this run for a Version default, takes <id> from <base> for a Feature default — tests/release_zit/open.rs::from_one_role_leaves_a_defaulted_role_its_own_wording
- Open a pinned line over a local copy behind the pin, reporting it stale and leaving it — tests/release_zit/retry.rs::behind_copy_is_stale
- Answer CopyConflict for a local copy diverged from the pin, listing it divergent and publishing nothing — tests/release_zit/retry.rs::diverged_copy_conflicts
- Answer PinConflict for an unrelated rewrite of the record, writing nothing to the next remote — tests/release_zit/retry.rs::rewritten_incomplete_record_stops_before_backup
- Answer PinConflict for an unrelated rewrite of a whole record, writing nothing to the next remote — tests/release_zit/retry.rs::rewritten_whole_record_stops_before_backup
- Make copies at a record descendant after a partial publication, leaving the local copy at the pin — tests/release_zit/retry.rs::descendant_record_is_copied_after_partial_publication
- Record AlreadyOpen as finishing the unfinished plan, so a later policy change is not refused — tests/release_zit/retry.rs::already_open_finishes_plan_before_policy_changes
- Answer LinePartlyOpen with a plan pinned at this run's policy commit, not the plan's — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["partly open with a plan pins this run's commit"]
- Answer a partly open rerun given a policy commit LinePartlyOpen pinned at that commit, not the plan's — tests/release_zit/retry.rs::partly_open_pins_the_policy_at_commit_over_the_plans
- Answer a bare run that cannot read a remote before any start id is settled RemoteUnreachable with no plan and no next — tests/release_zit/unreachable.rs::bare_run_without_plan_leaves_no_next_when_line_read_is_unreachable
- Answer NoTagForVersion with no next — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["no tag has no next"]
- Refuse a first-read PinConflict with its starts as the next — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["a first-read pin conflict pins its starts"]
- Stop a later CopyConflict keeping the first round's starts — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["a later copy conflict keeps the first round's starts"]
- Answer AlreadyOpen on the first read finishing the plan — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["already open on the first read finishes the plan"]
- Answer a dry run's write DryRun — src/release/steps/line_end_tests.rs::line_end_answers_each_decision_that_ends_the_run["a dry run's write is a dry run"]
- On LinePartlyOpen, PinConflict and CopyConflict, list each branch per store in its judged state, with this run's writes — src/release/steps/line_end_tests.rs::line_end_lists_the_judged_copies_with_this_runs_writes
- Answer Opened when a branch was made and AlreadyOpen finishing the plan when none was — src/release/steps/open_end_tests.rs::open_end_is_opened_when_a_branch_was_made_and_already_open_otherwise
- End refused before any write, stopped after one, with the pinned next when starts were settled — src/release/steps/stopped_end_tests.rs::stopped_end_is_refused_before_a_write_stopped_after_one_and_names_the_pinned_next
- State each branch per store as created, present, stale, divergent, unknown or absent — src/release/steps/store_branches_tests.rs::store_branches_states_each_copy_after_the_run
- State each read branch present or absent, and created where this run made it — src/release/steps/read_branches_tests.rs::read_branches_states_each_read_copy_after_the_run
- Record version, policy commit, remote order, each role's start, step, ending and the plan it finishes — src/release/plan/plan_record_values_tests.rs::plan_record_values_writes_the_record_form
- Key each record add-release/<op id>/<sequence> with reason add-release <version> <step> — src/release/plan/release_op_tests.rs::release_op_keys_each_record_of_the_run
- Find the newest unfinished plan for the version; a refusal or dry run is never a plan, and an opened, already-open or finishing record finishes one — src/release/plan/last_unfinished_plan_tests.rs::last_unfinished_plan_finds_the_newest_plan_still_open
- A pin conflict found in a later round stops the writes still to come, and the writes already made stand — tests/release_zit/remote_races.rs::late_pin_conflict_keeps_local_writes_and_stops
- A guarded remote sibling deleted after the push's advertisement is made again by the next run — tests/release_zit/remote_races.rs::guarded_sibling_deleted_after_advertisement_is_recreated_next_run
- A failed push whose read shows every sent branch at the sent id lists them present, never created, and goes on to the next remote — tests/release_zit/remote_races.rs::failed_push_at_every_sent_id_is_present_and_continues
- A failed push whose read shows another state starts the next round, which makes the copy at the line record's descendant — tests/release_zit/remote_races.rs::failed_push_with_changed_read_retries_at_record_descendant
- A push answered with only atomic collateral refusals is read back, and an unchanged remote is PushFailed with the words atomic push failed — tests/release_zit/remote_races.rs::atomic_collateral_without_stale_reads_before_reporting_failure
- A push answered with only atomic collateral refusals after the record moves to a pin descendant starts the next round and makes the missing candidate at its pin — tests/release_zit/remote_races.rs::atomic_collateral_with_changed_read_retries_at_record_descendant

## releases

- Return RefMissing naming the full origin ref when the origin branch is absent — tests/release_zit/discovery.rs::discovery_names_the_missing_origin_ref
- Answer the policy commit at the origin branch's tip — tests/release_zit/discovery.rs::discovery_orders_versions_and_marks_only_the_record_whole
- List the lines found newest version first, whole only when the record holds every role's branch — tests/release_zit/discovery.rs::discovery_orders_versions_and_marks_only_the_record_whole
- Give no id for a branch the store lacks — tests/release_zit/discovery.rs::discovery_orders_versions_and_marks_only_the_record_whole
- Say whether a copy holds the record's id only when both commits are here, else none, fetching nothing and writing no ref — tests/release_zit/discovery.rs::discovery_reports_holds_record_only_when_objects_are_here_without_fetching
- List each version a branch name gives once, by number, newest first, and none for other names — src/release/steps/line_versions_tests.rs::line_versions_lists_each_version_a_name_gives_newest_first
- Match a name to a template only with decimal numbers, no leading zeros, a repeated number equal and no overflow — src/release/policy/parse_line_name_tests.rs::parse_line_name_rows
- Refuse a policy that fails its checks with BadPolicy, as add_release does — src/release/policy/decode_release_policy_tests.rs::decode_release_policy_rows

## release_sample

- Give develop-candidate as a policy with develop and candidate roles publishing to origin — src/release/policy/release_sample_tests.rs::release_sample_rows["develop-candidate"]
- Give develop-only as a policy with the develop role alone — src/release/policy/release_sample_tests.rs::release_sample_rows["develop-only"]
- Give None for any other name — src/release/policy/release_sample_tests.rs::release_sample_rows["develop"]

## release_sample_names

- List develop-candidate then develop-only — src/release/policy/release_sample_names_tests.rs::release_sample_names_rows

## pinned_next_lines

- Word a role kept from an unfinished plan with its id and time — src/release/plan/pinned_next_lines_tests.rs::pinned_next_lines_gives_each_role_its_wording
- Word a role taken from the line record with no plan logged — src/release/plan/pinned_next_lines_tests.rs::pinned_next_lines_gives_each_role_its_wording
- Word a role adopted from the local copy with no plan logged — src/release/plan/pinned_next_lines_tests.rs::pinned_next_lines_gives_each_role_its_wording
- Word a role whose computed id is new in this run "starts at <id>, new in this run: no earlier id was found", a role given by --from "takes <id> from --from", and a Feature or Major role at base's id "takes <id> from <base>" — src/release/plan/pinned_next_lines_tests.rs::pinned_next_lines_gives_each_role_its_wording
- Word each role of a plan kept after a failed push — tests/release_zit/retry.rs::unfinished_plan_stays_pinned_after_base_moves
- Word an adopted role and a role starting at base — tests/release_zit/retry.rs::adoption_without_a_plan_names_the_local_and_base_ids

## settled_starts

- Keep a role named by --from Given and a defaulted role at its default's own source — src/release/plan/settled_starts_tests.rs::settled_starts_are_the_ids_known_before_any_branch_is_read["a role named by --from is Given; a defaulted role keeps its default's source"]
- Give a role the plan lacks base's id with base as its source when its default starts at base — src/release/plan/settled_starts_tests.rs::settled_starts_are_the_ids_known_before_any_branch_is_read["a role the plan lacks starts at base when its default does"]

## after_publish_settling

- Move a publishing zone that already holds its published squash below the merge base as any other zone, writing no record deletes, and move the others — tests/after_publish_zit/zone_holds_its_squash.rs::after_publish_settling_moves_a_publisher_that_already_holds_its_squash
- Refuse with NoSquashOf when no zone squash of the publishing zone sits on origin's first-parent line, a request squash never counting — tests/after_publish_zit/zone_holds_its_squash.rs::after_publish_refuses_a_publisher_with_no_squash_below_the_base

## after_publish_pausing

- Move a publishing zone that already holds its published squash below the merge base as any other zone, writing no record deletes and pausing none — tests/after_publish_zit/zone_holds_its_squash.rs::after_publish_pausing_moves_a_publisher_that_already_holds_its_squash

## resolve_zone_replay

- Continue a paused zone replay only over the paused commit's first-parent line (join's continue_line), answering the commits left out as not_replayed on Moved or Paused — tests/after_publish_zit/bridge_continue.rs::resolve_zone_replay_continues_only_the_first_parent_line
- A retry after a failed zone move answers Moved with not_replayed empty and the state file keeps no not_replayed list — tests/after_publish_zit/bridge_continue.rs::resolve_zone_replay_retry_after_failed_move_answers_empty_not_replayed
- Refuse a pause off that line with ZoneResolveError::Join(PausedOffLine), leaving the state file, folder files and zone ref unchanged — tests/after_publish_zit/bridge_continue.rs::resolve_zone_replay_refuses_off_line_pause_and_fresh_replay_recovers
- Refuse a second pause on the same file while the folder's file holds markers, leaving the state file and zone ref unchanged — tests/after_publish_zit/resolving.rs::resolve_zone_replay_second_conflict_on_same_file_refuses_markers
- Refuse a second pause on a different file while the folder's file holds markers, leaving the state file and zone ref unchanged — tests/after_publish_zit/resolving.rs::resolve_zone_replay_second_conflict_on_different_file_refuses_markers
- Commit the folder's clean bytes when the caller's tree holds markers — tests/after_publish_zit/resolving.rs::resolve_zone_replay_clean_folder_overrides_marked_caller_tree
- Commit the folder's bytes when the caller's tree holds other bytes — tests/after_publish_zit/resolving.rs::resolve_zone_replay_clean_folder_overrides_other_caller_bytes
- Commit a deletion when the folder lacks a file the caller's tree holds — tests/after_publish_zit/resolving.rs::resolve_zone_replay_deleted_folder_file_overrides_caller_tree
- Refuse markers on every run until the folder is clean, then move the zone with the clean bytes — tests/after_publish_zit/resolving.rs::resolve_zone_replay_repeated_marked_refusals_then_clean_resolution

## folder_answered_tree

- Answer the caller's tree unchanged when the folder's bytes equal its blob — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["equal bytes keep the tree"]
- Take the folder's bytes where they differ from the tree's — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["different bytes take the folder's"]
- Keep the executable kind the tree holds, with the folder's bytes — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["an executable entry keeps its kind"]
- Remove a path the folder lacks — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a path the folder lacks is removed"]
- Add a folder file the tree lacks — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a path the tree lacks is added"]
- Leave the tree's entry where the folder holds a folder — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a folder is skipped"]
- Keep a link whose target is the tree's — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a link with the tree's target is kept"]
- Refuse a link the tree holds with another target, saying so — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a link with another target is refused"]
- Keep a link whose target, read with / as git reads it, is the tree's — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a link with a slashed target is kept"]
- Refuse a link whose slashed target differs from the tree's, saying so — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a link with another slashed target is refused"]
- Keep a link read back with \ on Windows whose target the tree holds with / — src/after_publish/folder_answered_tree_tests.rs::keeps_a_link_read_back_with_backslashes
- Refuse a link on Windows whose blob holds \, as git for Windows reads it back with / — src/after_publish/folder_answered_tree_tests.rs::refuses_a_link_whose_blob_holds_backslashes
- Keep a link whose non-UTF-8 target's raw bytes equal the tree's on Unix — src/after_publish/folder_answered_tree_tests.rs::keeps_a_link_whose_non_utf8_target_equals_its_blob
- Refuse a folder link where the tree holds no link — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["a link the tree lacks is refused"]
- Remove a held path whose file is gone before its read — src/after_publish/folder_answered_tree_tests.rs::answers_a_file_gone_before_its_read_as_absent["a held file is removed"]
- Leave an unheld path absent when its file is gone before its read — src/after_publish/folder_answered_tree_tests.rs::answers_a_file_gone_before_its_read_as_absent["an unheld file stays absent"]
- Add an executable folder file the tree lacks as a plain file — src/after_publish/folder_answered_tree_tests.rs::answers_each_file_from_the_folder["an executable the tree lacks is added as a file"]
