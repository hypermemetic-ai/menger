//! ACCESS-77: the `audit` activation — the record of every call, read.
//! **The one declaration** (MFE-11): the server's [`AuditActivation`] and the
//! browser's `AuditClient`.
//!
//! The record is written at the doors (menger's call layer, `/mcp`), never
//! here; no method deletes or edits a record. `mine` is a signed-in grant
//! (menger's `SIGNED_IN_GRANTS`): anyone signed in reads their own calls.
//! `list` is in no role, so the admin's alone, on `*` (`everywhere`): every
//! call, by member, method, target and time. A caller is said by the users
//! page's opaque id and their name, never a principal. A view as a member
//! reads neither (not among `VIEW_AS_SIGNED_IN`; the call layer refuses it).

use crate::views::AuditEvent;
// ACCESS-8: every parameter a type (MACRO-12's `typed_params` holds it).
use crate::vocab::{AuditTarget, MemberId, MethodName};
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
pub(crate) mod read;

/// The activation. Server-only: the record, the store (for names) and the rule.
#[cfg(feature = "server")]
#[derive(Clone)]
pub struct AuditActivation {
    audit: Option<Arc<Audit>>,
    store: Arc<Store>,
    access: Access,
}

#[cfg(feature = "server")]
impl AuditActivation {
    /// Over `audit` (none: a menger that keeps no record answers every read with a refusal).
    pub fn new(audit: Option<Arc<Audit>>, store: Arc<Store>, access: Access) -> Self {
        Self { audit, store, access }
    }
}

// Not `#[cfg]`-gated: the client-only build needs it too (see activation.rs).
/// The record of calls: every write, every refused call, and every call made in a view as a member — not ordinary reads that were answered. When, who, the method, what it named, and how it ended.
#[plexus_macros::activation(
    auth = "required",
    request = MengerRequest,
    typed_params,
)]
impl AuditActivation {
    /// Your own calls, oldest first: call { id, at_ms, method, named, outcome, … } each, then page { next }.
    ///
    /// ACCESS-77: any signed-in caller's, theirs alone — and the calls a
    /// view as them made (`acting` names the admin). Answered reads outside a view are not recorded.
    #[plexus_macros::method(group = "you")]
    #[allow(clippy::too_many_arguments)]
    pub async fn mine(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this method (e.g. tickets.set_status).
        method: Option<MethodName>,
        /// Only calls that named this (a ticket's id, an organization, a filter's text).
        target: Option<AuditTarget>,
        /// From this time, unix milliseconds.
        since_ms: Option<i64>,
        /// Before this time, unix milliseconds.
        until_ms: Option<i64>,
        /// After this call (a page's `next`).
        after: Option<u64>,
        /// How many (default and at most 1000).
        limit: Option<u32>,
    ) -> impl Stream<Item = AuditEvent> + Send + 'static {
        let q = read::query(None, method, target, since_ms, until_ms, after, limit, false);
        read::mine(self.audit.clone(), Arc::clone(&self.store), user, q)
    }

    /// Every call, newest first (admin of *): call { … } each, then page { next }.
    ///
    /// ACCESS-77: by member (the users page's opaque id), method, target
    /// (anything a call named: a ticket's id finds every call that named it)
    /// and time; paged by `after`.
    #[plexus_macros::method(group = "admin", everywhere)]
    #[allow(clippy::too_many_arguments)]
    pub async fn list(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this member's calls, by the users page's opaque id.
        member: Option<MemberId>,
        /// Only this method (e.g. tickets.set_status).
        method: Option<MethodName>,
        /// Only calls that named this (a ticket's id, an organization, a filter's text).
        target: Option<AuditTarget>,
        /// From this time, unix milliseconds.
        since_ms: Option<i64>,
        /// Before this time, unix milliseconds.
        until_ms: Option<i64>,
        /// After this call (a page's `next`).
        after: Option<u64>,
        /// How many (default and at most 1000).
        limit: Option<u32>,
        /// Oldest first instead (default: newest first).
        oldest_first: Option<bool>,
    ) -> impl Stream<Item = AuditEvent> + Send + 'static {
        let q = read::query(None, method, target, since_ms, until_ms, after, limit, !oldest_first.unwrap_or(false));
        read::list(self.audit.clone(), Arc::clone(&self.store), self.access.clone(), user, member, q)
    }
}
