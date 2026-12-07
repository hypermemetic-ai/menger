#[doc(hidden)]
#[macro_export]
macro_rules! declare_revisions {
    ($server_cfg:tt) => {
/// A ticket's revisions: every version it had, open any, diff two, restore one (TICKETS-7).
#[plexus_macros::activation(
    server_cfg = $server_cfg,
    namespace = "revisions",
    auth = "required",
    request = MengerRequest,
    client,
    typed_params,
    server_cfg = "feature = \"server\"",
    crate_path = "plexus_rpc::core",
    roles(viewer = ["list", "get", "diff"], editor = [viewer, "restore"])
)]
impl Revisions {
    /// A ticket's revisions, newest first: rev, when, who, from where, why, what changed, the body's hash, size and +/- lines; then revisions_end { count, latest, next }.
    ///
    /// TICKETS-7: yields one `Revision` per revision of the ticket, newest
    /// first — at most `limit` (100; at most 500), below `before` when
    /// given — then `RevisionsEnd { count, latest, next }` (`next`: the
    /// `before` of the next page, `null` at the oldest). A ticket older than
    /// revisions has none until it is first changed; that write keeps its
    /// version before (`source: baseline`) and its own. Transitions stay in
    /// `history`. `NotFound` for a ticket out of the caller's reach. From
    /// storage, not the cache.
    #[plexus_macros::method(
        group = "read",
        example(note = "what changed in DEPLOY-9, newest first", params = r#"{"id": "DEPLOY-9"}"#)
    )]
    pub async fn list(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. DEPLOY-9 (a deleted ticket's too).
        id: TicketRef,
        /// Only revisions older than this number (optional; the page before, from revisions_end's next).
        before: Option<u32>,
        /// At most this many (optional; default 100, at most 500).
        limit: Option<u32>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        crate::store::reading_as(user.principal_text(), list_stream(self.store.clone(), user, id.into_string(), before, limit))
    }

    /// The ticket exactly as it was at a revision; yields revision_at { revision, ticket }.
    ///
    /// TICKETS-7: every field a revision keeps (title, body, status, kind,
    /// severity, parent, blockers, labels, commits) as it was then; the rest
    /// (its id, address, children, placement) as it is now. `NotFound`
    /// for a ticket out of reach; an `Error` for a revision it does not have.
    #[plexus_macros::method(
        group = "read",
        example(note = "DEPLOY-9 as it was at its third revision", params = r#"{"id": "DEPLOY-9", "rev": 3}"#)
    )]
    pub async fn get(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. DEPLOY-9.
        id: TicketRef,
        /// The revision's number, from 1.
        rev: u32,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let (revision, ticket) = store.revision(&user, &id, rev).await?;
            Ok(TicketsEvent::RevisionAt { revision, ticket })
        })
    }

    /// What changed between two revisions: field by field, the frontmatter key by key, the body as a line diff with words within a changed line; yields revision_diff { diff }.
    ///
    /// TICKETS-7: `from` → `to` — `to` omitted, the latest; `from` omitted,
    /// the revision before `to`. Each field that differs with its value in
    /// each; the body's frontmatter key by key; the body's line diff in hunks
    /// (three lines of context; a line changed in place carries its words),
    /// of its source — or, `text: true`, of the text a reader sees (no
    /// markup, no scripts or styles, no frontmatter). At most 4,000 lines of
    /// hunks (`truncated` says so).
    #[plexus_macros::method(
        group = "read",
        example(note = "revision 3 against 5", params = r#"{"id": "DEPLOY-9", "from": 3, "to": 5}"#),
        example(note = "the last change, as a reader sees it", params = r#"{"id": "DEPLOY-9", "text": true}"#)
    )]
    pub async fn diff(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. DEPLOY-9.
        id: TicketRef,
        /// The older revision (optional; default the one before to).
        from: Option<u32>,
        /// The newer revision (optional; default the latest).
        to: Option<u32>,
        /// Diff the visible text instead of the source (optional; default false).
        text: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let view = if text.unwrap_or(false) { crate::store::DiffView::Text } else { crate::store::DiffView::Source };
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            Ok(TicketsEvent::RevisionDiff { diff: store.revision_diff(&user, &id, from, to, view).await? })
        })
    }

    /// Put a revision's fields back — all it keeps but its commits, or those named — as one update, itself a new revision; yields revision_restored { ticket, from_rev, changed, rev }.
    ///
    /// TICKETS-7: writes the chosen fields of revision `rev` (default: title,
    /// body, status, kind, severity, parent, blocked_by, labels — each that
    /// differs from now) through `update`'s rules: a parent that no longer
    /// exists or a blocker cycle is refused, naming why, and nothing is
    /// written. The revision it keeps says what it restored, from which
    /// revision, and `message`. Nothing differing writes nothing (`changed: []`, `rev:
    /// null`). A deleted ticket is undeleted first; commits are never
    /// restored; a parent is moved, never cleared.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        values(source = ["app", "api", "pipeline"]),
        example(note = "put revision 3 back", params = r#"{"id": "DEPLOY-9", "rev": 3, "message": "the planned version, for comparison"}"#),
        example(note = "only its body", params = r#"{"id": "DEPLOY-9", "rev": 3, "fields": ["body"]}"#)
    )]
    pub async fn restore(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. DEPLOY-9.
        id: TicketRef,
        /// The revision to restore from.
        rev: u32,
        /// Which fields (optional; default every one it keeps but commits): title, body, status, kind, severity, parent, blocked_by, labels.
        fields: Option<Vec<RevisionField>>,
        /// Where the change comes from: app | api | pipeline (optional, default api).
        source: Option<CallerSource>,
        /// Why, kept in the revision after what it restored (optional).
        message: Option<Message>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let act = act_of(&user, source, message)?;
            restore_write(&store, &user, &id, rev, fields, act).await
        })
    }

    /// What each author's writes keep (admin of *): tickets created and body bytes written, per principal — what quota.recount reads; yields usage { principal, count, bytes } each.
    ///
    /// V2-31: per actor, from the revisions: `count` the tickets they
    /// created, `bytes` the bodies they wrote (a revision that created a
    /// ticket or changed its body; a baseline's is nobody's). `principal`
    /// narrows to one. The quota service asks it, through the seam, to
    /// recount `tickets.count` and `tickets.bytes`. Admin of `*`: KEEL-48,
    /// `everywhere` — the gate refuses a holder on a narrower scope.
    #[plexus_macros::method(group = "read", everywhere, example(note = "every author", params = r#"{}"#))]
    pub async fn usage(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Only this principal, e.g. key:4b1c… (optional: every author).
        principal: Option<crate::vocab::Principal>,
        /// V2-70: by the day it was written — usage_day { principal, day, count, bytes } per author and day (what quota history is backfilled from).
        daily: Option<bool>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        usage_stream(self.store.clone(), user, principal.map(|p| p.to_string()), daily.unwrap_or(false))
    }
}
    };
}
