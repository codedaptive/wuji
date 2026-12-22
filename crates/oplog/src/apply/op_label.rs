use wuji_types::OperationLabel;

use super::WUJI_OP_ENV;

pub fn op_label(op_id: &str) -> OperationLabel {
    OperationLabel {
        name: WUJI_OP_ENV.to_string(),
        value: op_id.to_string(),
    }
}
