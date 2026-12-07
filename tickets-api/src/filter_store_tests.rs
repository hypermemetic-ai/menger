use crate::filter::Filter;
use crate::types::{Kind, Severity, Status};

fn parsed(text: &str) -> Filter {
    Filter::parse(text).unwrap_or_else(|e| panic!("{text:?} parses: {e}"))
}

async fn day_one_store() -> crate::store::Store {
    use crate::store::{Act, NewTicket, Selection, Store, Update, SYS};
    use crate::types::TransitionSource;
    use crate::vocab::{CommitRef, Label};
    let new = |epic: &str, title: &str, kind: Kind, parent: Option<&str>, blocked_by: &[&str]| NewTicket {
        path: None,
        epic: epic.into(),
        title: title.into(),
        kind,
        severity: None,
        blocked_by: blocked_by.iter().map(|b| (*b).into()).collect(),
        parent: parent.map(Into::into),
        body: String::new(),
    };
    let store = Store::new();
    store.create(SYS, new("D", "the root", Kind::Scope, None, &[])).await.unwrap();
    store.create(SYS, NewTicket { severity: Some(Severity::High), ..new("D", "two", Kind::Build, Some("D-1"), &[]) }).await.unwrap();
    store.create(SYS, new("D", "three", Kind::Build, Some("D-2"), &["D-2"])).await.unwrap();
    store.create(SYS, new("D", "four", Kind::Gap, Some("D-1"), &[])).await.unwrap();
    store.create(SYS, new("D", "five", Kind::Build, Some("D-1"), &[])).await.unwrap();
    store.create(SYS, new("D", "six", Kind::Build, Some("D-1"), &[])).await.unwrap();
    store.create(SYS, new("E", "elsewhere", Kind::Scope, None, &[])).await.unwrap();
    store.create(SYS, new("E", "e two", Kind::Build, Some("E-1"), &[])).await.unwrap();
    store.label(SYS.permit("D-2"), vec![Label::from("stale")], vec![]).await.unwrap();
    store.link_commits(SYS.permit("D-2"), vec![CommitRef::from("abc1234")]).await.unwrap();
    let ada = Act { actor: "idp:ada".into(), name: None, source: TransitionSource::Api, message: None, cause: None };
    store.set_status_by(SYS.permit("D-2"), Status::Ready, ada, false).await.unwrap();
    store.update(SYS.updating("D-5"), Update { hidden: Some(true), ..Update::default() }).await.unwrap();
    store.archive(SYS, Selection::Ids(vec!["D-6".into()]), false).await.unwrap();
    store
}

/// V2-4, acceptance 3: every cell in "The cells on day one" — the row's
/// `status`, `kind`, `severity`; the kept `blocked`; `has commits`;
/// `label`; the times' `created <window>` and `for over|under <length>`;
/// the log's `entered`, `left`, `moved`, `by`; the marks `archived`,
/// `hidden`; and `in`, `under`, `tree` — parses, reads back canonically,
/// and answers a filtered `list` on a seeded store with exactly the
/// tickets it names. Then each cell of acceptance 3's keep list parses.
#[tokio::test]
async fn the_day_one_cells_parse() {
    use crate::store::{Clock, Filtered, Lens, SYS};
    let store = day_one_store().await;
    let listed = |text: &str| -> Vec<String> {
        // `by me` reads as idp:ada.
        let clock = Clock { me: "idp:ada".into(), ..Clock::default() };
        let lens = Lens::parse(text).unwrap_or_else(|e| panic!("{text}: {e}")).with_clock(clock);
        let q = Filtered { lens, epic: None, status: None, parent: None, keep: None };
        store.filtered_page(SYS, &q, None, None, None).unwrap_or_else(|e| panic!("{text}: {e}")).tickets.into_iter().map(|t| t.id.into_string()).collect()
    };
    let visible = ["D-1", "D-2", "D-3", "D-4", "E-1", "E-2"];
    let cases: Vec<(&str, Vec<&str>)> = vec![
        // The row.
        ("status Ready", vec!["D-2"]),
        ("kind gap", vec!["D-4"]),
        ("kind scope", vec!["D-1", "E-1"]),
        ("severity high", vec!["D-2"]),
        ("not severity none", vec!["D-2"]),
        // The kept count of unsatisfied blockers.
        ("blocked", vec!["D-3"]),
        // The row's commits.
        ("has commits", vec!["D-2"]),
        // The row's labels, interned.
        ("label stale", vec!["D-2"]),
        // The times kept beside the log.
        ("created within 1d", visible.to_vec()),
        ("created before 1d ago", vec![]),
        ("for under 1d", visible.to_vec()),
        ("for over 1d", vec![]),
        // The transition log.
        ("entered Ready", vec!["D-2"]),
        ("left Draft", vec!["D-2"]),
        ("moved by idp:ada", vec!["D-2"]),
        ("by idp:ada", vec!["D-2"]),
        ("by me", vec!["D-2"]),
        // The row's marks.
        ("archived", vec!["D-6"]),
        ("hidden", vec!["D-5"]),
        // The shortcode and the kept tree.
        ("in E", vec!["E-1", "E-2"]),
        ("under D-2", vec!["D-2", "D-3"]),
        ("under E", vec!["E-1", "E-2"]),
        ("in D · tree", vec!["D-1", "D-2", "D-3", "D-4"]),
    ];
    for (text, want) in cases {
        let f = parsed(text);
        assert_eq!(parsed(&f.format()), f, "{text}: reads back from {:?}", f.format());
        assert_eq!(listed(text), want, "{text}");
    }
    // Acceptance 3's keep list: the cells the reads need outside the
    // table stay, and read.
    for text in [
        "ready",
        "category active",
        "text \"two\"",
        "saved \"Needs you\"",
        "epic genesis",
        "ticket D-2",
        "frozen",
        "touched within 1d",
        "restored",
        "restored within 1d",
        "menger doc",
        "by system",
    ] {
        let f = parsed(text);
        assert_eq!(parsed(&f.format()), f, "{text}: reads back from {:?}", f.format());
    }
}
