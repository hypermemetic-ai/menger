//! ACCESS-77: `session.view_as`'s logic — the member found as the users
//! page names them ([`crate::members_activation::viewable`]), then a
//! session minted for them ([`Access::mint_view_as`]).

use super::*;

/// `session.view_as`'s answer: the view's session, or the refusal in band.
pub(super) fn view_as(store: Option<&Store>, access: &Access, user: &VerifiedUser, member: &MemberId) -> SessionEvent {
    let Some(store) = store else {
        return SessionEvent::Error { message: "this menger opens no view as a member".into() };
    };
    let minted = crate::members_activation::viewable(store, access, user, member)
        .and_then(|(principal, name)| access.mint_view_as(user, &principal, &name).map(|m| (m, name)));
    match minted {
        Ok((m, name)) => SessionEvent::ViewAs { token: m.token, name, expires_at: m.expires_at },
        Err(message) => SessionEvent::Error { message },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::{is_view_as, view_as_refuses, Held, SessionCheck, SessionMint, CEILING_KEY, VIEW_AS_KEY};
    use crate::members::Role;
    use crate::vocab::{Grantee, Principal};
    use plexus_rpc::core::plexus::AuthContext;
    use std::sync::Mutex;

    /// A session table that keeps what it minted.
    #[derive(Default)]
    struct Table(Mutex<Vec<AuthContext>>);
    impl SessionCheck for Table {
        fn alive(&self, _: &str) -> bool {
            true
        }
        fn key(&self) -> &str {
            "menger_session"
        }
    }
    impl SessionMint for Table {
        fn mint(&self, ctx: AuthContext, ttl: i64) -> Result<(String, i64), String> {
            self.0.lock().unwrap().push(ctx);
            Ok((format!("mgs_{}", self.0.lock().unwrap().len()), 1_000 + ttl))
        }
        fn end_key(&self, _: &str) -> bool {
            true
        }
    }

    /// The users page's id of `subject` (ACCESS-65's, as the directory makes it).
    fn id_of(subject: &Grantee) -> MemberId {
        use sha2::{Digest, Sha256};
        MemberId::stored(format!("{:x}", Sha256::digest(format!("menger/member/{subject}"))))
    }

    fn member_id(p: &str) -> MemberId {
        id_of(&Grantee::Principal(p.parse::<Principal>().unwrap()))
    }

    /// An admin of `*` views as a registered person: a session for their
    /// principal, held to `viewer@*`, half an hour, marked with the admin;
    /// a scoped admin, a team and a view-as session itself are refused.
    #[test]
    fn a_global_admin_views_as_a_person_and_no_one_else_does() {
        let table = Arc::new(Table::default());
        let access = Access::for_tests().minting(table.clone());
        let store = Store::new();
        let person = "oidc:workos/user_view";
        let identity = crate::members::MemberIdentity { username: None, email: Some("reader@example.org".into()), provider: Some("workos".into()), method: None };
        store.set_registered_accounts([(person.parse().unwrap(), identity)].into_iter().collect());
        let admin = |held| VerifiedUser::for_tests(&access, "apikey:operator".parse().unwrap(), vec![(held, Role::Admin)]);

        let event = view_as(Some(&store), &access, &admin(Held::Everywhere), &member_id(person));
        let SessionEvent::ViewAs { token, name, expires_at } = event else { panic!("{event:?}") };
        assert!(token.starts_with("mgs_"));
        assert_eq!((name.as_str(), expires_at), ("reader@example.org", 1_000 + 30 * 60));
        let minted = table.0.lock().unwrap().last().cloned().unwrap();
        assert_eq!(minted.principal().map(|p| p.to_string()).as_deref(), Some(person));
        assert_eq!(minted.metadata[CEILING_KEY], serde_json::json!([["viewer@*"]]));
        assert_eq!(minted.get_metadata_string(VIEW_AS_KEY).as_deref(), Some("apikey:operator"));
        assert!(is_view_as(&minted));
        // The signed-in writes are refused to it; what reads or ends the view is not.
        let signed_in = ["session.whoami", "session.logout", "session.login", "members.note", "members.access.request", "media.cancel"];
        let refused: Vec<&str> = signed_in.into_iter().filter(|m| view_as_refuses(&minted, m, &signed_in)).collect();
        assert_eq!(refused, ["session.login", "members.note", "members.access.request", "media.cancel"]);
        assert!(!view_as_refuses(&minted, "tickets.create", &signed_in), "the ceiling's, not this list's");

        // A scoped admin: refused, nothing minted.
        let scoped = view_as(Some(&store), &access, &admin(Held::Org("example".parse().unwrap())), &member_id(person));
        assert!(matches!(scoped, SessionEvent::Error { .. }), "{scoped:?}");
        // A team: no one to view as.
        let team = id_of(&Grantee::Team("crew".parse().unwrap()));
        let as_team = view_as(Some(&store), &access, &admin(Held::Everywhere), &team);
        assert!(matches!(as_team, SessionEvent::Error { .. }), "{as_team:?}");
        assert_eq!(table.0.lock().unwrap().len(), 1, "only the one view was minted");

        // The view itself opens no other view and mints no session.
        let viewing = access.verify_now(&minted).expect("the view verifies");
        let again = view_as(Some(&store), &access, &viewing, &member_id(person));
        assert!(matches!(again, SessionEvent::Error { .. }), "{again:?}");
        assert!(access.mint(Some(&minted), None, None).is_err(), "a view mints no session");
        assert!(access.waiting().is_empty(), "verifying the view put no one on the waiting list");
    }
}
