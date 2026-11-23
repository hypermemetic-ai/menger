//! ACCESS-66: the access requests store — a request kept and asked again,
//! durably; at most sixteen open; withdrawn by its own principal alone;
//! approved as a grant and a close in one write, inside its organization,
//! never replacing a held role unasked; declined; each decided once; by an
//! admin of its organization or of `*` alone; carried by a rename, taken by
//! a delete.

use super::*;
use crate::access::AdminOf;
use crate::address::{OrgId, ShortcodeId};
use crate::members::{Grant, Role, Scope};
use crate::vocab::{GrantedBy, Grantee, Principal, RequestId, RequestState};
use std::path::Path;

const ADA: &str = "key:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const BOB: &str = "key:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const DEC: &str = "key:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

fn who(p: &str) -> Principal {
    p.parse().unwrap()
}

fn org(name: &str) -> OrgId {
    OrgId::new(name).unwrap()
}

fn docs(o: &str) -> Scope {
    Scope::Shortcode { org: org(o), id: ShortcodeId::new("DOCS") }
}

fn by() -> GrantedBy {
    GrantedBy::Principal(who(DEC))
}

fn admin(scope: Scope) -> AdminOf {
    AdminOf::for_tests(scope)
}

/// acme and other, beside the first organization.
async fn store_at(path: &Path) -> Store {
    let s = Store::open(path).unwrap();
    for name in ["acme", "other"] {
        s.create_org(SYS, name, None).await.unwrap();
    }
    s
}

fn approved(a: Result<Approval, StoreError>) -> (crate::members::AccessRequest, Grant) {
    match a.unwrap() {
        Approval::Approved { request, grant } => (request, grant),
        held => panic!("not approved: {held:?}"),
    }
}

async fn ask(s: &Store, p: &str, o: &str, role: Role, note: Option<&str>) -> Result<crate::members::AccessRequest, StoreError> {
    s.request_access(&who(p), Some("Ada".into()), &org(o), role, note.map(str::to_string)).await
}

#[tokio::test]
async fn a_request_is_kept_asked_again_as_itself_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let s = store_at(&path).await;
    let made = ask(&s, ADA, "acme", Role::AgentUser, Some("to attach my laptop")).await.unwrap();
    assert_eq!((made.org.as_str(), made.role, made.state, made.note.as_deref(), made.name.as_deref()), ("acme", Role::AgentUser, RequestState::Open, Some("to attach my laptop"), Some("Ada")));
    assert_eq!((made.decided_at, made.decided_by.clone(), made.granted_scope.clone()), (None, None, None));
    let again = ask(&s, ADA, "acme", Role::AgentUser, Some("still need it")).await.unwrap();
    assert_eq!((again.id, again.note.as_deref(), again.asked_at), (made.id, Some("still need it"), made.asked_at), "the same request, the later note");
    let bare = ask(&s, ADA, "acme", Role::AgentUser, None).await.unwrap();
    assert_eq!((bare.id, bare.note.as_deref()), (made.id, Some("still need it")), "no note keeps the one there");
    let other_role = ask(&s, ADA, "acme", Role::Viewer, None).await.unwrap();
    assert_ne!(other_role.id, made.id, "another role is another request");
    assert_eq!(s.access_requests_of(&who(ADA), None, None, 100).0.len(), 2);
    // Refused: admin, and an organization there is not.
    let e = ask(&s, ADA, "acme", Role::Admin, None).await.unwrap_err();
    assert!(e.to_string().contains("admin is given by an admin, never asked for"), "{e}");
    assert!(matches!(ask(&s, ADA, "nosuchorg", Role::Viewer, None).await.unwrap_err(), StoreError::NoOrg(_)));
    drop(s);

    let s = Store::open(&path).unwrap();
    let kept = s.access_request(made.id).unwrap();
    assert_eq!(kept, bare, "durably, as it was");
    // The unique open index holds after a restart too: asked again, the same one.
    assert_eq!(ask(&s, ADA, "acme", Role::AgentUser, None).await.unwrap().id, made.id);
}

