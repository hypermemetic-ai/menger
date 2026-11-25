//! The reads as their streams, beside the activation so its file keeps
//! only its methods (MENGER-29, ACCESS-13): `get`, `list`, `ready_set`,
//! `find`, `search`, `member`, `inputs`, `tree`, the overview's plain
//! listings, `blockers`, and `history` — MENGER-13's, with MENGER-39's
//! queue records after its transitions. Each takes the caller the frame's
//! resolver verified.

use super::*;

/// `get` — one ticket by any address, in the caller's reach: `ticket` (ACT-6:
/// with `moved_from` when an old id named it), a deleted one's tombstone
/// (ACT-5), or `not_found`.
/// COMP-16: `frame` names the ticket whose body's frame reads — the read
/// narrowed to that body's bound ([`reader_for`]).
pub(super) fn get_stream(store: Arc<Store>, access: Access, caller: VerifiedUser, id: String, frame: Option<String>) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        let reader = match reader_for(&store, &access, &caller, frame.as_deref()).await {
            Ok(r) => r,
            Err(ev) => {
                yield ev;
                return;
            }
        };
        // ORG-4: a short form read in the caller's organizations.
        let named = named_in(&store, &caller, id.clone());
        // ACCESS-10: a ticket out of reach is not found, as one not there.
        match store.get(&reader, &named).await {
            Ok(ticket) => yield TicketsEvent::Ticket { ticket },
            // ACT-5: a deleted ticket answers its tombstone.
            Err(StoreError::NotFound(_)) => yield store.tombstone(&reader, &id).map_or(TicketsEvent::NotFound { id: Asked::stored(id.as_str()) }, |t| TicketsEvent::Deleted { ids: vec![t.id.clone()], tombstones: vec![t] }),
            Err(e) => yield veiled(&store, &caller, e),
        }
    }
}

/// V2-24: `may` — whether the caller holds `role` on the ticket `id` names,
/// as a write's permit would say ([`crate::access::VerifiedUser::permit`]):
/// `may { id, role, held }` for a ticket it sees, `not_found` otherwise
/// (ACCESS-10: not there and not theirs, one answer).
pub(super) fn may_stream(store: Arc<Store>, caller: VerifiedUser, id: String, role: crate::members::Role) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    use crate::access::{Admin, Chatter, Deployer, Hidden, Viewer};
    use crate::members::Role;
    stream! {
        let k = match key(&store, &caller, &id) {
            Ok(k) => k,
            Err(ev) => {
                yield ev;
                return;
            }
        };
        // Seen at all? Else not found, whatever the role asked.
        if let Err(Hidden) = caller.permit::<Viewer>(&k, &store) {
            yield TicketsEvent::NotFound { id: Asked::stored(id.trim()) };
            return;
        }
        let held = match role {
            Role::Viewer => true,
            // The agent role has no ticket operations.
            Role::AgentUser => false,
            Role::Chatter => caller.permit::<Chatter>(&k, &store).is_ok(),
            Role::Deployer => caller.permit::<Deployer>(&k, &store).is_ok(),
            Role::Editor => caller.permit::<Editor>(&k, &store).is_ok(),
            Role::Admin => caller.permit::<Admin>(&k, &store).is_ok(),
        };
        yield TicketsEvent::May { id: k, role, held };
    }
}

/// `work blockers` — the ticket's blockers in its reach, each resolved or
/// dangling; ACCESS-17: then how many it is not shown, when any.
pub(super) fn blockers_stream(store: Arc<Store>, caller: VerifiedUser, id: String) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        // ACCESS-10: the blockers in reach, a hidden one counted, not named.
        match store.blockers(&caller, &id).await {
            Ok(refs) => {
                let mut hidden = 0u32;
                for r in refs {
                    match r {
                        BlockerRef::Resolved(ticket) => yield TicketsEvent::Blocker { ticket },
                        BlockerRef::Dangling(id) => yield TicketsEvent::DanglingBlocker { id },
                        BlockerRef::Hidden => hidden += 1,
                    }
                }
                if hidden > 0 {
                    yield TicketsEvent::HiddenBlockers { count: hidden };
                }
            }
            Err(StoreError::NotFound(_)) => yield TicketsEvent::NotFound { id: Asked::stored(id.as_str()) },
            Err(e) => yield veiled(&store, &caller, e),
        }
    }
}

