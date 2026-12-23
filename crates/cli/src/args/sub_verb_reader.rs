use super::{evidence_sub_verb, folder_sub_verb, guard_sub_verb, zone_sub_verb};

type SubVerbRefusal = fn(&[String]) -> Option<String>;

pub fn sub_verb_reader(verb: &str) -> Option<SubVerbRefusal> {
    match verb {
        "evidence" => Some(|rest| evidence_sub_verb(rest).err()),
        "folder" => Some(|rest| folder_sub_verb(rest).err()),
        "guard" => Some(|rest| guard_sub_verb(rest).err()),
        "zone" => Some(|rest| zone_sub_verb(rest).err()),
        _ => None,
    }
}
