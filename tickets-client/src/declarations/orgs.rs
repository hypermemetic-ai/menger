#[doc(hidden)]
#[macro_export]
macro_rules! declare_orgs {
    ($server_cfg:tt) => {
#[plexus_macros::activation(
    server_cfg = $server_cfg,
    description = "Organizations: every ticket and shortcode is in one; list yours, and (admin) create, rename, delete",
    typed_params,
    // AUTH-7: any member lists the organizations it is in; create and delete
    // are admin's (unlisted: admin holds every grant). ACCESS-72: rename an
    // editor's, which the method narrows to admin or a personal org's owner.
    roles(
        viewer = ["list"],
        editor = [viewer, "rename"],
    )
)]
impl OrgsActivation {
    /// The organizations the caller holds a role in — every one for a role
    /// on `*` — in the order they were made: one `org
    /// { name, aliases, roots, shortcodes, tickets }` each.
    #[plexus_macros::method(group = "read", description = "The organizations you hold a role in")]
    pub async fn list(&self, auth: Option<&AuthContext>, reach: Reach) -> impl Stream<Item = OrgsEvent> + Send + 'static {
        let admitted = self.access.verify_call(auth, &reach);
        let store = self.store.clone();
        stream! {
            let caller = match admitted {
                Ok(c) => c,
                Err(message) => {
                    yield OrgsEvent::Error { message };
                    return;
                }
            };
            let held = caller.orgs();
            for org in store.orgs() {
                if held.as_ref().is_none_or(|h| h.contains(&org.name)) {
                    yield OrgsEvent::Org { org };
                }
            }
        }
    }

    /// Makes the organization `name`, empty — lower-case letters, digits
    /// and `-`, or an email in lower case, unique app-wide (among every name an organization has or
    /// had). `admin` names its first admin, who holds admin on `name:`
    /// from this grant. Needs admin on `*`. Yields `created { org, admin }`.
    #[plexus_macros::method(
        group = "admin",
        everywhere,
        description = "Make an organization (admin on *), naming its first admin",
        params(
            name = "Its name: lower-case letters, digits and -, or an email in lower case; unique, e.g. acme",
            admin = "The Plexus principal who administers it, e.g. key:9f… (optional: else only the site's admins do)"
        ),
        example(note = "acme, administered by one key", params = r#"{"name": "acme", "admin": "key:9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}"#)
    )]
    pub async fn create(&self, auth: Option<&AuthContext>, reach: Reach, name: OrgId, admin: Option<Principal>) -> impl Stream<Item = OrgsEvent> + Send + 'static {
        let admitted = self.access.verify_call(auth, &reach);
        let (store, access) = (self.store.clone(), self.access.clone());
        stream! {
            let caller = match admitted {
                Ok(c) => c,
                Err(message) => {
                    yield OrgsEvent::Error { message };
                    return;
                }
            };
            let Ok(by) = caller.admin_of(&crate::members::Scope::Everywhere, &store) else {
                yield OrgsEvent::Error { message: "a new organization needs admin on *".into() };
                return;
            };
            let admin = admin.map(|p| (p, GrantedBy::Principal(caller.principal().clone())));
            match store.create_org(by, &name, admin).await {
                Ok((org, admin)) => {
                    if let Some(g) = &admin {
                        access.granted(&g.principal.to_string());
                    }
                    yield OrgsEvent::Created { org, admin }
                }
                Err(e) => yield refused(e, &name),
            }
        }
    }

    /// Renames the organization `name` to `to`. The old name stays an
    /// alias: every address and grant scope written with it keeps
    /// resolving; every grant on it is rewritten to the new name. Needs
    /// admin on it (`name:`) or on `*`, or (ACCESS-72) being the owner of
    /// a person's own organization. Yields `renamed { from, org }`.
    #[plexus_macros::method(
        group = "admin",
        description = "Rename an organization (admin, or the owner of your own); its old name keeps resolving",
        params(name = "The organization, e.g. acme", to = "Its new name: lower-case letters, digits and -, or an email in lower case; unique")
    )]
    pub async fn rename(&self, auth: Option<&AuthContext>, reach: Reach, name: OrgId, to: OrgId) -> impl Stream<Item = OrgsEvent> + Send + 'static {
        let _ = plexus_rpc::core::call::follows_its_reach(); // ACCESS-72: its write moves the caller's own grant off `name:`; its one answer is of what they hold
        let admitted = self.access.verify_call(auth, &reach);
        let store = self.store.clone();
        stream! {
            let caller = match admitted {
                Ok(c) => c,
                Err(message) => {
                    yield OrgsEvent::Error { message };
                    return;
                }
            };
            let (org, by) = match administered(&store, &caller, &name, true) {
                Ok(o) => o,
                Err(ev) => {
                    yield ev;
                    return;
                }
            };
            match store.rename_org(by, org.name.as_str(), &to).await {
                Ok(now) => yield OrgsEvent::Renamed { from: org.name.to_string(), org: now },
                Err(e) => yield refused(e, &name),
            }
        }
    }

    /// Deletes the organization `name` — refused while it holds a shortcode
    /// (a ticket, or a deleted ticket kept for its undo), and for the first
    /// organization. Every grant on it goes with it. Needs admin on it or
    /// on `*`. Yields `deleted { name, grants }`.
    #[plexus_macros::method(
        group = "admin",
        description = "Delete an empty organization, and every grant on it",
        params(name = "The organization, e.g. acme")
    )]
    pub async fn delete(&self, auth: Option<&AuthContext>, reach: Reach, name: OrgId) -> impl Stream<Item = OrgsEvent> + Send + 'static {
        let admitted = self.access.verify_call(auth, &reach);
        let store = self.store.clone();
        stream! {
            let caller = match admitted {
                Ok(c) => c,
                Err(message) => {
                    yield OrgsEvent::Error { message };
                    return;
                }
            };
            let (org, by) = match administered(&store, &caller, &name, false) {
                Ok(o) => o,
                Err(ev) => {
                    yield ev;
                    return;
                }
            };
            match store.delete_org(by, org.name.as_str()).await {
                Ok((name, grants)) => yield OrgsEvent::Deleted { name, grants },
                Err(e) => yield refused(e, &name),
            }
        }
    }
}
    };
}
