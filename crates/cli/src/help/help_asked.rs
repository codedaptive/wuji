//! help_asked: whether a command line asks for help, and for which topic.

use super::{find_help_entry, scan_help_words, HelpRequest, HelpTopic};

pub fn help_asked(argv: &[String]) -> Option<HelpRequest> {
    let scan = scan_help_words(argv);
    let topic = match (scan.words.as_slice(), scan.flagged) {
        (["help"], true) => find_help_entry("help").map(|(group, entry)| HelpTopic::Verb(group, entry))?,
        (["help"], false) => HelpTopic::Program,
        (["help", "operator"], _) => HelpTopic::Operator,
        (["help", verb], _) => find_help_entry(verb)
            .map_or_else(|| HelpTopic::Unknown((*verb).to_string()), |(group, entry)| HelpTopic::Verb(group, entry)),
        (["help", ..], _) => HelpTopic::TooMany,
        ([], true) => HelpTopic::Program,
        ([verb, ..], true) => find_help_entry(verb).map(|(group, entry)| HelpTopic::Verb(group, entry))?,
        _ => return None,
    };
    Some(HelpRequest { json: scan.json, topic })
}
