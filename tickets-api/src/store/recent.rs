//! SHELL.176-6: `find { order: recent }` — owner, 2026-11-17: "I also want
//! the search to prioritize number entries and recency." The matches
//! `find` has always answered, ranked: the ticket whose id the query is,
//! then (a query of digits) the tickets of that number, then the rest;
//! inside each group the one changed most recently first. The one ticket
//! it adds to what `find` matches is the one a query names as an id written
//! with a space (`ui 20`). `search`'s half is beside its ranking, in
//! `search.rs`.

use super::filtered::view;
use super::lensed::{candidates, everywhere};
use super::seen::Seen;
use super::*;
use crate::vocab::FindOrder;

/// What a query names, read once: the needle `find` matches with, the id
/// it writes (any case, a space for the dash), and the number it is.
struct Named {
    needle: Option<Needle>,
    /// The query, trimmed, each run of spaces a dash: `ui 20` is `ui-20`.
    id: String,
    /// The query when it is digits alone.
    number: Option<String>,
}

/// The rank of a ticket the query names by its id, by its number, or
/// matches as `find` does — lower first.
const NAMED: u8 = 0;
const NUMBERED: u8 = 1;
const MATCHED: u8 = 2;

impl Named {
    fn of(query: &str) -> Self {
        let q = query.trim();
        Self {
            needle: Needle::of(q),
            id: q.split_whitespace().collect::<Vec<_>>().join("-"),
            number: (!q.is_empty() && q.bytes().all(|b| b.is_ascii_digit())).then(|| q.to_string()),
        }
    }

    /// Where `t` ranks, or `None` when the query does not find it.
    fn rank(&self, t: &Row) -> Option<u8> {
        if !self.id.is_empty() && t.id.eq_ignore_ascii_case(&self.id) {
            return Some(NAMED);
        }
        if self.number.as_deref().is_some_and(|n| number(&t.id) == n) {
            return Some(NUMBERED);
        }
        self.needle.as_ref().is_none_or(|n| n.matches(t)).then_some(MATCHED)
    }
}

/// A ticket's number: what follows the last dash of its id — 20 in UI-20,
/// 2.1 in the subtask KILN-2.1 (which is not a ticket numbered 2).
pub(super) fn number(id: &str) -> &str {
    id.rsplit_once('-').map_or("", |(_, n)| n)
}

impl Store {
    /// SHELL.176-6: `find { query, filter, after, limit, order }`. `order:
    /// id` (the default) is [`Store::find_page`], or [`Store::find_filtered`]
    /// under a filter, untouched. `order: recent` is the same matches —
    /// within the same reach, under the same archive rule — ranked (the
    /// ticket the query names as an id, then the tickets of the number the
    /// query is, then the rest; each group by `updated_unix`, newest first,
    /// a tie in the store's order): the first `limit`, `remaining` the
    /// matches past them, no cursor. `after` with it is
    /// [`StoreError::RankedCursor`].
    pub fn find_ordered(
        &self,
        who: &(impl Reader + ?Sized),
        query: &str,
        lens: Option<&Lens>,
        after: Option<&str>,
        limit: Option<u32>,
        order: FindOrder,
    ) -> Result<Page, StoreError> {
        match (order, lens) {
            (FindOrder::Id, None) => self.find_page(who, query, after, limit),
            (FindOrder::Id, Some(lens)) => self.find_filtered(who, query, lens, after, limit),
            (FindOrder::Recent, _) if after.is_some() => Err(StoreError::RankedCursor),
            (FindOrder::Recent, lens) => self.find_recent(who, query, lens, limit),
        }
    }

    fn find_recent(&self, who: &(impl Reader + ?Sized), query: &str, lens: Option<&Lens>, limit: Option<u32>) -> Result<Page, StoreError> {
        let seen = Seen::of(who)?.viewing(&self.tickets.read().expect("store lock poisoned"));
        // As `find_page` and `find_filtered` read: the whole store to a
        // reader of all of it, else the live tickets in reach, or the
        // filter within the reach.
        let lens = match lens {
            Some(lens) => Some(seen.within(&lens.showing_hidden())?),
            None if seen.views_all() => None,
            None => Some(seen.view_lens()?.showing_hidden()),
        };
        let named = Named::of(query);
        let cache = self.tickets.read().expect("store lock poisoned");
        let mut found: Vec<(u8, &Row)> = Vec::new();
        match &lens {
            None => found.extend(cache.order.values().filter_map(|t| Some((named.rank(t)?, t)))),
            Some(lens) => candidates(&cache, &view(&cache, &everywhere(lens))?, None, |t| found.extend(named.rank(t).map(|r| (r, t)))),
        }
        // Stable: a tie stays in the store's order, as it was walked.
        found.sort_by(|(ra, a), (rb, b)| ra.cmp(rb).then(b.updated_unix.cmp(&a.updated_unix)));
        let take = limit.map_or(usize::MAX, |n| n as usize);
        let remaining = found.len().saturating_sub(take) as u64;
        let mut tickets: Vec<Row> = found.into_iter().take(take).map(|(_, t)| t.clone()).collect();
        seen.sees(&cache).rows(&mut tickets);
        Ok(Page { tickets, next: None, remaining, first: None })
    }
}
