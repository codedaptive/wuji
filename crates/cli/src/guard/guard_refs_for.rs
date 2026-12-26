use verbs::config::Config;
use verbs::report::Report;
use wuji_types::LandRefs;

pub fn guard_refs_for(config: &Config, verb: &str) -> Result<LandRefs, Report> {
    Ok(LandRefs {
        origin_branch: config.require_origin_branch(verb)?.to_string(),
        integration_branch: config.require_integration_branch(verb)?.to_string(),
        remote: config.require_remote(verb)?.to_string(),
    })
}
