use super::{find_help_entry, scan_help_words, HelpRequest, HelpTopic};

pub fn help_asked(argv: &[String]) -> Option<HelpRequest> {
    let scan = scan_help_words(argv);
    let topic = match (scan.words.as_slice(), scan.flagged) {
        (["help"], true) => find_help_entry("help").map(HelpTopic::Verb)?,
        (["help"], false) => HelpTopic::Program,
        (["help", "operator"], _) => HelpTopic::Operator,
        (["help", "landing"], _) => HelpTopic::Landing,
        (["help", verb], _) => find_help_entry(verb)
            .map_or_else(|| HelpTopic::Unknown((*verb).to_string()), HelpTopic::Verb),
        (["help", ..], _) => HelpTopic::TooMany,
        ([], true) => HelpTopic::Program,
        ([verb, ..], true) => find_help_entry(verb).map(HelpTopic::Verb)?,
        _ => return None,
    };
    Some(HelpRequest { json: scan.json, topic })
}
