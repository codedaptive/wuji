//! The evidence rule the fixtures' config holds (`--require-none`, written through support's write_fixture_config):
//! setup passes it to land's checked entries, as the cli passes the config's rule; `None` would answer NoRule.

/// Both lists empty: nothing is required to land or to publish.
pub fn require_none_rule() -> wuji_types::EvidenceRule {
    wuji_types::EvidenceRule { land: vec![], publish: vec![] }
}
