//! ACCESS-73: someone who signed in and holds nothing leaves a note for the
//! admins (owner, 2026-12-01: "we also want to make sure that we have the
//! ability to request permissions, or at least submit a note to admins").
//! The note is the store's (`store/waiting_notes.rs`), so a restart keeps
//! it; the waiting list is in memory, so [`Access::waiting_noted`] reads the
//! two together: everyone on the list with their note, and everyone whose
//! note outlived the list (a restart) and who still holds nothing of their
//! own. A grant of their own takes the note away ([`super::Book`]'s
//! `granted`). Answered to its writer (`members.mine`) and to an admin of
//! `*` (`members.requests`), never to anyone else, and never logged.

use super::{now, Access, VerifiedUser, Waiting};
use crate::store::WaitingNote;

impl Access {
    /// Keeps `note` as the caller's, over the one before. Refused, in words,
    /// to a caller who holds a grant of their own (they ask an organization
    /// with `members.access`) and for a blank note.
    pub async fn leave_note(&self, user: &VerifiedUser, note: Option<String>) -> Result<WaitingNote, String> {
        let principal = user.principal().as_str();
        if !self.book.own_grants_of(principal).is_empty() {
            return Err("you hold a role already: a note is for someone waiting for their first; ask an organization for another role with members access request".into());
        }
        let Some(note) = note else { return Err("the note is blank: say what you are asking for".into()) };
        let store = self.book.store().ok_or("no store is attached")?;
        let listed = self.book.waiting.lock().unwrap().by_principal.get(principal).cloned();
        let w = listed.unwrap_or_else(|| Waiting {
            principal: principal.to_string(),
            name: user.name().map(str::to_string),
            provider: user.context().and_then(|c| c.get_metadata_string("provider")),
            since: now(),
        });
        let kept = WaitingNote { note, at: now(), name: w.name, provider: w.provider, since: w.since };
        store.keep_waiting_note(principal.to_string(), kept).await
    }

    /// The note `principal` left, if any (`members.mine`, to its writer).
    pub fn note_of(&self, principal: &str) -> Option<WaitingNote> {
        self.book.store().and_then(|s| s.waiting_note(principal))
    }

    /// Everyone waiting, oldest first, each with the note they left: the
    /// waiting list, and those whose note outlived it who still hold nothing
    /// of their own.
    pub fn waiting_noted(&self) -> Vec<(Waiting, Option<WaitingNote>)> {
        let mut notes = self.book.store().map(|s| s.waiting_notes()).unwrap_or_default();
        let mut out: Vec<(Waiting, Option<WaitingNote>)> = self.waiting().into_iter().map(|w| {
            let n = notes.remove(&w.principal);
            (w, n)
        }).collect();
        for (principal, n) in notes {
            if self.book.own_grants_of(&principal).is_empty() {
                let w = Waiting { principal, name: n.name.clone(), provider: n.provider.clone(), since: n.since };
                out.push((w, Some(n)));
            }
        }
        out.sort_by(|a, b| (a.0.since, &a.0.principal).cmp(&(b.0.since, &b.0.principal)));
        out
    }
}
