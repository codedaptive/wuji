use wuji_types::OpRecord;

pub fn squash_part_refs_joined(record: &OpRecord, joiner: &str) -> String {
    record.moves.iter().take(2).map(|m| m.refname.as_str()).collect::<Vec<_>>().join(joiner)
}
