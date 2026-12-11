//! landing: land a squash on integration under the repository's evidence rule (land_batch_checked_settling, which
//! also settles receipt paths: further squashes append as the batch's next members; its twin
//! land_batch_checked_with_resolution lands a conflicting squash on a commit resolving the conflict), commit named paths of the
//! integration folder onto it (commit_files_with_commit_hooks, with the pre-commit and commit-msg hooks run), back it
//! out (back_out, or back_out_batch for the batch answer: the whole batch goes) and publish it under that rule
//! (publish_with_push_judged_recorded, through publish_judging: one push for the
//! batch, carrying the batch's evidence refs, with a remote found away from expected judged first), with the landing
//! state `<common>/wuji/landing.json` that land_batch_with_target and commit_files_with_commit_hooks write before their ops
//! and back_out and publish_with_gate read, and would_merge_with_settling (a squash and further squashes merged in
//! order onto integration, as successive landings would, receipt paths settled), read_landing_status (the landing in
//! flight and whether its publish push intent is open, for status), read_landing_batch (the batch's members in
//! landing order) and read_landing_resolutions (the batch's members that landed on a resolution, with their
//! resolution commits).
//! Past 150 lines: this is the folder's bridge, one line per file it declares or exports.

mod advance_origin;
mod apply_land_op;
mod back_out;
mod back_out_answer;
mod back_out_batch;
mod back_out_onto;
mod back_out_step;
mod batch_back_out_answer;
mod batch_land_answer;
mod batch_member;
mod batch_members;
mod checked_publish;
mod commit_files_answer;
mod commit_files_error;
mod commit_files_error_display;
mod commit_files_error_source;
mod commit_files_start;
mod commit_files_with_commit_hooks;
mod decide_back_out;
mod decide_commit_files;
mod decide_landing;
mod decide_publish;
mod decide_refused_push;
mod decide_remote_stand;
mod decode_landing_state;
mod encode_landing_state;
mod evidence_gate;
mod evidence_pushes;
mod fetch_evidence;
mod fetch_origin;
mod finish_publish;
mod first_evidence_gap;
mod hooked_commit_files_commit_error;
mod hooked_commit_files_commit_error_from;
mod hooked_commit_files_commit_error_from_failure;
mod integration_op;
mod is_fast_forward;
mod judge_remote;
mod land_batch_checked_settling;
mod land_batch_checked_with_resolution;
mod land_batch_with;
mod land_batch_with_target;
mod land_error;
mod land_error_display;
mod land_error_source;
mod land_evidence_gate;
mod landing_applied;
mod landing_member;
mod landing_resolutions;
mod landing_message;
mod landing_name;
mod landing_request;
mod landing_requests;
mod landing_state;
mod landing_state_error;
mod landing_state_error_display;
mod landing_state_error_source;
mod landing_state_member;
mod landing_state_members;
mod landing_state_path;
mod landing_status;
mod landing_step;
mod landing_target;
mod landing_target_for;
mod make_landing_target;
mod open_push_intent;
mod open_push_intent_display;
mod open_push_intent_of;
mod outside_conflicts;
mod publish_answer;
mod publish_error;
mod publish_error_display;
mod publish_error_source;
mod publish_gate;
mod publish_judged;
mod publish_judging;
mod publish_outcome;
mod publish_push_key;
mod publish_push_op;
mod publish_recorded_error;
mod publish_recorded_error_display;
mod publish_recorded_error_from_push_step;
mod publish_recorded_error_source;
mod publish_step;
mod publish_with_gate;
mod publish_with_push_judged_recorded;
mod push_intent_close;
mod push_intent_state;
mod push_key_moves_to;
mod push_landed;
mod push_landing;
mod push_moving;
mod push_refusal;
mod push_result;
mod push_step_error;
mod push_step_error_from;
mod read_commit_files_start;
mod read_judged_remote;
mod read_landing_batch;
mod read_landing_requests;
mod read_landing_resolutions;
mod read_landing_state;
mod read_landing_status;
mod read_push_intent;
mod read_resolved_landing_state;
mod record_integration_commit;
mod remote_origin;
mod remote_stand;
mod remove_landing_state;
mod resolution;
mod resolution_pairs;
mod resolution_values;
mod resolve_landing_state;
mod resolved_land_answer;
mod resolved_land_answer_from;
mod resolved_target;
mod settle_push_intent;
mod squash_zone;
mod would_merge_step;
mod would_merge_with_settling;
mod would_merge_with_answer;
mod write_landing_state;
mod zone_in_batch;

