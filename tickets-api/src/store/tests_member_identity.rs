//! ACCESS-69: how a member signs in — kept, there after a restart, the
//! latest sign-in's word, nothing unfit to show kept, and nothing for a key.

use super::member_identity::Identity;
use super::*;

const ADA: &str = "oidc:workos/user_01ADA";
const KEY: &str = "key:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn seen(username: &str, email: &str, provider: &str, method: &str) -> Identity {
    let s = |v: &str| (!v.is_empty()).then(|| v.to_string());
    Identity { username: s(username), email: s(email), provider: s(provider), method: s(method) }
}

#[tokio::test]
async fn a_sign_in_is_kept_and_is_there_after_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("identity.db");
    let store = Store::open(&path).unwrap();
    assert_eq!(store.member_identity(ADA), None, "nothing kept before a sign-in");
    store.keep_member_identity(ADA.into(), seen("ada", "ada@example.com", "workos", "githuboauth"), 100).await;
    let kept = seen("ada", "ada@example.com", "workos", "githuboauth");
    assert_eq!(store.member_identity(ADA), Some(kept.clone()));
    assert_eq!(store.member_identity("oidc:workos/user_01BOB"), None, "kept under its principal alone");
    drop(store);
    assert_eq!(Store::open(&path).unwrap().member_identity(ADA), Some(kept), "read back from the file");
}

#[tokio::test]
async fn the_latest_sign_in_is_the_one_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("identity.db");
    let store = Store::open(&path).unwrap();
    store.keep_member_identity(ADA.into(), seen("ada", "ada@example.com", "workos", "githuboauth"), 100).await;
    // A later sign-in: another email, another method. What it does not carry stays.
    store.keep_member_identity(ADA.into(), seen("", "ada@lovelace.example", "", "googleoauth"), 200).await;
    let latest = seen("ada", "ada@lovelace.example", "workos", "googleoauth");
    assert_eq!(store.member_identity(ADA), Some(latest.clone()));
    // The earlier sign-in, still open in another browser, takes nothing back.
    store.keep_member_identity(ADA.into(), seen("ada", "ada@example.com", "workos", "githuboauth"), 100).await;
    assert_eq!(store.member_identity(ADA), Some(latest.clone()));
    // A session minted from a sign-in names no time, no email and no method: it takes nothing away.
    store.keep_member_identity(ADA.into(), seen("someone else", "", "workos", ""), 0).await;
    assert_eq!(store.member_identity(ADA), Some(latest.clone()));
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.member_identity(ADA), Some(latest), "one row, the latest of each");
    let (rows, at): (i64, i64) = store.db.lock().unwrap().query_row("SELECT count(*), max(signed_in_at) FROM member_identities", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!((rows, at), (1, 200));
}

#[tokio::test]
async fn an_earlier_sign_in_fills_what_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("identity.db")).unwrap();
    store.keep_member_identity(ADA.into(), seen("ada", "", "workos", ""), 200).await;
    store.keep_member_identity(ADA.into(), seen("old name", "ada@example.com", "", "githuboauth"), 100).await;
    assert_eq!(store.member_identity(ADA), Some(seen("ada", "ada@example.com", "workos", "githuboauth")));
}

#[tokio::test]
async fn nothing_unfit_to_show_is_kept_and_nothing_for_a_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("identity.db")).unwrap();
    let long = "x".repeat(255);
    for unfit in [seen("", "", "", ""), seen("  ", "\t", "", ""), seen(&long, "", "", ""), seen("a\u{7}da", "", "", ""), seen("", "not an address", "", ""), seen("", "ada lovelace@example.com", "", "")] {
        store.keep_member_identity(ADA.into(), unfit.clone(), 100).await;
        assert_eq!(store.member_identity(ADA), None, "{unfit:?}");
    }
    // What is fit is kept, trimmed; the unfit field beside it is dropped.
    store.keep_member_identity(ADA.into(), seen("  ada ", "not an address", " workos", ""), 100).await;
    assert_eq!(store.member_identity(ADA), Some(seen("ada", "", "workos", "")));
    // A key signs in as itself.
    store.keep_member_identity(KEY.into(), seen("builder", "builder@example.com", "key", ""), 100).await;
    assert_eq!(store.member_identity(KEY), None);
}

#[tokio::test]
async fn observing_writes_behind_the_call_and_only_when_something_moved() {
    let dir = tempfile::tempdir().unwrap();
    let store = std::sync::Arc::new(Store::open(&dir.path().join("identity.db")).unwrap());
    let first = seen("ada", "ada@example.com", "workos", "githuboauth");
    store.observe_member_identity(KEY, || unreachable!("a key's sign-in is not read"));
    store.observe_member_identity(ADA, || (first.clone(), 100));
    for _ in 0..200 {
        if store.member_identity(ADA).is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert_eq!(store.member_identity(ADA), Some(first.clone()));
    assert_eq!(store.member_identity(KEY), None);
    let written = store.tickets.read().unwrap().written;
    store.observe_member_identity(ADA, || (first.clone(), 100));
    store.observe_member_identity(ADA, || (seen("ada", "", "", ""), 0));
    store.observe_member_identity(ADA, || (seen("another", "other@example.com", "workos", "password"), 50));
    tokio::time::sleep(std::time::Duration::from_millis(60)).await;
    assert_eq!(store.tickets.read().unwrap().written, written, "the same sign-in again, and an earlier one, write nothing");
}
