use super::*;
use crate::members::Grant;
use crate::vocab::{GrantedBy, Grantee};
use sha2::{Digest, Sha256};

/// ACCESS-65: a grantee's opaque member id. ACCESS-66: also how an admin's
/// rows of `members.access` name a requester and a decider.
pub(super) fn id(subject: &Grantee) -> MemberId {
    MemberId::stored(format!(
        "{:x}",
        Sha256::digest(format!("menger/member/{}", subject))
    ))
}

fn visible(store: &Store, access: &Access, user: &VerifiedUser) -> Vec<Grant> {
    let mut grants = access.stored();
    for admin in access.admins() {
        grants.extend(
            access
                .grants_of(&admin)
                .into_iter()
                .filter(|g| g.granted_by == GrantedBy::Operator),
        );
    }
    grants.retain(|g| {
        user.admin_of(&g.scope, store).is_ok()
            && user.gate_reach().is_none_or(|r| r.allows(&g.scope.text()))
    });
    grants.sort_by_cached_key(|g| (g.principal.to_string(), g.scope.text()));
    grants
}

fn is_key(subject: &Grantee) -> bool {
    matches!(subject, Grantee::Principal(p) if p.as_str().starts_with("key:") || p.as_str().starts_with("nostr:"))
}

/// ACCESS-69: how a person signs in, as the store kept it from their own
/// sign-in. A team and everyone sign in as nobody.
fn identity(store: &Store, subject: &Grantee) -> Option<crate::members::MemberIdentity> {
    match subject {
        Grantee::Principal(p) => store.member_identity(p.as_str()),
        _ => None,
    }
}

pub(super) fn entries(store: &Store, access: &Access, user: &VerifiedUser) -> Vec<DirectoryEvent> {
    visible(store, access, user)
        .into_iter()
        .map(|g| {
            let names = match &g.principal {
                Grantee::Principal(p) => store.member_names(p.as_str()),
                Grantee::Team(t) => vec![format!("Team {t}")],
                Grantee::Everyone => vec!["Everyone signed in".into()],
            };
            DirectoryEvent::Entry {
                member: id(&g.principal),
                identity: identity(store, &g.principal),
                names,
                has_key: is_key(&g.principal),
                scope: g.scope,
                role: g.role,
                operator: g.granted_by == GrantedBy::Operator,
            }
        })
        .collect()
}

fn find(store: &Store, access: &Access, user: &VerifiedUser, member: &MemberId) -> Option<Grantee> {
    visible(store, access, user)
        .into_iter()
        .find(|g| id(&g.principal) == *member)
        .map(|g| g.principal)
}

fn unavailable() -> DirectoryEvent {
    DirectoryEvent::Error {
        message: "Member unavailable on the scopes you administer.".into(),
    }
}

pub(super) fn reveal(
    store: &Store,
    access: &Access,
    user: &VerifiedUser,
    member: &MemberId,
) -> DirectoryEvent {
    match find(store, access, user, member) {
        Some(Grantee::Principal(principal))
            if matches!(
                principal.as_str().split_once(':'),
                Some(("key" | "nostr", _))
            ) =>
        {
            DirectoryEvent::PublicKey { principal }
        }
        _ => unavailable(),
    }
}

pub(super) async fn change(
    store: Arc<Store>,
    access: Access,
    user: VerifiedUser,
    subject: DirectorySubject,
    scope: ScopeRef,
    role: Option<Role>,
) -> DirectoryEvent {
    let target = match subject {
        DirectorySubject::Member(member) => match find(&store, &access, &user, &member) {
            Some(p) => p,
            None => return unavailable(),
        },
        DirectorySubject::New(p) if role.is_some() => p,
        DirectorySubject::New(_) => return unavailable(),
    };
    let named = match target {
        Grantee::Principal(p) => (Some(p), None, None),
        Grantee::Team(t) => (None, Some(t), None),
        Grantee::Everyone => (None, None, Some(true)),
    };
    let event = match role {
        Some(r) => grant(store, access, user, named, scope.into(), r).await,
        None => revoke(store, user, named, scope.into()).await,
    };
    match event {
        MembersEvent::Grant { .. } => DirectoryEvent::Saved,
        MembersEvent::Revoked { existed, .. } => DirectoryEvent::Removed { existed },
        _ => DirectoryEvent::Error {
            message: "Grant change refused. Check the scope, member and role.".into(),
        },
    }
}
