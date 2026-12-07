//! FILTER-46: `tickets filters` — the saved filters, a table of their own
//! (store/filters.rs): `list`, `get`, `save`, `rename`, `delete`, `check`,
//! at `tickets.filters.<method>`; a `#[plexus_macros::child]` of `tickets`
//! on the frame, mounted in `activation/mod.rs` as `fn filters`.
//!
//! The reads are a viewer's, the writes an editor's, in the caller's
//! organization (the first it holds a role in, as a chat outside tickets
//! opens in); a `save`'s refusals (a filter the language cannot read, a
//! cycle) come back in band, naming the chunk and where it stands. Each
//! filter is answered with the tickets it admits in the caller's reach
//! (`count`). A write is said to every open `watch` as `filter_saved` /
//! `filter_deleted`. Its tests are `store/tests_filters.rs` (the store) and
//! `tests/wire_filters.rs` (the wire).

#[cfg(feature = "server")]
use crate::saved_filters::SavedFilter;
use crate::types::TicketsEvent;
use crate::vocab::{FilterName, FilterSource};
#[cfg(feature = "server")]
use crate::access::{Access, Editor, MengerRequest, VerifiedUser};
#[cfg(feature = "server")]
use crate::address::OrgId;
#[cfg(feature = "server")]
use crate::members::Scope;
#[cfg(feature = "server")]
use crate::store::{Store, StoreError};
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use std::sync::Arc;

/// Saved filters: a name and a filter, listed, saved, renamed, deleted and checked.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct FiltersActivation {
    store: Arc<Store>,
    access: Access,
}

#[cfg(feature = "server")]
impl FiltersActivation {
    /// Over the parent's store and access rule.
    pub fn new(store: Arc<Store>, access: Access) -> Self {
        Self { store, access }
    }
}

menger_tickets_client::declare_filters!(r#"feature = "server""#);

/// The in-band refusal.
#[cfg(feature = "server")]
fn refused(e: StoreError) -> TicketsEvent {
    TicketsEvent::Error { message: e.to_string() }
}

/// The caller's organization — the first it holds a role in.
#[cfg(feature = "server")]
fn org_of(store: &Store, user: &VerifiedUser) -> Result<OrgId, StoreError> {
    user.home_org(store).ok_or_else(|| StoreError::Filter("the caller holds a role in no organization".into()))
}

/// How many tickets in the caller's reach `text` admits — `None` when it does not resolve.
#[cfg(feature = "server")]
fn counted(store: &Store, user: &VerifiedUser, text: String) -> Result<Option<u64>, StoreError> {
    let Ok(lens) = store.lens(&text) else { return Ok(None) };
    Ok(Some(store.counts_read(user, &lens, None)?.into_iter().map(|(_, n)| n).sum()))
}

/// `rows` of the caller's organization as `filter_saved` events, each counted.
#[cfg(feature = "server")]
fn read(store: &Store, user: &VerifiedUser, rows: impl FnOnce(&OrgId) -> Result<Vec<SavedFilter>, StoreError>) -> Vec<TicketsEvent> {
    let org = match user.read_filter().map_err(StoreError::Filter).and_then(|_| org_of(store, user)) {
        Ok(org) => org,
        Err(e) => return vec![refused(e)],
    };
    let with_count = |mut f: SavedFilter| {
        f.count = counted(store, user, f.filter.clone()).ok().flatten();
        TicketsEvent::FilterSaved { filter: f, renamed_from: None }
    };
    rows(&org).map_or_else(|e| vec![refused(e)], |rows| rows.into_iter().map(with_count).collect())
}

/// A write by the caller as an editor of its organization: `f` is given the store, the proof, the organization and the caller's principal.
#[cfg(feature = "server")]
fn write<F, Fut>(store: Arc<Store>, user: VerifiedUser, f: F) -> impl Stream<Item = TicketsEvent> + Send + 'static
where
    F: FnOnce(Arc<Store>, crate::access::On<Editor>, OrgId, String) -> Fut + Send + 'static,
    Fut: std::future::Future<Output = Result<TicketsEvent, StoreError>> + Send + 'static,
{
    async_stream::stream! {
        let proof = org_of(&store, &user).and_then(|org| {
            let on = user.on::<Editor>(&Scope::Org(org.clone()), &store).map_err(|r| StoreError::Filter(r.to_string()))?;
            Ok((on, org))
        });
        yield match proof {
            Ok((on, org)) => f(store.clone(), on, org, user.principal_text()).await.unwrap_or_else(refused),
            Err(e) => refused(e),
        };
    }
}
