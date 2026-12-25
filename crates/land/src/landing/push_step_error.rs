use wuji_types::PublishError;

#[derive(Debug)]
pub(crate) enum PushStepError {
    Publish(PublishError),
    NotRecorded { op_id: String, pushed: bool },
}
