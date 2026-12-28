use wuji_types::{LandRefs, PublishAnswer, PublishJudged};

use crate::landing::remote_stand_refusal;
use verbs::report::Report;

const VERB: &str = "publish";
const STILL: &str = "nothing was pushed or moved; the landing is still in flight";
const CATCH_UP: &str =
    "ccwuji publish --catch-up --actor <name>, to push them with this batch, once they are meant for the remote";
const DECIDE: &str = "decide which line stands (Wuji moves origin only forward), then ccwuji publish --actor <name>";

pub fn remote_stand_report(judged: PublishJudged, refs: &LandRefs) -> Result<(PublishAnswer, bool), Report> {
    match judged {
        PublishJudged::Published { origin, pushed } => Ok((PublishAnswer::Published { origin }, pushed)),
        PublishJudged::OriginMoved { found } => Ok((PublishAnswer::OriginMoved { found }, false)),
        PublishJudged::NothingToPublish => Ok((PublishAnswer::NothingToPublish, false)),
        PublishJudged::RemoteBehind { found, expected } => {
            Err(remote_stand_refusal(VERB, refs, found.as_ref(), &expected, false, STILL, CATCH_UP))
        }
        PublishJudged::RemoteDiverged { found, expected } => {
            Err(remote_stand_refusal(VERB, refs, Some(&found), &expected, true, STILL, DECIDE))
        }
    }
}