/// MENGER-13: `history` — the ticket's transitions, those they caused where
/// the caller can see, MENGER-39: its queue history, then `history_end`.
pub(super) fn history_stream(store: Arc<Store>, caller: VerifiedUser, id: String) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        // ACCESS-10: what it caused and what a restore puts back, in reach.
        match store.history(&caller, &id) {
            Ok(h) => {
                for transition in h.own {
                    yield TicketsEvent::Transition { transition };
                }
                for transition in h.caused {
                    yield TicketsEvent::Transition { transition };
                }
                // MENGER-39: who queued it, why, at what urgency.
                for record in store.queue_history(&caller, &id) {
                    yield TicketsEvent::QueueRecord { record };
                }
                let (status_since_unix, status_since_exact) = (h.since.map(|s| s.0), h.since.map(|s| s.1));
                yield TicketsEvent::HistoryEnd { began_unix: h.began, restorable: h.restorable, status_since_unix, status_since_exact, deletions: h.deletions };
            }
            Err(StoreError::NotFound(_)) => yield TicketsEvent::NotFound { id: Asked::stored(id.as_str()) },
            Err(e) => yield veiled(&store, &caller, e),
        }
    }
}

/// What a `list` asks (MNG-9, FILTER-4, FILTER-24).
pub(super) struct ListAsk {
    pub(super) epic: Option<ShortcodeRef>,
    pub(super) status: Option<Status>,
    pub(super) parent: Option<TicketRef>,
    pub(super) after: Option<Cursor>,
    pub(super) limit: Option<u32>,
    pub(super) summary: Option<bool>,
    pub(super) filter: Option<FilterText>,
    pub(super) at: Option<u64>,
    pub(super) keep: Option<TicketRef>,
    pub(super) tz: Option<Zone>,
    /// PERF-15: the summary row's fields to keep (summary rows implied).
    pub(super) fields: Option<Vec<SummaryField>>,
    /// COMP-16: the ticket whose body's frame reads ([`reader_for`]).
    pub(super) frame: Option<TicketRef>,
}

/// `list` — a page of the caller's tickets: by epic, status and parent, or
/// (FILTER-4) from the cells under a filter or at a position.
pub(super) fn list_stream(store: Arc<Store>, access: Access, caller: VerifiedUser, ask: ListAsk) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    let ListAsk { epic, status, parent, after, limit, summary, filter, at, keep, tz, fields, frame } = ask;
    // PERF-15: `fields` thins the summary rows, so it asks for them.
    let summary = Some(summary.unwrap_or(false) || fields.is_some());
    let (epic, parent) = (epic.map(String::from), parent.map(String::from));
    let limit = Some(crate::limits::page(limit, crate::limits::LIST_PAGE_DEFAULT, crate::limits::LIST_PAGE_MAX));
    stream! {
        // COMP-16: the caller, or the caller narrowed to a frame's bound.
        let reader = match reader_for(&store, &access, &caller, frame.as_deref()).await {
            Ok(r) => r,
            Err(ev) => {
                yield ev;
                return;
            }
        };
        // ACCESS-10: the caller's own filter; the store answers it within
        // the caller's reach.
        let filter = match asked(filter.as_deref()) {
            Ok(v) => v,
            Err(message) => {
                yield TicketsEvent::Error { message };
                return;
            }
        };
        if filter.is_some() || at.is_some() {
            // FILTER-4: from the cells.
            if after.is_some() && at.is_some() {
                yield TicketsEvent::Error { message: StoreError::AtAndAfter.to_string() };
                return;
            }
            let lens = match store.lens_or_all(filter.as_ref()) {
                Ok(lens) => lens,
                Err(e) => {
                    yield veiled(&store, &caller, e);
                    return;
                }
            };
            let lens = match clock_of(&caller, tz.as_deref()) {
                Ok(clock) => lens.with_clock(clock),
                Err(message) => {
                    yield TicketsEvent::Error { message };
                    return;
                }
            };
            let keep = filter.is_some().then(|| keep.map(String::from)).flatten();
            let q = Filtered { lens, epic, status, parent, keep };
            if summary.unwrap_or(false) {
                for ev in page_events(&store, store.filtered_page(&reader, &q, after.as_deref(), at, limit), fields.as_deref()) {
                    yield ev;
                }
            } else {
                let walk = store.walk(&reader, Select::Filtered(q), after.as_deref(), limit).at(at);
                let mut events = Box::pin(walk_events(store, walk));
                while let Some(ev) = events.next().await {
                    yield ev;
                }
            }
            return;
        }
        if summary.unwrap_or(false) {
            let page = store.page(&reader, PageQuery {
                epic: epic.as_deref(),
                status,
                parent: parent.as_deref(),
                after: after.as_deref(),
                limit,
            });
            for ev in page_events(&store, page, fields.as_deref()) {
                yield ev;
            }
        } else {
            let walk = store.walk(&reader, Select::List { epic, status, parent }, after.as_deref(), limit);
            let mut events = Box::pin(walk_events(store, walk));
            while let Some(ev) = events.next().await {
                yield ev;
            }
        }
    }
}

