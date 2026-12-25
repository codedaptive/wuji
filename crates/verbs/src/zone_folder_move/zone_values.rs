use wuji_types::{Oid, OpPhase, OpRecord, RefMove};

pub fn zone_values(records: &[OpRecord], zone_ref: &str, tip: &Oid) -> Vec<Oid> {
    let mut values = vec![tip.clone()];
    let moves = records.iter().rev().filter(|record| is_done(record.phase)).flat_map(|record| &record.moves);
    for one in moves.filter(|one: &&RefMove| one.refname == zone_ref) {
        for value in std::iter::once(&one.new).chain(one.old.as_ref()) {
            if !values.contains(value) {
                values.push(value.clone());
            }
        }
    }
    values
}

fn is_done(phase: OpPhase) -> bool {
    match phase {
        OpPhase::Done => true,
        OpPhase::Intent | OpPhase::Failed => false,
    }
}