#[cfg(test)]
mod batch_members_tests;
#[cfg(test)]
mod commit_files_error_display_tests;
#[cfg(test)]
mod commit_files_error_source_tests;
#[cfg(test)]
mod decide_back_out_tests;
#[cfg(test)]
mod decide_commit_files_tests;
#[cfg(test)]
mod decide_landing_tests;
#[cfg(test)]
mod decide_publish_tests;
#[cfg(test)]
mod decide_refused_push_tests;
#[cfg(test)]
mod decide_remote_stand_tests;
#[cfg(test)]
mod decode_landing_state_tests;
#[cfg(test)]
mod encode_landing_state_tests;
#[cfg(test)]
mod first_evidence_gap_tests;
#[cfg(test)]
mod hooked_commit_files_commit_error_from_failure_tests;
#[cfg(test)]
mod hooked_commit_files_commit_error_from_tests;
#[cfg(test)]
mod is_fast_forward_tests;
#[cfg(test)]
mod land_error_display_tests;
#[cfg(test)]
mod land_error_source_tests;
#[cfg(test)]
mod landing_applied_tests;
#[cfg(test)]
mod landing_resolutions_tests;
#[cfg(test)]
mod landing_name_tests;
#[cfg(test)]
mod landing_requests_tests;
#[cfg(test)]
mod landing_state_error_display_tests;
#[cfg(test)]
mod landing_state_error_source_tests;
#[cfg(test)]
mod landing_state_member_tests;
#[cfg(test)]
mod landing_state_members_tests;
#[cfg(test)]
mod landing_state_path_tests;
#[cfg(test)]
mod open_push_intent_display_tests;
#[cfg(test)]
mod open_push_intent_of_tests;
#[cfg(test)]
mod outside_conflicts_tests;
#[cfg(test)]
mod publish_error_display_tests;
#[cfg(test)]
mod publish_error_source_tests;
#[cfg(test)]
mod publish_push_key_tests;
#[cfg(test)]
mod publish_recorded_error_display_tests;
#[cfg(test)]
mod publish_recorded_error_from_push_step_tests;
#[cfg(test)]
mod publish_recorded_error_source_tests;
#[cfg(test)]
mod push_intent_close_tests;
#[cfg(test)]
mod push_key_moves_to_tests;
#[cfg(test)]
mod push_refusal_tests;
#[cfg(test)]
mod resolution_pairs_tests;
#[cfg(test)]
mod resolve_landing_state_tests;
#[cfg(test)]
mod would_merge_step_tests;
#[cfg(test)]
mod zone_in_batch_tests;

pub use back_out::back_out;
pub use back_out_answer::BackOutAnswer;
pub use back_out_batch::back_out_batch;
pub use batch_back_out_answer::BatchBackOutAnswer;
pub use batch_land_answer::BatchLandAnswer;
pub use batch_member::BatchMember;
pub use checked_publish::CheckedPublish;
pub use commit_files_answer::CommitFilesAnswer;
pub use commit_files_error::CommitFilesError;
pub use commit_files_with_commit_hooks::commit_files_with_commit_hooks;
pub use hooked_commit_files_commit_error::HookedCommitFilesCommitError;
pub use land_batch_checked_settling::land_batch_checked_settling;
pub use land_batch_checked_with_resolution::land_batch_checked_with_resolution;
pub use land_error::LandError;
pub use landing_state_error::LandingStateError;
pub use landing_status::LandingStatus;
pub use open_push_intent::OpenPushIntent;
pub use publish_answer::PublishAnswer;
pub use publish_error::PublishError;
pub use publish_judged::PublishJudged;
pub use publish_outcome::PublishOutcome;
pub use publish_recorded_error::PublishRecordedError;
pub use publish_with_push_judged_recorded::publish_with_push_judged_recorded;
pub use read_landing_batch::read_landing_batch;
pub use landing_request::LandingRequest;
pub use read_landing_requests::read_landing_requests;
pub use read_landing_resolutions::read_landing_resolutions;
pub use read_landing_status::read_landing_status;
pub use resolved_land_answer::ResolvedLandAnswer;
pub use would_merge_with_settling::would_merge_with_settling;
pub use would_merge_with_answer::WouldMergeWith;

