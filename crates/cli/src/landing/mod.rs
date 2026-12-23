//! The cli's words for land's refusals and failures, shared by the landing verbs: squash's, would-merge's, land's,
//! the landing state file's, back-out's, publish's and withdraw's, ccwuji squash's when a commit hook refused or
//! left an unreadable message, and ccwuji squash --fix's and --without's; the squash those verbs read, named by its
//! commit or by the change ID its squash ref carries; the landing batch land and publish read, and the members of
//! it landed on a resolution, which publish reads; the check that a zone word is a zone the config names; and the
//! evidence rule's words: land's and publish's evidence refusals, and the
//! line that the rule requires nothing; the op log's failure report, which names git's failure in the op log; a
//! protected ref's refusal; the refusal of a ref that does not exist, before anything was written; publish's
//! recorded answer, a push the op log did not record told apart, and the plain publish both name as their next step;
//! and the refusal of a remote behind or diverged from the local origin branch, shared by publish and publish-hotfix.

mod change_conflict_next;
mod evidence_names_text;
mod evidence_refusal;
mod evidence_refusal_report;
mod git_failure_line;
mod hooked_squash_error_report;
mod hotfix_refusal_words;
mod join_error_report;
mod known_zone;
mod land_error_report;
mod landing_refusal;
mod landing_state_error_report;
mod no_evidence_required;
mod no_rule_next;
mod no_rule_set;
mod oplog_failure_report;
mod pick_squash_ref;
mod protected_refusal;
mod publish_again;
mod publish_error_report;
mod publish_recorded_error_report;
mod push_refusal_words;
mod read_batch;
mod read_resolutions;
mod ref_missing_refusal;
mod remote_stand_refusal;
mod resolve_squash;
mod squash_error_report;
mod squash_name;
mod squash_part_error_report;
mod squash_pick;
mod squash_pick_report;
mod squash_request_error_report;
mod with_no_evidence_required;
mod withdraw_error_report;

#[cfg(test)]
mod change_conflict_next_tests;
#[cfg(test)]
mod evidence_names_text_tests;
#[cfg(test)]
mod evidence_refusal_report_tests;
#[cfg(test)]
mod git_failure_line_tests;
#[cfg(test)]
mod hooked_squash_error_report_tests;
#[cfg(test)]
mod hotfix_refusal_words_tests;
#[cfg(test)]
mod join_error_report_tests;
#[cfg(test)]
mod known_zone_tests;
#[cfg(test)]
mod land_error_report_tests;
#[cfg(test)]
mod landing_refusal_tests;
#[cfg(test)]
mod landing_state_error_report_tests;
#[cfg(test)]
mod oplog_failure_report_tests;
#[cfg(test)]
mod pick_squash_ref_tests;
#[cfg(test)]
mod protected_refusal_tests;
#[cfg(test)]
mod publish_again_tests;
#[cfg(test)]
mod publish_error_report_tests;
#[cfg(test)]
mod publish_recorded_error_report_tests;
#[cfg(test)]
mod push_refusal_words_tests;
#[cfg(test)]
mod ref_missing_refusal_tests;
#[cfg(test)]
mod remote_stand_refusal_tests;
#[cfg(test)]
mod squash_error_report_tests;
#[cfg(test)]
mod squash_part_error_report_tests;
#[cfg(test)]
mod squash_pick_report_tests;
#[cfg(test)]
mod squash_request_error_report_tests;
#[cfg(test)]
mod with_no_evidence_required_tests;
#[cfg(test)]
mod withdraw_error_report_tests;

pub(crate) use change_conflict_next::CHANGE_CONFLICT_NEXT;
pub(crate) use evidence_names_text::evidence_names_text;
pub(crate) use evidence_refusal::EvidenceRefusal;
pub(crate) use evidence_refusal_report::evidence_refusal_report;
pub(crate) use git_failure_line::git_failure_line;
pub(crate) use hooked_squash_error_report::hooked_squash_error_report;
pub(crate) use hotfix_refusal_words::hotfix_refusal_words;
pub(crate) use join_error_report::join_error_report;
pub(crate) use known_zone::known_zone;
pub(crate) use land_error_report::land_error_report;
pub(crate) use landing_state_error_report::landing_state_error_report;
pub(crate) use no_evidence_required::NO_EVIDENCE_REQUIRED;
pub(crate) use no_rule_next::NO_RULE_NEXT;
pub(crate) use no_rule_set::NO_RULE_SET;
pub(crate) use oplog_failure_report::oplog_failure_report;
pub(crate) use pick_squash_ref::pick_squash_ref;
pub(crate) use protected_refusal::protected_refusal;
pub(crate) use publish_again::PUBLISH_AGAIN;
pub(crate) use publish_error_report::publish_error_report;
pub(crate) use publish_recorded_error_report::publish_recorded_error_report;
pub(crate) use push_refusal_words::push_refusal_words;
pub(crate) use read_batch::read_batch;
pub(crate) use read_resolutions::read_resolutions;
pub(crate) use ref_missing_refusal::ref_missing_refusal;
pub(crate) use remote_stand_refusal::remote_stand_refusal;
pub(crate) use resolve_squash::resolve_squash;
pub(crate) use squash_error_report::squash_error_report;
pub(crate) use squash_name::SquashName;
pub(crate) use squash_part_error_report::squash_part_error_report;
pub(crate) use squash_pick::SquashPick;
pub(crate) use squash_pick_report::squash_pick_report;
pub(crate) use squash_request_error_report::squash_request_error_report;
pub(crate) use with_no_evidence_required::with_no_evidence_required;
pub(crate) use withdraw_error_report::withdraw_error_report;

pub(crate) use landing_refusal::landing_refusal;
