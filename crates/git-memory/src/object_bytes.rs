use crate::object::Object;
use wuji_types::{Person, TreeEntryKind};

impl Object {
    pub(crate) fn bytes(&self) -> Vec<u8> {
        match self {
            Self::Blob(data) => data.clone(),
            Self::Tree(entries) => {
                let mut bytes = Vec::new();
                for (name, (kind, id)) in entries {
                    let mode = match kind {
                        TreeEntryKind::File => "100644",
                        TreeEntryKind::ExecutableFile => "100755",
                        TreeEntryKind::Link => "120000",
                        TreeEntryKind::NestedRepository => "160000",
                        TreeEntryKind::Folder => "40000",
                    };
                    bytes.extend(format!("{mode} {name}\0{id}").bytes());
                }
                bytes
            }
            Self::Commit(info, committer) => {
                let mut text = format!("tree {}\n", info.tree);
                for parent in &info.parents {
                    text.push_str(&format!("parent {parent}\n"));
                }
                text.push_str(&format!("author {}\ncommitter {}\n\n", person(&info.author), person(committer)));
                text.push_str(&info.message);
                text.into_bytes()
            }
        }
    }
}

fn person(p: &Person) -> String {
    format!("{} <{}> {}", p.name, p.email, p.date.as_deref().unwrap_or_default())
}
