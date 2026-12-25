use crate::PublishError;

#[derive(Debug)]
pub enum PublishRecordedError {
    Publish(PublishError),
    PushNotRecorded { op_id: String, pushed: bool },
}