pub(crate) use advance_origin::advance_origin;
pub(crate) use apply_land_op::apply_land_op;
pub(crate) use back_out_onto::back_out_onto;
pub(crate) use back_out_step::BackOutStep;
pub(crate) use batch_members::batch_members;
pub(crate) use commit_files_start::CommitFilesStart;
pub(crate) use decide_back_out::decide_back_out;
pub(crate) use decide_commit_files::decide_commit_files;
pub(crate) use decide_landing::decide_landing;
pub(crate) use decide_publish::decide_publish;
pub(crate) use decide_refused_push::decide_refused_push;
pub(crate) use decide_remote_stand::decide_remote_stand;
pub(crate) use decode_landing_state::decode_landing_state;
pub(crate) use encode_landing_state::encode_landing_state;
pub(crate) use evidence_gate::evidence_gate;
pub(crate) use evidence_pushes::evidence_pushes;
pub(crate) use fetch_evidence::fetch_evidence;
pub(crate) use fetch_origin::fetch_origin;
pub(crate) use finish_publish::finish_publish;
pub(crate) use first_evidence_gap::first_evidence_gap;
pub(crate) use integration_op::integration_op;
pub(crate) use is_fast_forward::is_fast_forward;
pub(crate) use judge_remote::judge_remote;
pub(crate) use land_batch_with::land_batch_with;
pub(crate) use land_batch_with_target::land_batch_with_target;
pub(crate) use land_evidence_gate::land_evidence_gate;
pub(crate) use landing_applied::landing_applied;
pub(crate) use landing_member::LandingMember;
pub(crate) use landing_resolutions::landing_resolutions;
pub(crate) use landing_name::landing_name;
pub(crate) use landing_requests::landing_requests;
pub(crate) use landing_message::landing_message;
pub(crate) use landing_state::LandingState;
pub(crate) use landing_state_path::landing_state_path;
pub(crate) use landing_step::LandingStep;
pub(crate) use landing_target::LandingTarget;
pub(crate) use landing_target_for::landing_target_for;
pub(crate) use make_landing_target::make_landing_target;
pub(crate) use open_push_intent_of::open_push_intent_of;
pub(crate) use outside_conflicts::outside_conflicts;
pub(crate) use publish_gate::PublishGate;
pub(crate) use publish_judging::publish_judging;
pub(crate) use publish_push_key::publish_push_key;
pub(crate) use publish_push_op::publish_push_op;
pub(crate) use publish_step::PublishStep;
pub(crate) use publish_with_gate::publish_with_gate;
pub(crate) use push_intent_close::push_intent_close;
pub(crate) use push_intent_state::PushIntentState;
pub(crate) use push_key_moves_to::push_key_moves_to;
pub(crate) use push_landed::push_landed;
pub(crate) use push_landing::push_landing;
pub(crate) use push_moving::push_moving;
pub(crate) use push_refusal::push_refusal;
pub(crate) use push_result::PushResult;
pub(crate) use push_step_error::PushStepError;
pub(crate) use read_commit_files_start::read_commit_files_start;
pub(crate) use read_judged_remote::read_judged_remote;
pub(crate) use read_landing_state::read_landing_state;
pub(crate) use read_push_intent::read_push_intent;
pub(crate) use read_resolved_landing_state::read_resolved_landing_state;
pub(crate) use record_integration_commit::record_integration_commit;
pub(crate) use remote_origin::remote_origin;
pub(crate) use remote_stand::RemoteStand;
pub(crate) use remove_landing_state::remove_landing_state;
pub(crate) use resolution::Resolution;
pub(crate) use resolution_pairs::resolution_pairs;
pub(crate) use resolution_values::resolution_values;
pub(crate) use resolve_landing_state::resolve_landing_state;
pub(crate) use resolved_target::resolved_target;
pub(crate) use settle_push_intent::settle_push_intent;
pub(crate) use squash_zone::squash_zone;
pub(crate) use would_merge_step::would_merge_step;
pub(crate) use write_landing_state::write_landing_state;
pub(crate) use zone_in_batch::zone_in_batch;
