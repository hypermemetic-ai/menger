//! ACCESS-66: what `members.access` takes — a request's number
//! ([`RequestId`]), the note a requester or a deciding admin writes
//! ([`RequestNote`]), and where a request stands ([`RequestState`]). The
//! organization, the role and the scope are the vocabulary's own (`OrgId`,
//! [`crate::members::Role`], [`super::ScopeRef`]).

use super::{not_a, too_long};
use schemars::JsonSchema;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// ACCESS-66: the longest note, in bytes — a title's (ACCESS-29).
pub const REQUEST_NOTE_MAX: usize = crate::limits::TITLE_MAX;

/// ACCESS-66: a request's number — what the store gave it, 1 and up; on the
/// wire the integer it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(transparent)]
pub struct RequestId(u64);

impl RequestId {
    /// Its number.
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The number the store kept, read back.
    pub fn stored(n: i64) -> Option<Self> {
        u64::try_from(n).ok().filter(|n| *n > 0).map(Self)
    }
}

impl TryFrom<u64> for RequestId {
    type Error = String;
    fn try_from(n: u64) -> Result<Self, String> {
        match n {
            0 => Err("a request's id is 1 or more".into()),
            n if n > i64::MAX as u64 => Err(format!("{n} is no request's id")),
            n => Ok(Self(n)),
        }
    }
}

impl FromStr for RequestId {
    type Err = String;
    fn from_str(text: &str) -> Result<Self, String> {
        let t = text.trim();
        t.parse::<u64>().map_err(|_| not_a(t, "a request's id", "a number, 1 or more (as 12)")).and_then(Self::try_from)
    }
}

impl<'de> serde::Deserialize<'de> for RequestId {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::try_from(<u64 as serde::Deserialize>::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for RequestId {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "RequestId".into()
    }
    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "integer", "minimum": 1, "description": "A request's id, as members.access answers it (1 or more)" })
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn request_note(text: &str) -> Result<String, String> {
    let t = text.trim();
    match (t.len() <= REQUEST_NOTE_MAX, t.chars().any(|c| c.is_control() && c != '\n' && c != '\t')) {
        (false, _) => Err(too_long("a note", t.len(), REQUEST_NOTE_MAX)),
        (_, true) => Err(not_a(t, "a note", "text, without control characters")),
        _ => Ok(t.to_string()),
    }
}

text_type!(
    /// ACCESS-66: why a role is asked for, or why it was declined — trimmed,
    /// at most [`REQUEST_NOTE_MAX`] bytes. Blank is no note.
    RequestNote,
    request_note
);

impl RequestNote {
    /// The note, `None` when it is blank.
    pub fn given(self) -> Option<String> {
        (!self.0.is_empty()).then_some(self.0)
    }
}

/// ACCESS-66: where a request stands — `open` until it is decided
/// (`granted`, `declined`) or taken back (`withdrawn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequestState {
    Open,
    Granted,
    Declined,
    Withdrawn,
}

impl RequestState {
    /// The wire spelling, and the stored one.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Granted => "granted",
            Self::Declined => "declined",
            Self::Withdrawn => "withdrawn",
        }
    }
}

impl fmt::Display for RequestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RequestState {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "open" => Ok(Self::Open),
            "granted" => Ok(Self::Granted),
            "declined" => Ok(Self::Declined),
            "withdrawn" => Ok(Self::Withdrawn),
            other => Err(format!("unknown state `{other}` — a request is open, granted, declined or withdrawn")),
        }
    }
}

lenient!(RequestState);
closed_schema!(RequestState, "Where a request stands: open, granted, declined or withdrawn (any case)", [
    RequestState::Open, RequestState::Granted, RequestState::Declined, RequestState::Withdrawn,
]);
