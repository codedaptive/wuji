use wuji_api::LogOps;

use super::Teardown;

pub(crate) fn name_set_aside<L: LogOps + ?Sized>(log: &L, folders: Vec<Teardown>) -> Vec<Teardown> {
    folders
        .into_iter()
        .map(|folder| match folder.gone {
            None => Teardown {
                set_aside: Some(log.new_op_id()),
                ..folder
            },
            Some(_) => folder,
        })
        .collect()
}
