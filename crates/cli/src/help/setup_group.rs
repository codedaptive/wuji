use super::{HelpEntry, HelpGroup, LANDING_ROW_NAME, OPERATOR_ROW_NAME};

const INSTALL_TERM: &str = "install, uninstall";
const INSTALL_LINE: &str = "place ccwuji and offer skill wiring; remove what install placed";

pub const SETUP_GROUP: HelpGroup = HelpGroup {
    key: "setup",
    heading: "Setup",
    entries: &[
        HelpEntry { name: "install", term: INSTALL_TERM, line: INSTALL_LINE },
        HelpEntry { name: "uninstall", term: INSTALL_TERM, line: INSTALL_LINE },
        HelpEntry {
            name: "config-relocate",
            term: "config-relocate",
            line: "copy wuji/config.toml to .code-chi/wuji.toml without changing the source",
        },
        HelpEntry {
            name: "uninit",
            term: "uninit",
            line: "take Wuji out of this repository: the guard, its folders, branches, refs and state; refuses while any of them holds work found nowhere else",
        },
        HelpEntry { name: "help", term: "help [<verb>]", line: "this list, or one verb's usage" },
        HelpEntry {
            name: OPERATOR_ROW_NAME,
            term: OPERATOR_ROW_NAME,
            line: "the operator's flow: checkouts, joins, publishing and recovery",
        },
        HelpEntry {
            name: LANDING_ROW_NAME,
            term: LANDING_ROW_NAME,
            line: "the zone and landing flow, until it leaves",
        },
        HelpEntry { name: "--version", term: "--version", line: "the version and the commit" },
    ],
};
