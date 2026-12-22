use crate::{Failure, Memory};

impl Memory {
    pub fn fail_once(&self, failure: Failure) {
        let faults = &mut self.lock().faults;
        match failure {
            Failure::LogRead(e) => faults.log_read = Some(e),
            Failure::ReadBack(e) => faults.read_back = Some(e),
            Failure::Append(e) => faults.append = Some(e),
            Failure::Publish(e) => faults.publish = Some(e),
            Failure::LockRead(e) => faults.lock_read = Some(e),
            Failure::Remove(e) => faults.remove = Some(e),
            Failure::List(e) => faults.list = Some(e),
            Failure::HostName(e) => faults.host_name = Some(e),
            Failure::Fill(e) => faults.fill = Some(e),
        }
    }
}
