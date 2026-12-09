//! NOTES-22: **shares** — one note or one ticket made public, and private
//! again. A row in `shares.db` is the whole of it: while the row is there,
//! menger's shell draws that one thing at `/n/<id>` or `/t/<uid>` for anyone,
//! and serves the files attached to it and named in its words
//! (`src/public.rs`). Nothing else becomes readable: no child, comment,
//! history, mark or method.
//!
//! Who may: an admin of the note or ticket, the notes' and tickets' services'
//! own word, asked as the caller ([`Seam`]). This service opens no other
//! service's file. A ticket is kept by its uid, which no move changes.

mod activation;
mod caller;
mod seam;
mod store;

pub use activation::{SharesActivation, SharesClient, SharesEvent};
pub use caller::{Caller, SharesRequest};
pub use seam::{for_visitor, Answer, Read, Seam, VISITOR_PROPS};
pub use store::{Kind, Picture, Share, SharesStore};

/// The service's file when `--shares-db-path` names none.
pub const SHARES_DB_FILE: &str = "shares.db";
