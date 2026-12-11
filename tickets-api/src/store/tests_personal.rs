//! V2-41: a person's own organization — made with their first grant (by
//! name, through a team, as a new organization's admin), never for a key;
//! always admin in it (ACCESS-79; editor before); never deleted; backfilled
//! at a start.

use super::*;
use crate::address::OrgId;
use crate::members::{Grant, Role, Scope};
use crate::vocab::{GrantedBy, Grantee, Principal, TeamName};

const ADA: &str = "oidc:workos/user_01ADA";
const GRACE: &str = "idp:0b1c2d3e-4f50-6172-8394-a5b6c7d8e9f0";
const LIN: &str = "nostr:1111111111111111111111111111111111111111111111111111111111111111";
const BUILDER: &str = "key:54a9677a62e4289ee5a2d0a4751a6f188abafd8b1f2b2d4019ec0768eb3b0d28";

fn hyper() -> OrgId {
    OrgId::new(OrgId::HYPERMEMETIC).unwrap()
}

fn sc(id: &str) -> Scope {
    Scope::Shortcode { org: hyper(), id: crate::address::ShortcodeId::new(id) }
}

fn grant(principal: &str, scope: Scope, role: Role) -> Grant {
    Grant { principal: principal.parse().unwrap(), scope, role, granted_by: GrantedBy::AuthGrant, at: 1 }
}

fn mine(p: &str) -> Scope {
    Scope::Org(personal_name(p, 10))
}

/// A store on a file of its own; the directory goes with the test.
async fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    let new = NewTicket { epic: "MENGER".into(), title: "menger".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
    s.create(SYS, new).await.unwrap();
    (dir, s)
}

/// The organizations someone owns, by name.
fn owned(s: &Store, p: &str) -> Vec<String> {
    s.orgs().into_iter().filter(|o| o.owner.as_ref().is_some_and(|w| w.as_str() == p)).map(|o| o.name.to_string()).collect()
}

fn role_on(s: &Store, p: &str, scope: &Scope) -> Option<Role> {
    s.grants(SYS).into_iter().find(|g| g.principal.to_string() == p && g.scope == *scope).map(|g| g.role)
}

#[test]
fn the_name_is_the_principal_hashed() {
    let name = personal_name(ADA, 10);
    assert!(name.as_str().starts_with("u-") && name.as_str().len() == 12, "{name}");
    assert_eq!(name, personal_name(ADA, 10));
    assert_ne!(name, personal_name(GRACE, 10));
    assert!(is_person(ADA) && is_person(GRACE) && is_person(LIN));
    assert!(!is_person(BUILDER) && !is_person("apikey:ci"));
}

