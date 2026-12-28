use crate::args::{sub_verb_reader, ParsedArgs};

pub(crate) fn floor_command(args: &ParsedArgs) -> String {
    let verb = args.verb.name;
    match sub_verb_reader(verb).and(args.rest.first()) {
        Some(sub) => format!("{verb} {sub}"),
        None => verb.to_string(),
    }
}
