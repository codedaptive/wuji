use verbs::context::{folder_record_of, FolderContext};
use verbs::folder::folder_error_report;
use verbs::report::Report;
use wuji_types::FolderRecord;

pub(crate) fn record_for_verb<'a>(verb: &str, folder: &'a FolderContext) -> Result<&'a FolderRecord, Report> {
    folder_record_of(folder)
        .map_err(|error| Report { verb: verb.to_string(), ..folder_error_report(verb, &error) })
}