#[tokio::test]
async fn sixteen_open_requests_are_the_most() {
    let dir = tempfile::tempdir().unwrap();
    let s = store_at(&dir.path().join("t.db")).await;
    for name in ["third", "fourth"] {
        s.create_org(SYS, name, None).await.unwrap();
    }
    let roles = [Role::Chatter, Role::AgentUser, Role::Viewer, Role::Deployer, Role::Editor];
    let asks: Vec<(&str, Role)> = ["acme", "other", "third", "fourth"].into_iter().flat_map(|o| roles.map(|r| (o, r))).collect();
    for (o, r) in &asks[..OPEN_MAX] {
        ask(&s, ADA, o, *r, None).await.unwrap();
    }
    let e = ask(&s, ADA, asks[OPEN_MAX].0, asks[OPEN_MAX].1, None).await.unwrap_err().to_string();
    assert!(e.contains("16 requests are open") && e.contains("withdraw"), "{e}");
    // Asked again, an open one is no new one; withdrawn, one more fits.
    ask(&s, ADA, asks[0].0, asks[0].1, Some("again")).await.unwrap();
    let first = s.access_requests_of(&who(ADA), None, None, 100).0.into_iter().last().unwrap();
    s.withdraw_access(&who(ADA), None, first.id).await.unwrap();
    ask(&s, ADA, asks[OPEN_MAX].0, asks[OPEN_MAX].1, None).await.unwrap();
    // Another principal counts its own.
    ask(&s, BOB, "acme", Role::Viewer, None).await.unwrap();
}

#[tokio::test]
async fn a_request_is_withdrawn_by_its_own_principal_alone_and_decided_once() {
    let dir = tempfile::tempdir().unwrap();
    let s = store_at(&dir.path().join("t.db")).await;
    let r = ask(&s, ADA, "acme", Role::Viewer, None).await.unwrap();
    let theirs = s.withdraw_access(&who(BOB), None, r.id).await.unwrap_err().to_string();
    let none = s.withdraw_access(&who(BOB), None, RequestId::stored(999).unwrap()).await.unwrap_err().to_string();
    assert_eq!((theirs.as_str(), none.as_str()), (format!("no request {}", r.id).as_str(), "no request 999"), "another's is one there is not");
    let gone = s.withdraw_access(&who(ADA), None, r.id).await.unwrap();
    assert_eq!((gone.state, gone.decided_by.clone()), (RequestState::Withdrawn, Some(GrantedBy::Principal(who(ADA)))));
    assert!(gone.decided_at.is_some());
    for e in [
        s.withdraw_access(&who(ADA), None, r.id).await.unwrap_err(),
        s.decline_access(SYS, r.id, None, (by(), Some("Dee".into()))).await.unwrap_err(),
        s.approve_access(SYS, SYS, r.id, None, false, (by(), Some("Dee".into()))).await.map(|_| ()).unwrap_err(),
    ] {
        assert!(e.to_string().contains(&format!("request {} is withdrawn", r.id)), "{e}");
    }
    // Declined with a note: said so, and decided once.
    let d = ask(&s, ADA, "acme", Role::Viewer, None).await.unwrap();
    assert_ne!(d.id, r.id, "a closed request is no open one: asked again, a new one");
    let declined = s.decline_access(admin(Scope::Org(org("acme"))), d.id, Some("not this quarter".into()), (by(), Some("Dee".into()))).await.unwrap();
    assert_eq!((declined.state, declined.decided_by.clone(), declined.decision_note.as_deref()), (RequestState::Declined, Some(by()), Some("not this quarter")));
    assert_eq!(declined.decided_by_name.as_deref(), Some("Dee"), "the decider's name, kept");
    let e = s.approve_access(SYS, SYS, d.id, None, false, (by(), Some("Dee".into()))).await.map(|_| ()).unwrap_err().to_string();
    assert!(e.contains("is declined"), "{e}");
    let mine = s.access_requests_of(&who(ADA), Some(RequestState::Declined), None, 10).0;
    assert_eq!(mine, [declined]);
}

