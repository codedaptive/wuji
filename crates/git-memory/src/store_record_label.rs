use crate::store::Store;
use wuji_types::OperationLabel;

impl Store {
    pub(crate) fn record_label(&mut self, label: Option<&OperationLabel>) {
        if let Some(label) = label {
            self.labels.push(label.clone());
        }
    }
}
