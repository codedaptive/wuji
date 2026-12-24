use wuji_types::PushRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PushPlan {
    pub push: Vec<(String, PushRef)>,
    pub unchanged: Vec<String>,
}
