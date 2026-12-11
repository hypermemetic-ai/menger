use super::*;
use crate::members::Grant;
use crate::vocab::{GrantedBy, Grantee};
use sha2::{Digest, Sha256};

/// ACCESS-65: a grantee's opaque member id. ACCESS-66: also how an admin's
/// rows of `members.access` name a requester and a decider.
pub(crate) fn id(subject: &Grantee) -> MemberId {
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
    let grants = visible(store, access, user);
    let registered = store.registrations.read().expect("registration lock");
    // ACCESS-77: a registered person's own organization is not a grant
    // given, so they are still listed as registered beside it.
    let held: std::collections::HashSet<_> = grants
        .iter()
        .filter(|g| g.granted_by != GrantedBy::Personal)
        .map(|g| g.principal.to_string())
        .collect();
    let waiting = access.waiting();
    let mut rows: Vec<_> = grants
        .into_iter()
        .map(|g| {
            let names = match &g.principal {
                // ACCESS-77: one waiting with their own organization alone is named as they wait.
                Grantee::Principal(p) => Some(store.member_names(p.as_str()))
                    .filter(|n| !n.is_empty())
                    .or_else(|| waiting.iter().find(|w| w.principal == p.as_str()).and_then(|w| w.name.clone()).map(|n| vec![n]))
                    .unwrap_or_default(),
                Grantee::Team(t) => vec![format!("Team {t}")],
                Grantee::Everyone => vec!["Everyone signed in".into()],
            };
            let account = match &g.principal {
                Grantee::Principal(p) => registered.get(p),
                _ => None,
            };
            DirectoryEvent::Entry {
                member: id(&g.principal),
                identity: identity(store, &g.principal).or_else(|| account.map(|a| a.identity.clone())),
                joined_at: account.and_then(|a| a.joined_at.clone()),
                names,
                has_key: is_key(&g.principal),
                scope: g.scope,
                role: g.role,
                operator: g.granted_by == GrantedBy::Operator,
                personal: g.granted_by == GrantedBy::Personal,
            }
        })
        .collect();
    if global_admin(store, user) {
        rows.extend(
            registered
                .iter()
                .filter(|(p, _)| !held.contains(p.as_str()))
                .map(|(p, account)| DirectoryEvent::Registered {
                    member: id(&Grantee::Principal(p.clone())),
                    identity: account.identity.clone(),
                    joined_at: account.joined_at.clone(),
                }),
        );
    }
    rows
}

fn global_admin(store: &Store, user: &VerifiedUser) -> bool {
    user.admin_of(&crate::members::Scope::Everywhere, store)
        .is_ok()
        && user.gate_reach().is_none_or(|reach| reach.allows("*"))
}

fn find(store: &Store, access: &Access, user: &VerifiedUser, member: &MemberId) -> Option<Grantee> {
    visible(store, access, user)
        .into_iter()
        .find(|g| id(&g.principal) == *member)
        .map(|g| g.principal)
        .or_else(|| {
            if !global_admin(store, user) {
                return None;
            }
            store
                .registrations
                .read()
                .expect("registration lock")
                .keys()
                .map(|p| Grantee::Principal(p.clone()))
                .find(|subject| id(subject) == *member)
        })
}

