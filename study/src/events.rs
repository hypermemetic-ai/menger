use crate::Kind;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A body-free outline entry. Depth is relative to the requested root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub title: String,
    pub depth: usize,
    pub parent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Document {
    pub id: String,
    pub kind: Kind,
    pub org: String,
    pub parent: Option<String>,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StudyEvent {
    Created {
        id: String,
    },
    Document {
        document: Document,
        /// Document ids, from the course through this document.
        path: Vec<String>,
        children: Vec<String>,
        previous: Option<String>,
        next: Option<String>,
    },
    Outline {
        items: Vec<Entry>,
    },
    Amended {
        id: String,
    },
    Moved {
        id: String,
    },
    Deleted {
        id: String,
        count: usize,
    },
    NotFound,
    Refused {
        reason: String,
        message: String,
    },
    Error {
        message: String,
    },
}
