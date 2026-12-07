//! TICKETS-7: `tickets revisions` — a ticket's versions (`list`, `get`,
//! `diff`) and putting one back (`restore`). Every write that changes a
//! ticket's own fields keeps a revision (`store/revisions.rs`); a restore is
//! an `update` of the chosen fields to a revision's values, under the
//! update's rules, and is itself a new revision — nothing is lost.
//!
//! A `#[plexus_macros::child]` of `tickets` on the frame (ACCESS-13, README
//! "The frame"): `tickets.revisions.<method>` on the wire, `RevisionsClient`
//! reached from the parent's as `client.revisions()`. A child and not four
//! verbs on `tickets`: `tickets.restore` is ARCHIVE-2's already, and the
//! children are the house's shape for a ticket's records (ACCESS-14..18).

use super::*;
use crate::vocab::RevisionField;

/// A ticket's revisions child. Server-only: it holds the store.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct Revisions {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

/// `usage` — each author's, or (V2-70, `daily`) each author's by day.
#[cfg(feature = "server")]
fn usage_stream(store: Arc<Store>, user: VerifiedUser, principal: Option<String>, daily: bool) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        if daily {
            match store.revision_usage_daily(&user).await {
                Ok(rows) => {
                    for (p, day, count, bytes) in rows.into_iter().filter(|r| principal.as_ref().is_none_or(|w| *w == r.0)) {
                        yield TicketsEvent::UsageDay { principal: p, day, count, bytes };
                    }
                }
                Err(e) => yield TicketsEvent::Error { message: e.to_string() },
            }
            return;
        }
        match store.revision_usage(&user, principal).await {
            Ok(rows) => {
                for (principal, count, bytes) in rows {
                    yield TicketsEvent::Usage { principal, count, bytes };
                }
            }
            Err(e) => yield TicketsEvent::Error { message: e.to_string() },
        }
    }
}

/// `list` — the page, then `revisions_end`.
#[cfg(feature = "server")]
fn list_stream(store: Arc<Store>, caller: VerifiedUser, id: String, before: Option<u32>, limit: Option<u32>) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        match store.revisions(&caller, &id, before, limit).await {
            Ok(page) => {
                for revision in page.revisions {
                    yield TicketsEvent::Revision { revision };
                }
                yield TicketsEvent::RevisionsEnd { count: page.count, latest: page.latest, next: page.next };
            }
            Err(StoreError::NotFound(_)) => yield TicketsEvent::NotFound { id: Asked::stored(id.as_str()) },
            Err(e) => yield veiled(&store, &caller, e),
        }
    }
}

/// What a restore's revision says: what it put back and from where, then
/// the caller's own words.
#[cfg(feature = "server")]
fn restore_message(rev: u32, fields: &[String], said: Option<String>) -> String {
    let put = format!("restored {} from revision {rev}", fields.join(", "));
    match said {
        Some(m) => format!("{put}: {m}"),
        None => put,
    }
}

/// `restore` — the update a revision asks, written as one.
#[cfg(feature = "server")]
async fn restore_write(store: &Arc<Store>, user: &VerifiedUser, id: &TicketRef, rev: u32, fields: Option<Vec<RevisionField>>, act: Act) -> Result<TicketsEvent, Failed> {
    let on = permit::<Editor>(store, user, id)?;
    let asked = fields.map(|f| f.into_iter().map(|f| f.as_str().to_string()).collect());
    let crate::store::Restoring { update, fields } = store.restoring(user, on.id(), rev, asked).await?;
    if fields.is_empty() {
        let ticket = store.get(user, on.id()).await?;
        return Ok(TicketsEvent::RevisionRestored { ticket, from_rev: rev, changed: Vec::new(), rev: None });
    }
    let at = updating(store, user, on, &update)?;
    let act = Act { message: Some(restore_message(rev, &fields, act.message)), ..act };
    crate::store::say_act(&act);
    let crate::store::Updated { ticket, changed } = store.update_by(at, update, act).await?;
    let latest = store.revisions(user, &ticket.id, None, Some(1)).await.ok().map(|p| p.latest);
    Ok(TicketsEvent::RevisionRestored { ticket, from_rev: rev, changed, rev: latest })
}

// The attribute is NOT `#[cfg]`-gated: it has to run in the client-only
// build too, or there would be no `RevisionsClient`.
menger_tickets_client::declare_revisions!(r#"feature = "server""#);