/// What a `ready_set` asks (MNG-9, FILTER-15).
pub(super) struct ReadyAsk {
    pub(super) epic: Option<ShortcodeRef>,
    pub(super) after: Option<Cursor>,
    pub(super) limit: Option<u32>,
    pub(super) summary: Option<bool>,
    pub(super) filter: Option<FilterText>,
    pub(super) tz: Option<Zone>,
    /// PERF-15: as `list`'s.
    pub(super) fields: Option<Vec<SummaryField>>,
}

/// `ready_set` — what can start now, in the caller's reach; under a
/// filter, `ready and (filter)` from the cells.
pub(super) fn ready_stream(store: Arc<Store>, caller: VerifiedUser, ask: ReadyAsk) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    let ReadyAsk { epic, after, limit, summary, filter, tz, fields } = ask;
    let summary = Some(summary.unwrap_or(false) || fields.is_some());
    let epic = epic.map(String::from);
    stream! {
        let filter = match asked(filter.as_deref()) {
            Ok(v) => v,
            Err(message) => {
                yield TicketsEvent::Error { message };
                return;
            }
        };
        let clock = match clock_of(&caller, tz.as_deref()) {
            Ok(c) => c,
            Err(message) => {
                yield TicketsEvent::Error { message };
                return;
            }
        };
        // FILTER-15: from the cells.
        match store.narrowing(filter.as_ref()).and_then(|f| f.map(|f| ready_and(&f, epic.clone())).transpose()) {
            Err(e) => {
                yield veiled(&store, &caller, e);
                return;
            }
            Ok(Some(q)) => {
                let q = Filtered { lens: q.lens.with_clock(clock), ..q };
                if summary.unwrap_or(false) {
                    for ev in page_events(&store, store.ready_filtered_page(&caller, &q, after.as_deref(), limit), fields.as_deref()) {
                        yield ev;
                    }
                } else {
                    let walk = store.walk(&caller, Select::Filtered(q), after.as_deref(), limit);
                    let mut events = Box::pin(walk_events(store, walk));
                    while let Some(ev) = events.next().await {
                        yield without_first(ev);
                    }
                }
                return;
            }
            Ok(None) => {}
        }
        if summary.unwrap_or(false) {
            for ev in page_events(&store, store.ready_page(&caller, epic.as_deref(), after.as_deref(), limit), fields.as_deref()) {
                yield ev;
            }
        } else {
            // ACCESS-10: a restricted reader's is the filtered walk of its
            // reach — its page, as every ready set's, without `first`.
            let walk = store.walk(&caller, Select::Ready { epic }, after.as_deref(), limit);
            let mut events = Box::pin(walk_events(store, walk));
            while let Some(ev) = events.next().await {
                yield without_first(ev);
            }
        }
    }
}

/// `find` — the jump palette's question (SCALE-6), FILTER-15: of the
/// candidates a filter's cells admit.
pub(super) fn find_stream(
    store: Arc<Store>,
    caller: VerifiedUser,
    query: Query,
    after: Option<Cursor>,
    (limit, filter, tz, order): (Option<u32>, Option<FilterText>, Option<Zone>, FindOrder),
    fields: Option<Vec<SummaryField>>,
) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    let limit = Some(limit.unwrap_or(FIND_LIMIT));
    // FILTER-15: under a filter, the candidates the cells admit;
    // SHELL.176-6: in `order`.
    let page = asked(filter.as_deref()).map_err(StoreError::Filter).and_then(|filter| {
        let lens = zoned_lens(&store, &caller, filter.as_ref(), tz.as_deref())?;
        store.find_ordered(&caller, &query, lens.as_ref(), after.as_deref(), limit, order)
    });
    futures::stream::iter(page_events(&store, page, fields.as_deref()))
}

