//! ACCESS-66: what the `members access` methods do, beside the child (its
//! `impl` keeps only the methods — MENGER-29, ACCESS-13's frame). Each
//! takes the [`VerifiedUser`] the dispatch resolved.
//!
//! The gate admitted `list`, `approve` and `decline` for an admin of
//! anything; here they narrow to a request's organization: admin on it, or
//! on `*` ([`VerifiedUser::admin_of`]). A request the caller may not see is
//! answered word for word as one there is not, and so is an organization a
//! requester holds no role in. An admin's rows (`list`, `approve`'s and
//! `decline`'s answers) name people by the directory's opaque id
//! (ACCESS-65), never by principal; a requester's own rows name the
//! decider the same way.

use crate::access::{Access, AdminOf, VerifiedUser};
use crate::address::OrgId;
use crate::limits::{page, LIST_PAGE_DEFAULT, LIST_PAGE_MAX};
use crate::members::{AccessEvent, AccessRequest, Role, Scope};
use crate::store::{no_request, Approval, Store, StoreError};
use crate::vocab::{GrantedBy, Grantee, MemberId, Principal, RequestId, RequestNote, RequestState, ScopeRef};
use std::sync::Arc;

fn error(message: impl Into<String>) -> AccessEvent {
    AccessEvent::Error { message: message.into() }
}

/// An organization the requester holds no role in, and one there is not:
/// one answer.
fn no_org(org: &OrgId) -> AccessEvent {
    error(format!("no organization {org} of yours: a role is asked of an organization you hold a role in"))
}

/// ACCESS-65's rule, kept: an admin's row names each person by the
/// directory's opaque id ([`super::directory::id`]), never by principal.
fn for_admins(request: AccessRequest) -> AccessRequest {
    request.for_admins(|p: &Principal| -> MemberId { super::directory::id(&Grantee::Principal(p.clone())) })
}

/// The same rule for the requester's own rows: no other person's principal.
fn for_requester(request: AccessRequest) -> AccessRequest {
    request.for_requester(|p: &Principal| -> MemberId { super::directory::id(&Grantee::Principal(p.clone())) })
}

/// Who signs a decision: the caller, and its display name.
fn signer(user: &VerifiedUser) -> (GrantedBy, Option<String>) {
    (GrantedBy::Principal(user.principal().clone()), user.name().map(str::to_string))
}

fn said(r: Result<AccessEvent, StoreError>) -> AccessEvent {
    r.unwrap_or_else(|e| error(e.to_string()))
}

/// A page of rows, then the `page` that reads on.
fn paged((rows, next, remaining): (Vec<AccessRequest>, Option<RequestId>, u64), shown: fn(AccessRequest) -> AccessRequest) -> Vec<AccessEvent> {
    let mut out: Vec<AccessEvent> = rows.into_iter().map(|request| AccessEvent::Request { request: shown(request) }).collect();
    out.push(AccessEvent::Page { next, remaining });
    out
}

fn take(limit: Option<u32>) -> usize {
    page(limit, LIST_PAGE_DEFAULT, LIST_PAGE_MAX) as usize
}

/// The request `id` and admin on its organization (or on `*`), minted as
/// the grants stand — or the answer one there is not gets.
fn decided_by_admin(store: &Store, user: &VerifiedUser, id: RequestId) -> Result<(AccessRequest, AdminOf), AccessEvent> {
    let request = store.access_request(id).ok_or_else(|| error(no_request(id)))?;
    let admin = user.admin_of(&Scope::Org(request.org.clone()), store).map_err(|_| error(no_request(id)))?;
    Ok((request, admin))
}

/// The organizations the caller administers — `None`: every one (admin on `*`).
fn administered(store: &Store, user: &VerifiedUser) -> Option<Vec<OrgId>> {
    if user.admin_of(&Scope::Everywhere, store).is_ok() {
        return None;
    }
    Some(store.org_names().into_iter().filter(|o| user.admin_of(&Scope::Org(o.clone()), store).is_ok()).collect())
}