#[tokio::test]
async fn an_approval_is_the_grant_and_the_close_inside_the_organization() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let s = store_at(&path).await;
    let acme = || Scope::Org(org("acme"));
    let r = ask(&s, ADA, "acme", Role::Editor, None).await.unwrap();

    // Another organization's admin, or a shortcode's: as for none.
    for wrong in [admin(Scope::Org(org("other"))), admin(docs("acme"))] {
        let e = s.approve_access(wrong, admin(acme()), r.id, None, false, (by(), Some("Dee".into()))).await.map(|_| ()).unwrap_err().to_string();
        assert_eq!(e, format!("no request {}", r.id));
    }
    // A scope outside it, or `*`: refused, and it stays open.
    for outside in [docs("other"), Scope::Org(org("other")), Scope::Everywhere] {
        let e = s.approve_access(SYS, SYS, r.id, Some(outside.clone()), false, (by(), Some("Dee".into()))).await.map(|_| ()).unwrap_err().to_string();
        assert!(e.contains("is not in acme"), "{outside}: {e}");
    }
    // The proof for the scope granted on, exactly.
    let e = s.approve_access(admin(acme()), admin(acme()), r.id, Some(docs("acme")), false, (by(), Some("Dee".into()))).await.map(|_| ()).unwrap_err();
    assert!(e.to_string().contains("needs admin on its scope"), "{e}");
    // A role held there already: named, and kept, unless replaced.
    s.grant(SYS, Grant { principal: Grantee::Principal(who(ADA)), scope: acme(), role: Role::Viewer, granted_by: GrantedBy::Operator, at: 1 }).await.unwrap();
    let held = s.approve_access(admin(Scope::Everywhere), admin(acme()), r.id, None, false, (by(), Some("Dee".into()))).await.unwrap();
    assert!(matches!(&held, Approval::Held { request, role: Role::Viewer, scope } if *scope == acme() && request.state == RequestState::Open), "{held:?}");
    assert_eq!(s.access_request(r.id).unwrap().state, RequestState::Open, "every refusal left it open");
    assert_eq!(s.grants_of(SYS, ADA).iter().map(|g| g.role).collect::<Vec<_>>(), [Role::Viewer]);

    let (request, grant) = approved(s.approve_access(admin(acme()), admin(acme()), r.id, None, true, (by(), Some("Dee".into()))).await);
    assert_eq!(request.decided_by_name.as_deref(), Some("Dee"));
    assert_eq!((grant.scope.clone(), grant.role, grant.granted_by.clone()), (acme(), Role::Editor, by()));
    assert_eq!((request.state, request.granted_scope.clone(), request.decided_by.clone()), (RequestState::Granted, Some(acme()), Some(by())));
    drop(s);
    let s = Store::open(&path).unwrap();
    assert_eq!(s.access_request(r.id).unwrap(), request, "durably");
    assert_eq!(s.grants_of(SYS, ADA).iter().map(|g| (g.scope.clone(), g.role)).collect::<Vec<_>>(), [(acme(), Role::Editor)], "the grant with it");

    // Narrower: on a shortcode in it.
    let r = ask(&s, BOB, "acme", Role::Viewer, None).await.unwrap();
    let (request, grant) = approved(s.approve_access(admin(acme()), admin(docs("acme")), r.id, Some(docs("acme")), false, (by(), None)).await);
    assert_eq!((grant.scope.clone(), request.granted_scope), (docs("acme"), Some(docs("acme"))));
}

#[tokio::test]
async fn an_admin_reads_the_requests_to_its_organizations_newest_first_paged() {
    let dir = tempfile::tempdir().unwrap();
    let s = store_at(&dir.path().join("t.db")).await;
    let a1 = ask(&s, ADA, "acme", Role::Viewer, None).await.unwrap();
    let o1 = ask(&s, ADA, "other", Role::Viewer, None).await.unwrap();
    let a2 = ask(&s, BOB, "acme", Role::Viewer, None).await.unwrap();
    let a3 = ask(&s, BOB, "acme", Role::Editor, None).await.unwrap();
    s.withdraw_access(&who(BOB), None, a3.id).await.unwrap();
    let ids = |rows: &[crate::members::AccessRequest]| rows.iter().map(|r| r.id).collect::<Vec<_>>();
    let acme = [org("acme")];
    let (rows, next, remaining) = s.access_requests_to(Some(&acme), RequestState::Open, None, 1);
    assert_eq!((ids(&rows), next, remaining), (vec![a2.id], Some(a2.id), 1), "open ones, newest first");
    let (rows, next, remaining) = s.access_requests_to(Some(&acme), RequestState::Open, next, 1);
    assert_eq!((ids(&rows), next, remaining), (vec![a1.id], None, 0));
    assert_eq!(ids(&s.access_requests_to(Some(&acme), RequestState::Withdrawn, None, 10).0), [a3.id]);
    assert_eq!(ids(&s.access_requests_to(None, RequestState::Open, None, 10).0), [a2.id, o1.id, a1.id], "every organization's");
    assert!(s.access_requests_to(Some(&[]), RequestState::Open, None, 10).0.is_empty(), "none administered, none read");
    assert_eq!(ids(&s.access_requests_of(&who(ADA), None, None, 10).0), [o1.id, a1.id], "its own, newest first");
}

#[tokio::test]
async fn a_rename_carries_the_requests_and_a_delete_takes_them() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let s = store_at(&path).await;
    let r = ask(&s, ADA, "acme", Role::Viewer, None).await.unwrap();
    s.rename_org(SYS, "acme", "acme-co").await.unwrap();
    assert_eq!(s.access_request(r.id).unwrap().org.as_str(), "acme-co");
    assert_eq!(s.org_now(&org("acme")), Some(org("acme-co")), "a name it had finds it");
    s.delete_org(SYS, "acme-co").await.unwrap();
    assert!(s.access_request(r.id).is_none() && s.access_requests_of(&who(ADA), None, None, 10).0.is_empty());
    drop(s);
    let s = Store::open(&path).unwrap();
    assert!(s.access_request(r.id).is_none(), "gone, durably");
}
