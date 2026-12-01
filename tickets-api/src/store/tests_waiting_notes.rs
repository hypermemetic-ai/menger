//! ACCESS-73: the note someone who holds nothing leaves for the admins —
//! kept under its principal, replaced by the next, there after a restart,
//! and gone when it is forgotten (their first grant).

use super::waiting_notes::WaitingNote;
use super::*;

const NEWCOMER: &str = "oidc:workos/user_01NEWCOMER";

fn note(text: &str, at: i64) -> WaitingNote {
    WaitingNote { note: text.into(), at, name: Some("newcomer@example.com".into()), provider: Some("workos".into()), since: 50 }
}

#[tokio::test]
async fn a_note_is_kept_replaced_and_there_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.db");
    let store = Store::open(&path).unwrap();
    assert_eq!(store.waiting_note(NEWCOMER), None, "nothing before one is left");
    let first = note("I'm on the kiln team, I need the KILN tickets", 100);
    assert_eq!(store.keep_waiting_note(NEWCOMER.into(), first.clone()).await, Ok(first.clone()));
    assert_eq!(store.waiting_note(NEWCOMER), Some(first));
    assert_eq!(store.waiting_note("oidc:workos/user_01OTHER"), None, "kept under its principal alone");
    let second = note("and the GLAZE ones", 200);
    store.keep_waiting_note(NEWCOMER.into(), second.clone()).await.unwrap();
    assert_eq!(store.waiting_note(NEWCOMER), Some(second.clone()), "the later replaces the earlier");
    let rows: i64 = store.db.lock().unwrap().query_row("SELECT count(*) FROM waiting_notes", [], |r| r.get(0)).unwrap();
    assert_eq!(rows, 1, "one row a principal");
    drop(store);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.waiting_note(NEWCOMER), Some(second.clone()), "read back from the file after a restart");
    assert_eq!(reopened.waiting_notes().get(NEWCOMER), Some(&second));
}

#[tokio::test]
async fn a_forgotten_note_is_gone_from_the_file_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.db");
    let store = Arc::new(Store::open(&path).unwrap());
    store.keep_waiting_note(NEWCOMER.into(), note("please", 100)).await.unwrap();
    store.drop_waiting_note(NEWCOMER.into()).await;
    assert_eq!(store.waiting_note(NEWCOMER), None);
    // Forgetting one never left writes nothing and does not fail.
    store.forget_waiting_note("oidc:workos/user_01NOBODY");
    drop(store);
    assert_eq!(Store::open(&path).unwrap().waiting_note(NEWCOMER), None, "gone after a restart too");
}

/// At the bound a new writer puts the oldest note out, by when it was
/// written, from the file and the cache; replacing one's own puts no one out.
#[tokio::test]
async fn the_notes_are_bounded_and_the_oldest_goes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.db");
    let store = Store::open(&path).unwrap();
    let who = |n: u32| format!("oidc:workos/user_{n:02}");
    // Written out of principal order, so the oldest is not the first by name.
    for (n, at) in [(1, 300), (2, 100), (3, 200)] {
        store.keep_waiting_note_within(who(n), note("please", at), 3).await.unwrap();
    }
    let rows = |s: &Store| -> i64 { s.db.lock().unwrap().query_row("SELECT count(*) FROM waiting_notes", [], |r| r.get(0)).unwrap() };
    assert_eq!(rows(&store), 3);
    // A replacement at the bound: nobody goes.
    store.keep_waiting_note_within(who(1), note("again", 400), 3).await.unwrap();
    assert_eq!(store.waiting_notes().len(), 3, "a replacement evicts nothing");
    assert_eq!(rows(&store), 3);
    // A new writer at the bound: the oldest written (user_02, at 100) goes.
    store.keep_waiting_note_within(who(4), note("me too", 500), 3).await.unwrap();
    let kept: Vec<String> = store.waiting_notes().into_keys().collect();
    assert_eq!(kept, vec![who(1), who(3), who(4)], "the oldest note went");
    assert_eq!(rows(&store), 3, "from the file too");
    drop(store);
    assert_eq!(Store::open(&path).unwrap().waiting_note(&who(2)), None, "and after a restart");
}

/// A file holding more than the bound keeps the newest at load, and drops the rest from the file.
#[tokio::test]
async fn a_file_over_the_bound_keeps_the_newest_at_load() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("notes.db");
    let store = Store::open(&path).unwrap();
    for (n, at) in [(1, 300), (2, 100), (3, 200)] {
        store.keep_waiting_note_within(format!("oidc:workos/user_{n:02}"), note("please", at), 10).await.unwrap();
    }
    let conn = store.db.lock().unwrap();
    let kept = waiting_notes::load(&conn, 2).unwrap();
    assert_eq!(kept.keys().cloned().collect::<Vec<_>>(), vec!["oidc:workos/user_01".to_string(), "oidc:workos/user_03".to_string()]);
    let rows: i64 = conn.query_row("SELECT count(*) FROM waiting_notes", [], |r| r.get(0)).unwrap();
    assert_eq!(rows, 2, "the rest dropped from the file");
}
