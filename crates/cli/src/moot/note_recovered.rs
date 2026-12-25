use verbs::report::Report;
use wuji_types::OpRecord;

use super::RECOVERED;

pub fn note_recovered<T>((answer, records): (Result<T, Report>, Vec<OpRecord>)) -> Result<T, Report> {
    if let Ok(mut recovered) = RECOVERED.lock() {
        recovered.extend(records);
    }
    answer
}
