//! ACCESS-77: `session.view_as`'s logic — the member found as the users
//! page names them ([`crate::members_activation::viewable`]), the view kept
//! on record ([`Store::begin_view`]: who, whom, when; the person viewed is
//! told), and only then a session minted for them ([`Access::mint_view_as`])
//! carrying the view's id, under which the call layer keeps its every call.

use super::*;

/// `session.view_as`'s answer: the view's session, or the refusal in band.
/// A view that cannot be put on record opens no session.
pub(super) async fn view_as(store: Option<Arc<Store>>, access: Access, user: VerifiedUser, member: MemberId) -> SessionEvent {
    let Some(store) = store else {
        return SessionEvent::Error { message: "this menger opens no view as a member".into() };
    };
    let (principal, name) = match crate::members_activation::viewable(&store, &access, &user, &member) {
        Ok(found) => found,
        Err(message) => return SessionEvent::Error { message },
    };
    if user.context().is_some_and(crate::access::is_view_as) {
        return SessionEvent::Error { message: "a view as a member opens no other view: exit it first".into() };
    }
    let viewer = user.principal_text();
    let viewer_name = user.name().map(str::to_string).or_else(|| store.member_names(&viewer).into_iter().next()).unwrap_or_else(|| "an admin of this menger".into());
    let began = chrono::Utc::now().timestamp();
    let id = uuid::Uuid::new_v4().simple().to_string();
    let kept = crate::store::ViewKept {
        id: id.clone(), viewer, viewer_name, member: principal.clone(), member_name: name.clone(), began,
        expires_at: began + crate::access::VIEW_AS_TTL_SECS as i64, exited_at: None, acknowledged_at: None,
    };
    if let Err(e) = store.begin_view(kept).await {
        return SessionEvent::Error { message: format!("the view could not be put on record, so it was not opened: {e}") };
    }
    match access.mint_view_as(&user, &principal, &name, &id) {
        Ok(m) => SessionEvent::ViewAs { token: m.token, name, expires_at: m.expires_at },
        Err(message) => {
            let _ = store.end_view(&id, began).await;
            SessionEvent::Error { message }
        }
    }
}

/// `session.logout`'s answer: the session ended — and, a view's, the
/// view kept as exited then (ACCESS-77: its Exit).
pub(super) async fn logout(store: Option<Arc<Store>>, access: Access, user: VerifiedUser) -> SessionEvent {
    let view = user.context().and_then(crate::access::view_id);
    match access.logout(user.context()) {
        Ok(()) => {
            if let (Some(store), Some(id)) = (store, view) {
                if let Err(e) = store.end_view(&id, chrono::Utc::now().timestamp()).await {
                    tracing::error!(target: "menger::view_as", view = %id, "ACCESS-77: a view's Exit was not kept: {e}");
                }
            }
            SessionEvent::LoggedOut
        }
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
    #[tokio::test]
    async fn a_global_admin_views_as_a_person_and_no_one_else_does() {
        let table = Arc::new(Table::default());
        let access = Access::for_tests().minting(table.clone());
        let store = Arc::new(Store::new());
        let person = "oidc:workos/user_view";
        let identity = crate::members::MemberIdentity { username: None, email: Some("reader@example.org".into()), provider: Some("workos".into()), method: None };
        store.set_registered_accounts([(person.parse().unwrap(), crate::store::RegisteredAccount { identity, joined_at: None })].into_iter().collect());
        let admin = |held| VerifiedUser::for_tests(&access, "apikey:operator".parse().unwrap(), vec![(held, Role::Admin)]);

        let event = view_as(Some(store.clone()), access.clone(), admin(Held::Everywhere), member_id(person)).await;
        let SessionEvent::ViewAs { token, name, expires_at } = event else { panic!("{event:?}") };
        assert!(token.starts_with("mgs_"));
        assert_eq!((name.as_str(), expires_at), ("reader@example.org", 1_000 + 30 * 60));
        let minted = table.0.lock().unwrap().last().cloned().unwrap();
        assert_eq!(minted.principal().map(|p| p.to_string()).as_deref(), Some(person));
        assert_eq!(minted.metadata[CEILING_KEY], serde_json::json!([["viewer@*"]]));
        assert_eq!(minted.get_metadata_string(VIEW_AS_KEY).as_deref(), Some("apikey:operator"));
        assert!(is_view_as(&minted));
        // On record before the session was minted: who, whom, its id in the session.
        let id = crate::access::view_id(&minted).expect("the view's id rides in the session");
        let kept = store.view(&id).expect("the view is on record");
        assert_eq!((kept.viewer.as_str(), kept.member.as_str(), kept.member_name.as_str()), ("apikey:operator", person, "reader@example.org"));
        assert_eq!(kept.expires_at - kept.began, 30 * 60);
        assert_eq!(store.views_of(person).len(), 1);
        // The signed-in writes are refused to it; what reads or ends the view is not.
        let signed_in = ["session.whoami", "session.logout", "session.login", "members.note", "members.access.request", "media.cancel"];
        let refused: Vec<&str> = signed_in.into_iter().filter(|m| view_as_refuses(&minted, m, &signed_in)).collect();
        assert_eq!(refused, ["session.login", "members.note", "members.access.request", "media.cancel"]);
        assert!(!view_as_refuses(&minted, "tickets.create", &signed_in), "the ceiling's, not this list's");

        // A scoped admin: refused, nothing minted.
        let scoped = view_as(Some(store.clone()), access.clone(), admin(Held::Org("example".parse().unwrap())), member_id(person)).await;
        assert!(matches!(scoped, SessionEvent::Error { .. }), "{scoped:?}");
        // A team: no one to view as.
        let team = id_of(&Grantee::Team("crew".parse().unwrap()));
        let as_team = view_as(Some(store.clone()), access.clone(), admin(Held::Everywhere), team).await;
        assert!(matches!(as_team, SessionEvent::Error { .. }), "{as_team:?}");
        assert_eq!(table.0.lock().unwrap().len(), 1, "only the one view was minted");
        assert_eq!(store.views_of(person).len(), 1, "and only it is on record");

        // The view itself opens no other view and mints no session.
        let viewing = access.verify_now(&minted).expect("the view verifies");
        let again = view_as(Some(store.clone()), access.clone(), viewing, member_id(person)).await;
        assert!(matches!(again, SessionEvent::Error { .. }), "{again:?}");
        assert!(access.mint(Some(&minted), None, None).is_err(), "a view mints no session");
        assert!(access.waiting().is_empty(), "verifying the view put no one on the waiting list");
    }
}
