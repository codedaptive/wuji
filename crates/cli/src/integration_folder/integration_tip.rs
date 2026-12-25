//! integration_tip: the integration branch's tip, read by land, publish and publish-hotfix around land's call.
//! No sibling test: it only runs git (read_ref); integration_tip_answer_tests covers its decisions. The integration
//! tests crates/cli/tests/land_runs/land_flow/no_integration.rs, the other land_flow tests and
//! crates/cli/tests/land_runs/run_publish_tests.rs reach it through the binary.

use gitio::Git;
use wuji_api::GitRefs;
use wuji_types::Oid;

use super::{integration_tip_answer, TipRead};
use verbs::report::Report;

/// refs/heads/<integration>'s tip. A missing branch read BeforeWrite is refused (exit 3) naming the ref; one read
/// AfterWrite, or a ref git cannot read, is `verb`'s failure (exit 5): "git could not read the integration branch
/// <integration>".
pub fn integration_tip(git: &Git, verb: &str, integration: &str, when: TipRead) -> Result<Oid, Report> {
    integration_tip_answer(git.read_ref(&format!("refs/heads/{integration}")), verb, integration, when)
}
