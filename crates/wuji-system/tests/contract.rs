// codechi:test zit
mod support;

fn fresh() -> support::Owner {
    support::Owner::fresh()
}

wuji_api::contract_cases!(file_system, fresh);
wuji_api::contract_cases!(runner, fresh);
