use super::{IdSource, PinnedNext};

pub fn pinned_next_lines(next: &PinnedNext) -> Vec<String> {
    next.from
        .iter()
        .map(|pin| {
            let (role, id) = (&pin.role, &pin.id);
            match &pin.source {
                IdSource::UnfinishedPlan { at } => format!("{role} keeps {id} from the unfinished plan of {at}"),
                IdSource::LineRecord => {
                    format!("{role} takes {id} from the line record: no plan for this line is logged in this clone")
                }
                IdSource::LocalCopy => {
                    format!("{role} adopts {id} from the local copy: no plan for this line is logged in this clone")
                }
                IdSource::Given => format!("{role} takes {id} from --from"),
                IdSource::Base { branch } => format!("{role} takes {id} from {branch}"),
                IdSource::NewInRun => format!("{role} starts at {id}, new in this run: no earlier id was found"),
            }
        })
        .collect()
}