/// `access.request`: an organization the caller holds a role in (any, for a
/// role on `*`), by its name now; the store keeps it, or refuses.
pub(super) async fn request(store: Arc<Store>, user: VerifiedUser, org: OrgId, role: Role, note: Option<RequestNote>) -> AccessEvent {
    let Some(now) = store.org_now(&org).filter(|o| user.orgs().is_none_or(|held| held.contains(o))) else {
        return no_org(&org);
    };
    match store.request_access(user.principal(), user.name().map(str::to_string), &now, role, note.and_then(RequestNote::given)).await {
        Ok(request) => AccessEvent::Requested { request: for_requester(request) },
        Err(StoreError::NoOrg(_)) => no_org(&org),
        Err(e) => error(e.to_string()),
    }
}

/// `access.mine`: the caller's own, newest first.
pub(super) fn mine(store: &Store, user: &VerifiedUser, state: Option<RequestState>, after: Option<RequestId>, limit: Option<u32>) -> Vec<AccessEvent> {
    paged(store.access_requests_of(user.principal(), state, after, take(limit)), for_requester)
}

/// `access.withdraw`: the store closes the caller's own, or answers as for none.
pub(super) async fn withdraw(store: Arc<Store>, user: VerifiedUser, id: RequestId) -> AccessEvent {
    let name = user.name().map(str::to_string);
    said(store.withdraw_access(user.principal(), name, id).await.map(|request| AccessEvent::Withdrawn { request: for_requester(request) }))
}

/// `access.list`: the requests to the organizations the caller administers;
/// `org` one of them (another reads none).
pub(super) fn list(store: &Store, user: &VerifiedUser, org: Option<OrgId>, state: Option<RequestState>, after: Option<RequestId>, limit: Option<u32>) -> Vec<AccessEvent> {
    let mine = administered(store, user);
    let orgs = match org.map(|o| store.org_now(&o)) {
        None => mine,
        Some(Some(o)) if mine.as_ref().is_none_or(|m| m.contains(&o)) => Some(vec![o]),
        Some(_) => Some(Vec::new()),
    };
    paged(store.access_requests_to(orgs.as_deref(), state.unwrap_or(RequestState::Open), after, take(limit)), for_admins)
}

/// `access.approve`: admin on the request's organization, and on the scope
/// granted on (the organization, else `scope` as the store reads it); the
/// store grants and closes in one write. The grant is signed by the caller.
pub(super) async fn approve(store: Arc<Store>, access: Access, user: VerifiedUser, id: RequestId, scope: Option<ScopeRef>, replace: bool) -> AccessEvent {
    let (request, org_admin) = match decided_by_admin(&store, &user, id) {
        Ok(found) => found,
        Err(none) => return none,
    };
    let scope = match scope.map(|s| store.scope_named(&s)).transpose() {
        Ok(s) => s.unwrap_or(Scope::Org(request.org)),
        Err(e) => return error(e.to_string()),
    };
    let on = match user.admin_of(&scope, &store) {
        Ok(a) => a,
        Err(r) => return error(r.to_string()),
    };
    match store.approve_access(org_admin, on, id, Some(scope), replace, signer(&user)).await {
        Ok(Approval::Approved { request, grant }) => {
            // ACCESS-19: granted, it waits for an admin no longer.
            access.granted(&grant.principal.to_string());
            AccessEvent::Approved { request: for_admins(request), grant }
        }
        Ok(Approval::Held { request, role, scope }) => AccessEvent::Held { request: for_admins(request), role, scope },
        Err(e) => error(e.to_string()),
    }
}

/// `access.decline`: admin on the request's organization.
pub(super) async fn decline(store: Arc<Store>, user: VerifiedUser, id: RequestId, note: Option<RequestNote>) -> AccessEvent {
    let org_admin = match decided_by_admin(&store, &user, id) {
        Ok((_, admin)) => admin,
        Err(none) => return none,
    };
    said(store.decline_access(org_admin, id, note.and_then(RequestNote::given), signer(&user)).await.map(|request| AccessEvent::Declined { request: for_admins(request) }))
}
