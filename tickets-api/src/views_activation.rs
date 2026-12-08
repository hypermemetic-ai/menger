//! ACCESS-77: the `views` activation — the record of each view as a member,
//! read by the person viewed and by an admin of `*`, and the notice of it
//! acknowledged by the person viewed. **The one declaration** (MFE-11): the
//! server's [`ViewsActivation`] and the browser's `ViewsClient`.
//!
//! The record is written by nothing here: `session.view_as` begins a view,
//! and its trail is the record of every call ([`crate::audit`]) read for it. No method
//! removes or changes a view or a call; the one write is `acknowledge`, the
//! person viewed saying they have seen the notice.
//!
//! On the frame (ACCESS-13): `mine`, `get`, `acknowledge` and `watch` are
//! signed-in grants (menger's `SIGNED_IN_GRANTS`) — anyone signed in reaches
//! them, and each answers only the caller's own views (or, for an admin of
//! `*`, `get` any); `of` is unlisted in any role, so the admin's alone, on
//! `*` (`everywhere`). A view itself calls none of them: they are not among
//! the signed-in methods a view may (`VIEW_AS_SIGNED_IN`), so the call layer
//! refuses them to it — and keeps the refusal on its trail.

use crate::views::ViewsEvent;
// ACCESS-8: every parameter a type (MACRO-12's `typed_params` holds it).
use crate::vocab::{MemberId, ViewId};
#[cfg(feature = "server")]
use crate::access::{Access, MengerRequest, VerifiedUser};
#[cfg(feature = "server")]
use crate::audit::Audit;
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use std::sync::Arc;

// The methods' logic, beside the activation.
#[cfg(feature = "server")]
mod read;

/// The activation. Server-only: it holds the store and the rule.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct ViewsActivation {
    store: Arc<Store>,
    access: Access,
    /// The record of calls a view's trail is read from.
    audit: Option<Arc<Audit>>,
}

#[cfg(feature = "server")]
impl ViewsActivation {
    pub fn new(store: Arc<Store>, access: Access, audit: Option<Arc<Audit>>) -> Self {
        Self { store, access, audit }
    }
}

// Not `#[cfg]`-gated: the client-only build needs it too (see activation.rs).
/// The record of each view as a member: who viewed you, when, and every call the view made.
#[plexus_macros::activation(
    auth = "required",
    request = MengerRequest,
    typed_params,
)]
impl ViewsActivation {
    /// Every view of you, oldest first: view { id, viewer, member, began, ended, acknowledged_at, … } each.
    ///
    /// ACCESS-77: any signed-in caller's, their own alone. Each without its
    /// trail (`get` has it); `viewer` is the admin's name, never a principal.
    #[plexus_macros::method(group = "read")]
    pub async fn mine(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = ViewsEvent> + Send + 'static {
        futures::stream::iter(read::mine(&self.store, &user))
    }

    /// One view with its whole trail: view { …, calls: [{ seq, at, method, named, refused }] }.
    ///
    /// ACCESS-77: the person viewed reads their own; an admin of `*` reads
    /// any. Anyone else is refused in band, as is an id not on record.
    #[plexus_macros::method(group = "read")]
    pub async fn get(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The view's id, as `mine` or `of` named it.
        id: ViewId,
    ) -> impl Stream<Item = ViewsEvent> + Send + 'static {
        futures::stream::once(read::get(Arc::clone(&self.store), self.audit.clone(), user, id))
    }

    /// Every view of a member, oldest first (admin of *): view { … } each.
    ///
    /// ACCESS-77: the users page's "Views of this member" — by its opaque
    /// member id, never a principal. Each without its trail.
    #[plexus_macros::method(group = "admin", everywhere)]
    pub async fn of(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The member, by the users page's opaque id.
        member: MemberId,
    ) -> impl Stream<Item = ViewsEvent> + Send + 'static {
        futures::stream::iter(read::of(&self.store, &user, &member))
    }

    /// Say you have seen the notice of a view of you: acknowledged { id, at }.
    ///
    /// ACCESS-77: the person viewed alone, once a view (a second answers the
    /// first's time); a view itself may not — it writes nothing.
    #[plexus_macros::method(group = "you")]
    pub async fn acknowledge(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The view's id.
        id: ViewId,
    ) -> impl Stream<Item = ViewsEvent> + Send + 'static {
        futures::stream::once(read::acknowledge(Arc::clone(&self.store), user, id))
    }

    /// Open-ended: began { view } as a view of you begins, acknowledged { id, at } as you acknowledge one.
    ///
    /// ACCESS-77: what puts the notice up at once on a page already open,
    /// and takes it down on every other once it is acknowledged on one.
    #[plexus_macros::method(group = "you")]
    pub async fn watch(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = ViewsEvent> + Send + 'static {
        read::watch(Arc::clone(&self.store), user)
    }
}
