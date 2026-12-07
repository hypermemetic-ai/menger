#[doc(hidden)]
#[macro_export]
macro_rules! declare_commits {
    ($server_cfg:tt) => {
/// The commits that finished a ticket — link them, unlink them (SDLC-9).
#[plexus_macros::activation(
    server_cfg = $server_cfg,
    auth = "required",
    request = MengerRequest,
    typed_params,
    roles(editor = ["link", "unlink"])
)]
impl CommitsActivation {
    /// Link commits to a ticket, or to many (ids; one write, all or none) — the commits that finished it; yields commits_linked { ticket, added } per ticket.
    ///
    /// SDLC-9: records which commits finished a ticket. Each entry is a
    /// commit reference — a hexadecimal object name of 7 to 64 characters
    /// (stored lowercase), optionally prefixed by a repository and `@`
    /// (`77df9a0`, `plexus-macros@4f7114a`) — compared as text: the server
    /// has no repository, so link the form you want kept. Every entry not
    /// already on the ticket is appended, in the order given. Yields
    /// exactly one event: `CommitsLinked { ticket, added }` — `added` is
    /// what was newly linked, empty when nothing was (every entry already
    /// linked, or none given), which writes and broadcasts nothing —
    /// `NotFound` if `id` names no ticket, or an in-band `Error` for a link
    /// past 256 commits on the ticket; an entry that is not a reference is
    /// `invalid_params` naming it, before the method runs. An error writes
    /// nothing. Moves `updated_unix` and nothing else — not the status.
    /// `watch` carries every `CommitsLinked` that added something. ACT-2:
    /// `ids` instead of `id` links them to each, in one write, all or none,
    /// one `CommitsLinked` per ticket (`cells_stream`).
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "link the commit that finished it", params = r#"{"id": "MENGER-40", "commits": ["77df9a0"]}"#),
        example(note = "and one in another repository", params = r#"{"id": "MENGER-40", "commits": ["77df9a0", "plexus-macros@4f7114a"]}"#)
    )]
    pub async fn link(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MNG-10 (or ids).
        id: Option<TicketRef>,
        /// Ticket ids, instead of id: every one gets the commits, in one write, all or none.
        ids: Option<Vec<TicketRef>>,
        /// Commit references, in link order: a hex object name of 7-64 characters, optionally repo@ before it — e.g. ["77df9a0", "plexus-macros@4f7114a"].
        commits: Vec<CommitRef>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        // AUTH-7: the gate held the grant on `id`; `ids` are asked there.
        dressing(self.store.clone(), cells_stream(self.store.clone(), user, id, ids, CellWrite::Commits(commits)))
    }

    /// Unlink commits from a ticket; yields commits_unlinked { ticket, removed }.
    ///
    /// SDLC-9: the inverse of `link` — every entry the ticket carries comes
    /// off. The same references, compared the same way, all or nothing.
    /// Yields exactly one event: `CommitsUnlinked { ticket, removed }` —
    /// `removed` empty when none of them was linked, which writes and
    /// broadcasts nothing — or `NotFound`; an entry that is not a reference
    /// is `invalid_params` naming it. `watch` carries every
    /// `CommitsUnlinked` that removed something.
    #[plexus_macros::method(
        group = "write",
        target = "id",
        example(note = "take a commit off", params = r#"{"id": "MENGER-40", "commits": ["77df9a0"]}"#)
    )]
    pub async fn unlink(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// Ticket id, e.g. MNG-10.
        id: TicketRef,
        /// Commit references to remove, as linked (the hash is compared lowercase).
        commits: Vec<CommitRef>,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        answered!(store = self.store.clone(), user, Some(id.to_string()) => {
            let on = permit::<Editor>(&store, &user, &id)?;
            Ok(change_event(store.unlink_commits(on, commits).await?))
        })
    }
}
    };
}
