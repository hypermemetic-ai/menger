//! ACCESS-66: `members access` — a principal asks an organization for a
//! role, and the organization's admins decide (owner, 2026-11-22: "Users
//! should be able to request specific permissions from the org"). `request`,
//! `mine` and `withdraw` are every signed-in principal's (`SIGNED_IN_GRANTS`);
//! `list`, `approve` and `decline` are admin's.
//!
//! A `#[plexus_macros::child]` of `members` on the frame (ACCESS-13), as
//! `teams` is: `members.access.<method>` on the wire, its client
//! `AccessClient`. It lists no role. None of its methods is `everywhere` or
//! has a target, so the gate admits an admin's method for an admin of
//! anything, and the method narrows, through `access_streams.rs` beside it:
//! a request is read and decided by an admin of its organization (or of
//! `*`), and to anyone else it is one there is not.

use crate::address::OrgId;
use crate::members::{AccessEvent, Role};
use crate::vocab::{RequestId, RequestNote, RequestState, ScopeRef};
#[cfg(feature = "server")]
use super::access_streams::*;
#[cfg(feature = "server")]
use crate::access::{Access, MengerRequest, VerifiedUser};
#[cfg(feature = "server")]
use crate::store::Store;
#[cfg(feature = "server")]
use futures::Stream;
#[cfg(feature = "server")]
use std::sync::Arc;

/// Requests for a role in an organization (ACCESS-66).
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct AccessActivation {
    pub(super) store: Arc<Store>,
    pub(super) access: Access,
}

// Not `#[cfg]`-gated: the client-only build needs `AccessClient` too.
/// Requests for a role: a principal asks an organization; its admins approve or decline.
#[plexus_macros::activation(
    auth = "required",
    request = MengerRequest,
    typed_params,
)]
impl AccessActivation {
    /// Ask an organization for a role (not admin), with a note; asked again while open, the same request.
    ///
    /// Yields `requested { request }`. One open request per principal,
    /// organization and role: asked again, the same one, its note the later.
    /// Only an organization you hold a role in; at most 16 open. Any
    /// signed-in principal's.
    #[plexus_macros::method(
        group = "write",
        values(role = ["viewer", "editor", "deployer", "chatter", "agent_user"]),
        example(note = "ask acme for the agent role", params = r#"{"org": "acme", "role": "agent_user", "note": "to attach my laptop"}"#)
    )]
    pub async fn request(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The organization asked, e.g. acme.
        org: OrgId,
        /// The role asked for: viewer, editor, deployer, chatter or agent_user (admin is given, never asked for).
        role: Role,
        /// Why, at most 1 KiB (optional).
        note: Option<RequestNote>,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        let store = self.store.clone();
        futures::stream::once(async move { request(store, user, org, role, note).await })
    }

    /// Your own requests, newest first, each with what became of it; then a page { next, remaining }.
    #[plexus_macros::method(group = "read")]
    pub async fn mine(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only those in this state: open, granted, declined or withdrawn (optional).
        state: Option<RequestState>,
        /// Cursor: start strictly after this request, as page.next gave it (optional).
        after: Option<RequestId>,
        /// At most this many (default 1000, at most 10000).
        limit: Option<u32>,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        futures::stream::iter(mine(&self.store, &user, state, after, limit))
    }

    /// Take back an open request of your own; yields withdrawn { request }.
    #[plexus_macros::method(group = "write")]
    pub async fn withdraw(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The request's id.
        id: RequestId,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        let store = self.store.clone();
        futures::stream::once(async move { withdraw(store, user, id).await })
    }

    /// The requests made to the organizations you administer, newest first — open ones unless a state is asked; then a page.
    ///
    /// One `request { request }` each, for each organization the caller is
    /// admin of (or every one, for an admin of `*`); `org` narrows to one.
    /// Admin's: an admin of a shortcode or a ticket alone reads none. A row
    /// names the requester and the decider as `members.directory` does — a
    /// `member` id and a name, never a principal (ACCESS-65).
    #[plexus_macros::method(group = "admin")]
    pub async fn list(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this organization's (optional).
        org: Option<OrgId>,
        /// Only those in this state (optional: open).
        state: Option<RequestState>,
        /// Cursor: start strictly after this request, as page.next gave it (optional).
        after: Option<RequestId>,
        /// At most this many (default 1000, at most 10000).
        limit: Option<u32>,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        futures::stream::iter(list(&self.store, &user, org, state, after, limit))
    }

    /// Grant an open request's role — on its organization, or a scope inside it — and close it as granted.
    ///
    /// Yields `approved { request, grant }`; the grant is `members.grant`'s,
    /// signed by the caller. Needs admin on the request's organization (or
    /// on `*`) and on the scope. Where the requester holds another role on
    /// that scope, `held { request, role, scope }` instead: nothing granted,
    /// the request open — unless `replace` is true. The request names the
    /// requester by its directory `member` id (ACCESS-65), never a principal.
    #[plexus_macros::method(group = "admin", example(note = "grant it on one shortcode", params = r#"{"id": 12, "scope": "acme:DOCS"}"#))]
    pub async fn approve(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The request's id.
        id: RequestId,
        /// Where to grant it: the organization (the default), or a shortcode, a ticket or a subtree in it (optional).
        scope: Option<ScopeRef>,
        /// true — replace a role the requester holds on that scope already (optional).
        replace: Option<bool>,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        let (store, access) = (self.store.clone(), self.access.clone());
        futures::stream::once(async move { approve(store, access, user, id, scope, replace.unwrap_or(false)).await })
    }

    /// Decline an open request, with a note saying why; yields declined { request }.
    #[plexus_macros::method(group = "admin")]
    pub async fn decline(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The request's id.
        id: RequestId,
        /// Why, at most 1 KiB (optional).
        note: Option<RequestNote>,
    ) -> impl Stream<Item = AccessEvent> + Send + 'static {
        let store = self.store.clone();
        futures::stream::once(async move { decline(store, user, id, note).await })
    }
}