#[tokio::test]
async fn a_persons_first_grant_makes_their_own_organization_once_and_they_are_admin_in_it() {
    let (_dir, s) = store().await;
    let before = s.orgs().len();
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    assert_eq!(owned(&s, ADA), vec![personal_name(ADA, 10).to_string()]);
    assert_eq!(role_on(&s, ADA, &mine(ADA)), Some(Role::Admin));
    let g = s.grants(SYS).into_iter().find(|g| g.scope == mine(ADA)).unwrap();
    assert_eq!(g.granted_by, GrantedBy::Personal);
    // A second grant makes nothing more.
    s.grant(SYS, grant(ADA, Scope::Org(hyper()), Role::Editor)).await.unwrap();
    assert_eq!(s.orgs().len(), before + 1);
    // And it is a real organization: its owner roots a shortcode there.
    let home = personal_name(ADA, 10);
    let new = NewTicket { epic: format!("{home}:NOTES"), title: "notes".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
    s.create(SYS, new).await.unwrap();
    assert_eq!(s.org(home.as_str()).unwrap().tickets, 1);
}

#[tokio::test]
async fn a_key_gets_no_organization_of_its_own() {
    let (_dir, s) = store().await;
    let before = s.orgs().len();
    s.grant(SYS, grant(BUILDER, Scope::Everywhere, Role::Editor)).await.unwrap();
    assert_eq!(s.orgs().len(), before);
}

#[tokio::test]
async fn a_team_grant_and_a_team_add_accept_its_people() {
    let (_dir, s) = store().await;
    let crew: TeamName = "crew".parse().unwrap();
    s.create_team(SYS, crew.clone(), &hyper(), GrantedBy::AuthGrant).await.unwrap();
    // Into a team that holds nothing: not accepted yet.
    s.add_to_team(SYS, &crew, &ADA.parse().unwrap(), GrantedBy::AuthGrant).await.unwrap();
    assert!(owned(&s, ADA).is_empty());
    // The team is granted: its people are.
    s.grant(SYS, Grant { principal: Grantee::Team(crew.clone()), scope: sc("MENGER"), role: Role::Viewer, granted_by: GrantedBy::AuthGrant, at: 1 }).await.unwrap();
    assert_eq!(owned(&s, ADA).len(), 1);
    // Added to a team that holds a grant: accepted.
    s.add_to_team(SYS, &crew, &GRACE.parse().unwrap(), GrantedBy::AuthGrant).await.unwrap();
    assert_eq!(owned(&s, GRACE).len(), 1);
}

#[tokio::test]
async fn a_new_organizations_admin_is_accepted_beside_it() {
    let (_dir, s) = store().await;
    let ada: Principal = ADA.parse().unwrap();
    s.create_org(SYS, "acme", Some((ada, GrantedBy::AuthGrant))).await.unwrap();
    assert_eq!(owned(&s, ADA).len(), 1);
    assert!(s.org("acme").unwrap().owner.is_none());
    assert_eq!(role_on(&s, ADA, &mine(ADA)), Some(Role::Admin));
}

#[tokio::test]
async fn the_owner_is_always_admin_and_the_organization_is_never_deleted() {
    let (_dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    let home = mine(ADA);
    assert_eq!(role_on(&s, ADA, &home), Some(Role::Admin));
    // ACCESS-79: below admin is refused.
    for role in [Role::Viewer, Role::Deployer, Role::Editor] {
        let e = s.grant(SYS, grant(ADA, home.clone(), role)).await.unwrap_err().to_string();
        assert!(e.contains("always admin"), "{e}");
    }
    // Its revoke: refused.
    let e = s.revoke(SYS, ADA.parse().unwrap(), home.clone()).await.unwrap_err().to_string();
    assert!(e.contains("always admin"), "{e}");
    assert_eq!(role_on(&s, ADA, &home), Some(Role::Admin));
    // Admin given again is admin still.
    s.grant(SYS, grant(ADA, home.clone(), Role::Admin)).await.unwrap();
    assert_eq!(role_on(&s, ADA, &home), Some(Role::Admin));
    // Someone else on it is anyone's grant.
    s.grant(SYS, grant(GRACE, home.clone(), Role::Viewer)).await.unwrap();
    assert!(s.revoke(SYS, GRACE.parse().unwrap(), home.clone()).await.unwrap());
    // Never deleted, empty as it is; renamed, still theirs.
    let name = personal_name(ADA, 10);
    let e = s.delete_org(SYS, name.as_str()).await.unwrap_err().to_string();
    assert!(e.contains("never deleted"), "{e}");
    s.rename_org(SYS, name.as_str(), "ada").await.unwrap();
    assert_eq!(owned(&s, ADA), vec!["ada".to_string()]);
    let e = s.revoke(SYS, ADA.parse().unwrap(), Scope::Org(OrgId::new("ada").unwrap())).await.unwrap_err().to_string();
    assert!(e.contains("always admin"), "{e}");
}

/// ACCESS-79 (owner, 2026-12-11: "backfill that behavior"): a file from
/// before it holds each owner as editor of their own organization — or,
/// by a hand's edit, nothing. A start gives each admin there, by name,
/// signed `personal-org`; the next start finds nothing to do, and nobody
/// else's grant is touched.
#[tokio::test]
async fn a_start_makes_each_owner_admin_of_their_own_organization_once() {
    let (dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    s.grant(SYS, grant(GRACE, sc("MENGER"), Role::Editor)).await.unwrap();
    s.grant(SYS, grant(BUILDER, Scope::Everywhere, Role::Editor)).await.unwrap();
    let (ada, grace) = (mine(ADA), mine(GRACE));
    s.grant(SYS, grant(BUILDER, ada.clone(), Role::Viewer)).await.unwrap();
    assert_eq!(s.ensure_owners_admin(SYS).await.unwrap(), Vec::<OrgId>::new(), "made as admin: nothing to raise");
    drop(s);
    // The file as a release before ACCESS-79 left it: Ada editor, Grace nothing.
    {
        let conn = rusqlite::Connection::open(dir.path().join("t.db")).unwrap();
        let n = conn.execute("UPDATE members SET role = 'editor' WHERE principal = ?1 AND granted_by = 'personal-org'", [ADA]).unwrap();
        assert_eq!(n, 1, "Ada's own grant, as V2-41 kept it");
        let n = conn.execute("DELETE FROM members WHERE principal = ?1 AND granted_by = 'personal-org'", [GRACE]).unwrap();
        assert_eq!(n, 1);
    }
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    assert_eq!((role_on(&s, ADA, &ada), role_on(&s, GRACE, &grace)), (Some(Role::Editor), None), "as the file said");
    let mut raised = s.ensure_owners_admin(SYS).await.unwrap();
    raised.sort();
    let mut want: Vec<OrgId> = [&ada, &grace].iter().filter_map(|sc| sc.org().cloned()).collect();
    want.sort();
    assert_eq!(raised, want);
    for (who, home) in [(ADA, &ada), (GRACE, &grace)] {
        let g = personal_grant(&s, who).expect("their own grant");
        assert_eq!((g.role, &g.scope), (Role::Admin, home), "{who}: admin, by name, signed personal-org");
    }
    assert_eq!(role_on(&s, BUILDER, &ada), Some(Role::Viewer), "another's grant in it is as it was");
    assert_eq!(role_on(&s, ADA, &sc("MENGER")), Some(Role::Viewer), "and theirs elsewhere");
    assert_eq!(s.ensure_owners_admin(SYS).await.unwrap(), Vec::<OrgId>::new(), "once");
    // And it is in the file: the next open reads admin.
    drop(s);
    let s = Store::open(&dir.path().join("t.db")).unwrap();
    assert_eq!((role_on(&s, ADA, &ada), role_on(&s, GRACE, &grace)), (Some(Role::Admin), Some(Role::Admin)));
    assert_eq!(s.ensure_owners_admin(SYS).await.unwrap(), Vec::<OrgId>::new());
}

#[tokio::test]
async fn a_taken_name_takes_more_of_the_hash() {
    let (_dir, s) = store().await;
    let short = personal_name(ADA, 10);
    s.create_org(SYS, short.as_str(), None).await.unwrap();
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    assert_eq!(owned(&s, ADA), vec![personal_name(ADA, 12).to_string()]);
}

#[tokio::test]
async fn the_backfill_gives_everyone_accepted_theirs_once_and_survives_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    {
        let s = Store::open(&path).unwrap();
        let new = NewTicket { epic: "MENGER".into(), title: "menger".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
        s.create(SYS, new).await.unwrap();
        // As a file from before V2-41 holds them: grants, no personal_orgs.
        let conn = rusqlite::Connection::open(&path).unwrap();
        for (p, scope) in [(ADA, "hypermemetic:MENGER"), (BUILDER, "*")] {
            members::store_row(&conn, p, scope, Role::Viewer, "auth.grant", 1).unwrap();
        }
    }
    let s = Store::open(&path).unwrap();
    let made = s.ensure_personal_orgs(SYS, &[LIN.to_string(), BUILDER.to_string()]).await.unwrap();
    let mut names: Vec<String> = made.iter().map(|o| o.to_string()).collect();
    names.sort();
    let mut want = vec![personal_name(ADA, 10).to_string(), personal_name(LIN, 10).to_string()];
    want.sort();
    assert_eq!(names, want);
    assert!(s.ensure_personal_orgs(SYS, &[LIN.to_string()]).await.unwrap().is_empty());
    drop(s);
    let s = Store::open(&path).unwrap();
    assert_eq!(owned(&s, ADA).len(), 1);
    assert_eq!(role_on(&s, ADA, &mine(ADA)), Some(Role::Admin));
    assert!(s.ensure_personal_orgs(SYS, &[]).await.unwrap().is_empty());
}

// ACCESS-72, the release that reads: an organization named by an email (a
// later release's file) opens and reads; this one writes no such name; the
// owner renames their own to a plain one.

fn owner_of(name: &str) -> crate::access::user::OwnerOf {
    crate::access::user::OwnerOf::for_tests(OrgId::new(name).unwrap())
}

#[tokio::test]
async fn a_file_with_an_organization_named_by_an_email_opens_and_reads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let made = personal_name(ADA, 10);
    {
        let s = Store::open(&path).unwrap();
        let new = NewTicket { epic: "MENGER".into(), title: "menger".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
        s.create(SYS, new).await.unwrap();
        s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
        let new = NewTicket { epic: format!("{made}:NOTES"), title: "notes".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
        s.create(SYS, new).await.unwrap();
    }
    // As a release that names by email leaves it: the name, an old name of
    // each kind kept as an alias, and the owner's grant on the new name.
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        let row: i64 = conn.query_row("SELECT id FROM orgs WHERE name = ?1", [made.as_str()], |r| r.get(0)).unwrap();
        conn.execute("UPDATE orgs SET name = 'ada@example.com' WHERE id = ?1", [row]).unwrap();
        conn.execute("INSERT INTO org_aliases (name, org) VALUES (?1, ?2), ('ada@old.example.com', ?2)", rusqlite::params![made.as_str(), row]).unwrap();
        conn.execute("UPDATE members SET scope = 'ada@example.com:' WHERE scope = ?1", [format!("{made}:")]).unwrap();
    }
    let s = Store::open(&path).unwrap();
    let email = OrgId::new("ada@example.com").unwrap();
    let org = s.org("ada@example.com").expect("it opens, named by the email");
    assert_eq!(org.owner.unwrap().as_str(), ADA);
    assert_eq!(org.roots, vec!["ada@example.com:NOTES".to_string()]);
    for old in [made.as_str(), "ada@old.example.com"] {
        assert_eq!(s.org(old).unwrap().name, email, "{old} still names it");
    }
    assert_eq!(role_on(&s, ADA, &Scope::Org(email.clone())), Some(Role::Admin), "the grant reads");
    assert_eq!(s.owner_of(&email).as_deref(), Some(ADA));
    // Its tickets by an address with the email, the old name, and an `under`.
    assert_eq!(s.get(SYS, "ada@example.com:NOTES-1").await.unwrap().id.to_string(), s.get(SYS, &format!("{made}:NOTES-1")).await.unwrap().id.to_string());
    let q = Filtered { lens: Lens::parse("under ada@example.com:").unwrap(), epic: None, status: None, parent: None, keep: None };
    assert_eq!(s.filtered_page(SYS, &q, None, None, None).unwrap().tickets.len(), 1);
    // A scope, a stored scope and a ceiling take it.
    assert_eq!(crate::members::scope_of("ada@example.com:").unwrap(), "ada@example.com:");
    assert_eq!(crate::members::Scope::stored("ada@example.com:NOTES"), Some(Scope::Shortcode { org: email.clone(), id: crate::address::ShortcodeId::new("NOTES") }));
    assert_eq!(crate::vocab::ceiling_scope_of("ada@example.com:").unwrap(), "ada@example.com:");
    // And the owner may take it back to a plain name, which every release opens.
    let back = s.rename_org(owner_of("ada@example.com"), "ada@example.com", "ada").await.unwrap();
    assert!(back.aliases.contains(&"ada@example.com".to_string()), "{back:?}");
}

#[tokio::test]
async fn the_owner_renames_their_own_and_no_other() {
    let (_dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    s.grant(SYS, grant(GRACE, sc("MENGER"), Role::Viewer)).await.unwrap();
    let (ada, grace) = (personal_name(ADA, 10), personal_name(GRACE, 10));
    // Ada's proof on Grace's organization: refused, nothing moved.
    assert!(s.rename_org(owner_of(ada.as_str()), grace.as_str(), "mine").await.is_err());
    assert_eq!(owned(&s, GRACE), vec![grace.to_string()]);
    // Nor on an organization that is no one's own.
    assert!(s.rename_org(owner_of("hypermemetic"), "hypermemetic", "mine").await.is_err());
    // Her own: renamed, the old name an alias.
    let org = s.rename_org(owner_of(ada.as_str()), ada.as_str(), "ada-lab").await.unwrap();
    assert_eq!((org.name.as_str(), org.aliases.clone()), ("ada-lab", vec![ada.to_string()]));
    // A taken name is refused, in words, naming no one else's organization.
    s.rename_org(SYS, grace.as_str(), "grace").await.unwrap();
    let e = s.rename_org(owner_of("ada-lab"), "ada-lab", grace.as_str()).await.unwrap_err().to_string();
    assert!(e.contains("is taken") && !e.contains("`grace`"), "{e}");
    assert_eq!(owned(&s, ADA), vec!["ada-lab".to_string()]);
}

// ACCESS-72, the release that writes: a person's own organization is named
// by their email, once, while its name is still the one the service made; a
// given name is never replaced.

fn emailed(email: &str) -> crate::members::MemberIdentity {
    crate::members::MemberIdentity { username: None, email: Some(email.into()), provider: Some("workos".into()), method: None }
}

#[tokio::test]
async fn a_sign_in_with_an_email_names_the_organization_and_the_old_name_still_resolves() {
    let (_dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    let made = personal_name(ADA, 10);
    // No email yet: nothing to name it by.
    assert!(s.name_own_org(ADA).await.is_none());
    s.keep_member_identity(ADA.into(), emailed("Ada@Example.com"), 10).await;
    let org = s.name_own_org(ADA).await.expect("named");
    assert_eq!(org.name.as_str(), "ada@example.com");
    assert_eq!(org.aliases, vec![made.to_string()]);
    assert_eq!(owned(&s, ADA), vec!["ada@example.com".to_string()]);
    // The old name still opens it, in a name and in an address.
    assert_eq!(s.org(made.as_str()).unwrap().name.as_str(), "ada@example.com");
    let new = NewTicket { epic: format!("{made}:NOTES"), title: "notes".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
    s.create(SYS, new).await.unwrap();
    assert_eq!(s.org("ada@example.com").unwrap().roots, vec!["ada@example.com:NOTES".to_string()]);
    // The grant on it moved with it; the owner is still admin there.
    assert_eq!(role_on(&s, ADA, &Scope::Org(OrgId::new("ada@example.com").unwrap())), Some(Role::Admin));
    // Once: a later sign-in, even with another email, names nothing.
    s.keep_member_identity(ADA.into(), emailed("ada@other.example.com"), 20).await;
    assert!(s.name_own_org(ADA).await.is_none());
    assert_eq!(owned(&s, ADA), vec!["ada@example.com".to_string()]);
}

#[tokio::test]
async fn a_verified_sign_in_names_it_behind_the_call() {
    let (_dir, s) = store().await;
    let s = std::sync::Arc::new(s);
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    s.observe_member_identity(ADA, || (emailed("ada@example.com"), 10));
    for _ in 0..200 {
        if owned(&s, ADA) == vec!["ada@example.com".to_string()] {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(owned(&s, ADA), vec!["ada@example.com".to_string()]);
    assert!(!s.names_unmade(ADA));
}

#[tokio::test]
async fn an_email_known_at_the_first_grant_names_it_from_birth() {
    let (_dir, s) = store().await;
    s.keep_member_identity(ADA.into(), emailed("ada@example.com"), 10).await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    assert_eq!(owned(&s, ADA), vec!["ada@example.com".to_string()]);
    assert!(s.org("ada@example.com").unwrap().aliases.is_empty());
    assert!(!s.names_unmade(ADA));
}

#[tokio::test]
async fn a_given_name_is_never_replaced() {
    let (_dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    s.grant(SYS, grant(GRACE, sc("MENGER"), Role::Viewer)).await.unwrap();
    // The owner renamed hers; an admin renamed Grace's.
    s.rename_org(owner_of(personal_name(ADA, 10).as_str()), personal_name(ADA, 10).as_str(), "ada").await.unwrap();
    s.rename_org(SYS, personal_name(GRACE, 10).as_str(), "grace-lab").await.unwrap();
    for (p, email, name) in [(ADA, "ada@example.com", "ada"), (GRACE, "grace@example.com", "grace-lab")] {
        s.keep_member_identity(p.into(), emailed(email), 10).await;
        assert!(s.name_own_org(p).await.is_none(), "{p}");
        assert_eq!(owned(&s, p), vec![name.to_string()]);
    }
}

#[tokio::test]
async fn two_principals_with_one_email_get_two_names() {
    let (_dir, s) = store().await;
    for p in [ADA, GRACE] {
        s.grant(SYS, grant(p, sc("MENGER"), Role::Viewer)).await.unwrap();
        s.keep_member_identity(p.into(), emailed("shared@example.com"), 10).await;
        s.name_own_org(p).await.expect("named");
    }
    assert_eq!(owned(&s, ADA), vec!["shared@example.com".to_string()]);
    assert_eq!(owned(&s, GRACE), vec!["shared@example.com-2".to_string()]);
    assert_eq!(s.org("shared@example.com-2").unwrap().owner.unwrap().as_str(), GRACE);
}

#[tokio::test]
async fn a_name_from_before_is_read_as_made_and_the_mark_survives_a_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    {
        let s = Store::open(&path).unwrap();
        let new = NewTicket { epic: "MENGER".into(), title: "menger".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
        s.create(SYS, new).await.unwrap();
        s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
        s.grant(SYS, grant(GRACE, sc("MENGER"), Role::Viewer)).await.unwrap();
        s.rename_org(SYS, personal_name(GRACE, 10).as_str(), "grace").await.unwrap();
    }
    // As a file from before ACCESS-72 holds them: no `made` column.
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE p2 (org INTEGER PRIMARY KEY, principal TEXT NOT NULL UNIQUE); INSERT INTO p2 SELECT org, principal FROM personal_orgs; DROP TABLE personal_orgs; ALTER TABLE p2 RENAME TO personal_orgs;").unwrap();
    }
    let s = Store::open(&path).unwrap();
    // Ada's still has the hash: made. Grace's was renamed before: given.
    assert!(s.names_unmade(ADA) && !s.names_unmade(GRACE));
    s.keep_member_identity(ADA.into(), emailed("ada@example.com"), 10).await;
    s.name_own_org(ADA).await.expect("named");
    drop(s);
    let s = Store::open(&path).unwrap();
    assert!(!s.names_unmade(ADA));
    assert_eq!(owned(&s, ADA), vec!["ada@example.com".to_string()]);
}

#[tokio::test]
async fn an_email_is_a_scope_an_under_and_a_ceiling() {
    let (_dir, s) = store().await;
    s.keep_member_identity(ADA.into(), emailed("ada+x@example.com"), 10).await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    let new = NewTicket { epic: "ada+x@example.com:NOTES".into(), title: "notes".into(), kind: Kind::Scope, severity: None, blocked_by: Vec::new(), parent: None, path: None, body: String::new() };
    let key = s.create(SYS, new).await.unwrap().id;
    assert_eq!(crate::members::scope_of("ada+x@example.com:").unwrap(), "ada+x@example.com:");
    assert_eq!(crate::members::Scope::stored("ada+x@example.com:"), Some(Scope::Org(OrgId::new("ada+x@example.com").unwrap())));
    assert_eq!(crate::members::scope_of("under ada+x@example.com:NOTES-1").unwrap(), "under ada+x@example.com:NOTES-1");
    assert_eq!(crate::vocab::ceiling_scope_of("ada+x@example.com:").unwrap(), "ada+x@example.com:");
    let lens = Lens::parse("under ada+x@example.com:").unwrap();
    let q = Filtered { lens, epic: None, status: None, parent: None, keep: None };
    let page = s.filtered_page(SYS, &q, None, None, None).unwrap();
    assert_eq!(page.tickets.iter().map(|t| t.id.to_string()).collect::<Vec<_>>(), vec![key.to_string()]);
}

#[tokio::test]
async fn this_release_writes_an_email_as_a_name() {
    let (_dir, s) = store().await;
    s.grant(SYS, grant(ADA, sc("MENGER"), Role::Viewer)).await.unwrap();
    let mine = personal_name(ADA, 10);
    let org = s.rename_org(owner_of(mine.as_str()), mine.as_str(), "ada@example.com").await.unwrap();
    assert_eq!((org.name.as_str(), org.aliases.clone()), ("ada@example.com", vec![mine.to_string()]));
    assert!(!s.names_unmade(ADA), "renamed by its owner: never named by the email again");
    assert_eq!(s.create_org(SYS, "lab@example.com", None).await.unwrap().0.name.as_str(), "lab@example.com");
}

#[test]
fn every_name_the_service_makes_is_plain() {
    for n in (10..=60).step_by(2) {
        assert!(personal_name(ADA, n).is_plain(), "{n}");
    }
}

// ACCESS-77 (owner, 2026-12-08: "Org on sign-up"): a person's own
// organization is made when they are first registered, at their first
// sign-in, and by the backfill over the registrations — not only at a first
// grant. That it is not acceptance is the access layer's (access/tests.rs).

fn registration(email: &str) -> RegisteredAccount {
    RegisteredAccount { joined_at: None, identity: crate::members::MemberIdentity { username: None, email: Some(email.into()), provider: Some("workos".into()), method: None } }
}

fn personal_grant(s: &Store, p: &str) -> Option<Grant> {
    s.grants(SYS).into_iter().find(|g| g.principal.to_string() == p && g.granted_by == GrantedBy::Personal)
}

#[tokio::test]
async fn a_registration_makes_a_persons_own_organization_by_their_email_once() {
    let (_dir, s) = store().await;
    let accounts = [(ADA.parse::<Principal>().unwrap(), registration("Ada@Example.org"))].into_iter().collect();
    let made = s.keep_registered_accounts(accounts).await.unwrap();
    assert_eq!(made.iter().map(|o| o.to_string()).collect::<Vec<_>>(), vec!["ada@example.org".to_string()]);
    assert_eq!(owned(&s, ADA), vec!["ada@example.org".to_string()]);
    let g = personal_grant(&s, ADA).expect("admin in it, as their own");
    assert_eq!((g.role, g.scope), (Role::Admin, Scope::Org(OrgId::new("ada@example.org").unwrap())));
    assert_eq!(s.grants(SYS).iter().filter(|g| g.principal.to_string() == ADA).count(), 1, "nothing else is granted");
    // The next poll of the same list makes none.
    let again = [(ADA.parse::<Principal>().unwrap(), registration("ada@example.org"))].into_iter().collect();
    assert!(s.keep_registered_accounts(again).await.unwrap().is_empty());
    assert_eq!(owned(&s, ADA).len(), 1);
}

#[tokio::test]
async fn a_first_sign_in_makes_a_persons_own_organization_and_a_key_none() {
    let (_dir, s) = store().await;
    let made = s.ensure_own_org(GRACE, Some("grace@example.org".into())).await.unwrap();
    assert_eq!(made.map(|o| o.to_string()).as_deref(), Some("grace@example.org"));
    assert!(s.has_own_org(GRACE));
    assert_eq!(role_on(&s, GRACE, &Scope::Org(OrgId::new("grace@example.org").unwrap())), Some(Role::Admin));
    assert!(s.ensure_own_org(GRACE, Some("grace@example.org".into())).await.unwrap().is_none(), "once");
    // A sign-in that says no email: the name the service makes.
    assert_eq!(s.ensure_own_org(LIN, None).await.unwrap(), Some(personal_name(LIN, 10)));
    assert!(s.ensure_own_org(BUILDER, Some("builder@example.org".into())).await.unwrap().is_none(), "a key has none");
    assert!(!s.has_own_org(BUILDER));
}

#[tokio::test]
async fn the_backfill_gives_every_registered_person_theirs() {
    let (_dir, s) = store().await;
    let accounts = [
        (ADA.parse::<Principal>().unwrap(), registration("ada@example.org")),
        (GRACE.parse::<Principal>().unwrap(), registration("grace@example.org")),
    ];
    // As at a start: the list is there, nothing made of it yet.
    s.set_registered_accounts(accounts.into_iter().collect());
    let mut made: Vec<String> = s.ensure_personal_orgs(SYS, &[]).await.unwrap().iter().map(|o| o.to_string()).collect();
    made.sort();
    assert_eq!(made, vec!["ada@example.org".to_string(), "grace@example.org".to_string()]);
    assert!(s.ensure_personal_orgs(SYS, &[]).await.unwrap().is_empty());
}