/// `search` — SEARCH-2's hits in the caller's reach (PERF-15: one `rows`),
/// then `searched`.
pub(super) fn search_stream(
    store: Arc<Store>,
    access: Access,
    caller: VerifiedUser,
    query: Query,
    (filter, limit, offset, order): (Option<FilterText>, Option<u32>, Option<u32>, SearchOrder),
    tz: Option<Zone>,
    frame: Option<TicketRef>,
) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    stream! {
        // COMP-16: the caller, or the caller narrowed to a frame's bound.
        let reader = match reader_for(&store, &access, &caller, frame.as_deref()).await {
            Ok(r) => r,
            Err(ev) => {
                yield ev;
                return;
            }
        };
        // IDENTITY-21: only what this caller can see — its filter ANDed
        // with the shortcodes it holds a role on, as `find`'s is.
        let filter = match asked(filter.as_deref()) {
            Ok(v) => v,
            Err(message) => {
                yield TicketsEvent::Error { message };
                return;
            }
        };
        let lens = match zoned_lens(&store, &caller, filter.as_ref(), tz.as_deref()) {
            Ok(lens) => lens,
            Err(e) => {
                yield veiled(&store, &caller, e);
                return;
            }
        };
        let limit = Some(limit.unwrap_or(SEARCH_LIMIT).min(SEARCH_MAX));
        match store.search_ordered(&reader, &query, lens, limit, offset, order).await {
            Ok(SearchPage { hits, matched, next, words }) => {
                // PERF-15: the page's hits one `rows` event.
                for ev in rows_events(hits.into_iter().map(|hit| Row::Hit { summary: hit.summary, title: hit.title, snippet: hit.snippet, corrected: hit.corrected }).collect()) {
                    yield ev;
                }
                yield TicketsEvent::Searched { matched, next, words };
            }
            Err(e) => yield veiled(&store, &caller, e),
        }
    }
}

/// `member` — which of `ids` a filter admits (FILTER-15), one lookup each.
pub(super) fn member_events(store: &Store, caller: &VerifiedUser, named: Vec<TicketRef>, filter: FilterText, tz: Option<Zone>) -> Vec<TicketsEvent> {
    // ACCESS-48: each echoed as asked, a `TicketRef`.
    let ids = texts(named.clone());
    let filter = match asked(Some(&filter)) {
        Ok(v) => v.unwrap_or_default(),
        Err(message) => return vec![TicketsEvent::Error { message }],
    };
    if ids.len() > MEMBER_MAX {
        return vec![TicketsEvent::Error { message: format!("member: at most {MEMBER_MAX} ids a call — {} were asked; ask in parts", ids.len()) }];
    }
    let lens = match zoned_lens(store, caller, Some(&filter), tz.as_deref()) {
        Ok(lens) => lens.unwrap_or_else(Lens::all),
        Err(e) => return vec![veiled(store, caller, e)],
    };
    let matched = store.member(caller, &ids, &lens);
    named.into_iter().zip(matched).map(|(id, matched)| TicketsEvent::Member { id, matched }).collect()
}

/// What a `tree` asks (FILTER-13, FILTER-23, FILTER-24).
pub(super) struct TreeAsk {
    pub(super) parent: Option<TicketRef>,
    pub(super) epic: Option<ShortcodeRef>,
    pub(super) filter: FilterText,
    pub(super) after: Option<Cursor>,
    pub(super) limit: Option<u32>,
    pub(super) matches_only: Option<bool>,
    pub(super) keep: Option<TicketRef>,
    pub(super) tz: Option<Zone>,
}

/// `tree` — the nav under a filter, from the kept tree.
pub(super) fn tree_events(store: &Store, caller: &VerifiedUser, ask: TreeAsk) -> Vec<TicketsEvent> {
    let TreeAsk { parent, epic, filter, after, limit, matches_only, keep, tz } = ask;
    let filter = match asked(Some(&filter)) {
        Ok(v) => v.unwrap_or_default(),
        Err(message) => return vec![TicketsEvent::Error { message }],
    };
    let lens = match store.lens_of(&filter) {
        Ok(lens) => lens,
        Err(e) => return vec![veiled(store, caller, e)],
    };
    let lens = match clock_of(caller, tz.as_deref()) {
        Ok(clock) => lens.with_clock(clock),
        Err(message) => return vec![TicketsEvent::Error { message }],
    };
    // ACCESS-10: kept only when in the caller's reach (the store's).
    let q = TreeQuery { parent: parent.map(String::from), epic: epic.map(String::from), lens, matches_only: matches_only.unwrap_or(false), keep: keep.map(String::from) };
    tree_page_events(store.tree_page(caller, &q, after.as_deref(), limit))
}

