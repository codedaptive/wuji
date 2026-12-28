use verbs::config::Config;

pub(crate) fn keep_held_values(config: &mut Config, held: &Config) {
    config.evidence = held.evidence.clone();
    config.merge = held.merge.clone();
    config.join_wait_seconds = held.join_wait_seconds;
    config.moot = config.moot.or(held.moot);
    if config.receipts.is_none() {
        config.receipts = held.receipts.clone();
    }
    for (value, held) in [
        (&mut config.origin_branch, &held.origin_branch),
        (&mut config.integration_branch, &held.integration_branch),
        (&mut config.remote, &held.remote),
        (&mut config.checkpoint_remote, &held.checkpoint_remote),
    ] {
        if value.is_none() {
            value.clone_from(held);
        }
    }
}
