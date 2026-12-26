// codechi:test zut
use crate::GitRefs;
use std::cell::RefCell;
use wuji_types::{GitError, Oid, OperationLabel, RefUpdate, UpdateRefsOutcome};

pub(crate) struct RefsStandIn {
    pub refs: Vec<(String, Oid)>,
    pub read_error: Option<GitError>,
    pub list_error: Option<GitError>,
    pub format: Result<bool, GitError>,
    pub asked: RefCell<Vec<String>>,
}

impl GitRefs for RefsStandIn {
    fn read_ref(&self, refname: &str) -> Result<Option<Oid>, GitError> {
        self.asked.borrow_mut().push(refname.to_owned());
        match &self.read_error {
            Some(error) => Err(error.clone()),
            None => Ok(self.refs.iter().find(|(name, _)| name == refname).map(|(_, id)| id.clone())),
        }
    }

    fn check_ref_format(&self, refname: &str) -> Result<bool, GitError> {
        self.asked.borrow_mut().push(refname.to_owned());
        self.format.clone()
    }

    fn list_refs(&self, prefix: &str) -> Result<Vec<(Oid, String)>, GitError> {
        self.asked.borrow_mut().push(prefix.to_owned());
        match &self.list_error {
            Some(error) => Err(error.clone()),
            None => Ok(self.refs.iter()
                .filter(|(name, _)| name.starts_with(prefix))
                .map(|(name, id)| (id.clone(), name.clone()))
                .collect()),
        }
    }

    fn rev_parse(&self, _: &str) -> Result<Option<Oid>, GitError> {
        unreachable!()
    }

    fn update_refs(&self, _: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
        unreachable!()
    }

    fn update_refs_labelled(
        &self, _: &[RefUpdate], _: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        unreachable!()
    }
}
