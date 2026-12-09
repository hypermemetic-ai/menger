//! ACCESS-77: a view as a member is kept through a restart; its Exit and
//! the notice's acknowledgement are kept once; past its end it has expired.

use super::views::View;
use super::*;

const MEMBER: &str = "oidc:workos/user_01VIEWED";
const ID: &str = "0123456789abcdef0123456789abcdef";

fn view(id: &str) -> View {
    View {
        id: id.into(), viewer: "key:aa".into(), viewer_name: "Ada Admin".into(), member: MEMBER.into(), member_name: "reader@example.org".into(),
        began: 100, expires_at: 1900, exited_at: None, acknowledged_at: None,
    }
}

#[tokio::test]
async fn a_view_is_kept_ended_and_acknowledged_once_through_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("views.db");
    let store = Store::open(&path).unwrap();
    let mut begun = store.views_begun();
    store.begin_view(view(ID)).await.unwrap();
    assert_eq!(begun.try_recv().ok().as_deref(), Some(ID), "said as it begins");
    assert!(store.begin_view(view(ID)).await.is_err(), "one view an id");
    assert_eq!(store.view(ID).unwrap().ended(1899), None, "running");
    assert_eq!(store.view(ID).unwrap().ended(1900), Some((1900, "expired")));

    store.end_view(ID, 104).await.unwrap();
    store.end_view(ID, 105).await.unwrap();
    assert_eq!(store.acknowledge_view(ID, 200).await, Ok(200));
    assert_eq!(begun.try_recv().ok().as_deref(), Some(ID), "the acknowledgement is said too");
    assert_eq!(store.acknowledge_view(ID, 300).await, Ok(200), "acknowledged once");
    assert!(store.acknowledge_view("ffffffffffffffffffffffffffffffff", 300).await.is_err());

    drop(store);
    let store = Store::open(&path).unwrap();
    let kept = store.view(ID).expect("kept through a restart");
    assert_eq!((kept.ended(5000), kept.acknowledged_at), (Some((104, "exited")), Some(200)), "exited once, at the first");
    assert_eq!(store.views_of(MEMBER), [kept.clone()]);
    assert_eq!(store.all_views(), [kept]);
    assert!(store.views_of("key:bb").is_empty());
}