/// A listing the overview answers whole (`groups`, `extents`): `f`'s rows
/// as one `rows` event (PERF-15), once the caller's reach is one a read can
/// be made of — else its refusal. Answered at the call, from the cache.
pub(super) fn listed(store: &Store, caller: &VerifiedUser, f: impl FnOnce(&Store, &VerifiedUser) -> Vec<Row>) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    let events = match caller.read_filter() {
        Err(message) => vec![TicketsEvent::Error { message }],
        // TICKETS-35: each row naming the uids of the tickets it names.
        Ok(_) => rows_events(f(store, caller)).into_iter().map(|ev| store.dressed(ev)).collect(),
    };
    futures::stream::iter(events)
}

/// What `inputs.list` asks: the page, a filter on the input's ticket, and
/// the zone that filter's days are read in.
pub(super) struct InputsListAsk {
    pub(super) ticket: Option<TicketRef>,
    pub(super) epic: Option<ShortcodeRef>,
    pub(super) state: Option<InputState>,
    pub(super) filter: Option<FilterText>,
    pub(super) tz: Option<Zone>,
    pub(super) limit: Option<u32>,
    pub(super) after: Option<Cursor>,
}

/// `inputs.list` — V2-20: a page of INPUT-3's inputs in the caller's reach:
/// its `rows`, then one `page`; FILTER-15: of the tickets a filter admits, by
/// the cells.
pub(super) fn inputs_events(store: &Store, caller: &VerifiedUser, ask: InputsListAsk) -> Vec<TicketsEvent> {
    let InputsListAsk { ticket, epic, state, filter, tz, limit, after } = ask;
    let filter = match asked(filter.as_deref()) {
        Ok(v) => v,
        Err(message) => return vec![TicketsEvent::Error { message }],
    };
    let lens = match zoned_lens(store, caller, filter.as_ref(), tz.as_deref()) {
        Ok(lens) => lens,
        Err(e) => return vec![veiled(store, caller, e)],
    };
    let page = crate::store::InputsAsk {
        ticket: ticket.as_ref().map(|t| t.to_string()),
        epic: epic.as_deref().map(str::to_string),
        state,
        limit: limit.map(|n| n as usize),
        after: after.map(String::from),
    };
    match store.inputs_page(caller, &page, lens.as_ref()) {
        Ok(p) => {
            let mut events = rows_events(p.inputs.into_iter().map(|input| Row::Input { input }).collect());
            events.push(TicketsEvent::Page { next: p.next, remaining: p.remaining, first: None });
            events
        }
        // ACCESS-10: a ticket out of reach is not found, as one not there.
        Err(StoreError::NotFound(id)) => vec![TicketsEvent::NotFound { id: ticket.map_or_else(|| Asked::stored(id), Asked::from) }],
        Err(e) => vec![veiled(store, caller, e)],
    }
}

/// Subscribe before the snapshot. Re-check the caller on every wake, including
/// grant changes without a ticket write and clock-relative filter boundaries.
pub(super) fn component_stream(store: Arc<Store>, access: Access, caller: VerifiedUser, id: String, watch: bool) -> impl Stream<Item = TicketsEvent> + Send + 'static {
    let mut rx = store.subscribe();
    let opened = Sight::open(&store, &access, caller);
    stream! {
        let mut sight = match opened {
            Ok(s) => s,
            Err(message) => { yield TicketsEvent::Error { message }; return; }
        };
        let mut last = None;
        loop {
            if let Err(closed) = sight.again(&store) {
                yield TicketsEvent::WatchClosed { reason: closed.reason, message: closed.message };
                break;
            }
            let caller = sight.caller();
            let key = named_in(&store, caller, id.clone());
            let result = store.scoped_components(caller, &key).await;
            // A grant may move while the database reader waits.
            match sight.again(&store) {
                Ok(Some(_)) => continue,
                Ok(None) => {}
                Err(closed) => { yield TicketsEvent::WatchClosed { reason: closed.reason, message: closed.message }; break; }
            }
            match result {
                Ok(set) if last.as_ref() != Some(&set) => {
                    let (components, ambiguous) = set.clone();
                    last = Some(set);
                    yield TicketsEvent::Components { components, ambiguous };
                }
                Ok(_) => {}
                Err(e) => { yield veiled(&store, sight.caller(), e); break; }
            }
            if !watch { break; }
            tokio::select! {
                _ = sight.changed() => {},
                event = rx.recv() => if matches!(event, Err(tokio::sync::broadcast::error::RecvError::Closed)) { break; },
                _ = tokio::time::sleep(std::time::Duration::from_secs(60)) => {},
            }
        }
    }
}