/// ACCESS-77: who `session.view_as` opens the app as — `member`'s principal
/// and the name the users page heads them with — for an admin of `*` alone,
/// and only a person or a key: a team and everyone signed in are no one.
pub(crate) fn viewable(store: &Store, access: &Access, user: &VerifiedUser, member: &MemberId) -> Result<(String, String), String> {
    if !global_admin(store, user) {
        return Err("Only an admin of everything views the app as a member.".into());
    }
    match find(store, access, user, member) {
        Some(Grantee::Principal(p)) => {
            let seen = identity(store, &Grantee::Principal(p.clone()))
                .or_else(|| store.registrations.read().expect("registration lock").get(&p).map(|a| a.identity.clone()));
            let name = store.member_names(p.as_str()).into_iter().next()
                .or_else(|| seen.as_ref().and_then(|s| s.username.clone().or_else(|| s.email.clone())))
                .unwrap_or_else(|| if is_key(&Grantee::Principal(p.clone())) { "Unnamed key".into() } else { "Unnamed member".into() });
            Ok((p.as_str().to_string(), name))
        }
        Some(_) => Err("A team or everyone signed in is no one to view as: pick a person or a key.".into()),
        None => Err("Member unavailable on the scopes you administer.".into()),
    }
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

/// ACCESS-77: the principal `member` stands for — what the quota service
/// asks, as its caller, to read a member's usage from the users page. An
/// admin of `*`'s alone (the method is `everywhere`; asked again here).
pub(super) fn principal_of(store: &Store, access: &Access, user: &VerifiedUser, member: &MemberId) -> DirectoryEvent {
    if !global_admin(store, user) {
        return unavailable();
    }
    match find(store, access, user, member) {
        Some(Grantee::Principal(principal)) => DirectoryEvent::Principal { principal },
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::Held;

    #[test]
    fn registration_without_grants_is_visible_only_to_the_global_admin() {
        let store = Store::new();
        let access = Access::for_tests();
        let principal: Principal = "oidc:workos/user_test".parse().unwrap();
        let subject = Grantee::Principal(principal.clone());
        let identity = crate::members::MemberIdentity {
            username: None,
            email: Some("reader@example.org".into()),
            provider: Some("workos".into()),
            method: None,
        };
        let account = crate::store::RegisteredAccount { identity, joined_at: Some("2026-12-04T12:00:00Z".into()) };
        store.set_registered_accounts([(principal, account)].into_iter().collect());
        let admin = |scope| {
            VerifiedUser::for_tests(
                &access,
                "apikey:operator".parse().unwrap(),
                vec![(scope, Role::Admin)],
            )
        };
        let global = admin(Held::Everywhere);
        let scoped = admin(Held::Org("example".parse().unwrap()));
        assert!(entries(&store, &access, &global).iter().any(
            |row| matches!(row,DirectoryEvent::Registered {member,joined_at:Some(at),..} if *member==id(&subject) && at=="2026-12-04T12:00:00Z")
        ));
        assert_eq!(
            find(&store, &access, &global, &id(&subject)),
            Some(subject.clone())
        );
        assert!(!entries(&store, &access, &scoped)
            .iter()
            .any(|row| matches!(row, DirectoryEvent::Registered { .. })));
        assert!(find(&store, &access, &scoped, &id(&subject)).is_none());
        assert!(access.stored().is_empty());
        store.set_registered_accounts(Default::default());
        assert!(find(&store, &access, &global, &id(&subject)).is_none());
    }

    /// ACCESS-77: a registered person's own organization is listed marked
    /// `personal`, and they are still listed as registered beside it (no
    /// grant given); `principal_of` answers their principal to an admin of
    /// `*` alone.
    #[tokio::test]
    async fn an_own_organization_is_marked_and_leaves_a_registration_listed() {
        let store = Arc::new(Store::new());
        let access = Access::for_tests();
        access.attach(store.clone());
        let principal: Principal = "oidc:workos/user_ada".parse().unwrap();
        let subject = Grantee::Principal(principal.clone());
        let identity = crate::members::MemberIdentity {
            username: Some("Ada".into()),
            email: Some("ada@example.org".into()),
            provider: Some("workos".into()),
            method: None,
        };
        let made = store.keep_registered_accounts([(principal.clone(), crate::store::RegisteredAccount { identity, joined_at: None })].into_iter().collect()).await.unwrap();
        assert_eq!(made.len(), 1);
        let admin = |scope| VerifiedUser::for_tests(&access, "apikey:operator".parse().unwrap(), vec![(scope, Role::Admin)]);
        let global = admin(Held::Everywhere);
        let rows = entries(&store, &access, &global);
        let mine: Vec<_> = rows
            .iter()
            .filter_map(|row| match row {
                DirectoryEvent::Entry { member, scope, role, personal, .. } if *member == id(&subject) => Some((scope.text(), *role, *personal)),
                _ => None,
            })
            .collect();
        assert_eq!(mine, [("ada@example.org:".to_string(), Role::Admin, true)], "ACCESS-79: admin in it");
        assert!(rows.iter().any(|row| matches!(row, DirectoryEvent::Registered { member, .. } if *member == id(&subject))), "still registered, no grant given");
        let json = serde_json::to_value(&rows).unwrap();
        assert!(json.as_array().unwrap().iter().all(|r| r["type"] != "entry" || r.get("principal").is_none()), "no principal on the page");
        assert!(matches!(principal_of(&store, &access, &global, &id(&subject)), DirectoryEvent::Principal { principal: p } if p == principal));
        let scoped = admin(Held::Org("ada@example.org".parse().unwrap()));
        assert!(matches!(principal_of(&store, &access, &scoped, &id(&subject)), DirectoryEvent::Error { .. }), "a scoped admin is told nothing");
    }
}
