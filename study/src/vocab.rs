use menger_notes::vocab::{BODY_MAX, ID_ALPHABET, ID_LEN, TITLE_MAX};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct StudyId(String);

impl TryFrom<String> for StudyId {
    type Error = String;
    fn try_from(value: String) -> Result<Self, String> {
        let id = value.trim().to_ascii_lowercase();
        if id.len() == ID_LEN && id.bytes().all(|b| ID_ALPHABET.contains(&b)) {
            Ok(Self(id))
        } else {
            Err("a study document id is eight Crockford base32 characters".into())
        }
    }
}

impl StudyId {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct StudyTitle(String);

impl TryFrom<String> for StudyTitle {
    type Error = String;
    fn try_from(title: String) -> Result<Self, String> {
        if title.trim().is_empty() || title.chars().count() > TITLE_MAX {
            Err(format!("a title must contain words and be at most {TITLE_MAX} characters"))
        } else {
            Ok(Self(title))
        }
    }
}

impl StudyTitle {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A study document's body: markdown, kept byte for byte, at most 2 MiB.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct StudyBody(String);

impl TryFrom<String> for StudyBody {
    type Error = String;
    fn try_from(body: String) -> Result<Self, String> {
        if body.len() > BODY_MAX {
            Err(format!("a body is at most {BODY_MAX} bytes; this one is {}", body.len()))
        } else {
            Ok(Self(body))
        }
    }
}

impl StudyBody {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Declaration order is the allowed order from parent to child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Course,
    Unit,
    Lesson,
    Concept,
}

impl Kind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Course => "course",
            Self::Unit => "unit",
            Self::Lesson => "lesson",
            Self::Concept => "concept",
        }
    }

    pub(crate) fn shape(self) -> &'static str {
        match self {
            Self::Course | Self::Unit => {
                "## Overview
Introduce the subject and show how its parts fit together.

## Who it is for and what they need first
Name the readers and the prior knowledge they will use.

## What you will be able to do
Describe what readers will be able to do when they finish.
"
            }
            Self::Lesson => {
                "## Objective
State what the reader will be able to do in observable terms.

## What you need first
Recall the knowledge or skills this lesson builds on.

## The idea
Explain the idea one step at a time.

## Worked example
Show each step of a solved problem from practice.

## Check
Ask the reader to apply the idea independently.
"
            }
            Self::Concept => {
                "## Definition
Say what the term means.

## Characteristics
Identify the features that distinguish it.

## Example
Give a case that has those features.

## Non-example
Show a near miss and explain what excludes it.

## Misconception
Name a likely misunderstanding and correct it.
"
            }
        }
    }
}

impl rusqlite::types::FromSql for Kind {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "course" => Ok(Self::Course),
            "unit" => Ok(Self::Unit),
            "lesson" => Ok(Self::Lesson),
            "concept" => Ok(Self::Concept),
            _ => Err(rusqlite::types::FromSqlError::InvalidType),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{from_value, json};

    #[test]
    fn the_wire_vocabulary_checks_kind_id_and_title() {
        assert!(from_value::<Kind>(json!("chapter")).is_err());
        let id = from_value::<StudyId>(json!("7K3MQ2XA")).unwrap();
        assert_eq!(serde_json::to_value(id).unwrap(), "7k3mq2xa");
        for invalid in ["7k3mq2xi", "abc", "123456789"] {
            assert!(from_value::<StudyId>(json!(invalid)).is_err());
        }
        assert!(from_value::<StudyTitle>(json!("木".repeat(TITLE_MAX))).is_ok());
        for invalid in ["  \t".into(), "木".repeat(TITLE_MAX + 1)] {
            assert!(from_value::<StudyTitle>(json!(invalid)).is_err());
        }
    }
}
