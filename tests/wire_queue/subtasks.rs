//! TICKETS-26: a subtask's id, `<parent>.N`, over the real wire, login on
//! (wire_freeze.rs's harness): `tickets.rename` gives a ticket the id under
//! its own parent and refuses, in band, naming the rule, anywhere else; the id
//! is then read by `get`, a create's parent and blocker, the filter's
//! `under`, and an address; the old id stays pinned; a malformed one is
//! refused before the method runs.

use super::*;

#[tokio::test]
async fn a_subtask_id_is_given_under_its_parent_and_read_everywhere() {
    let port = start().await;
    let boss = as_key(port, &BOSS, "boss").await;
    for (title, extra) in [("the theme", json!({ "kind": "scope" })), ("area", json!({ "kind": "execution" })), ("three", json!({ "parent": "THEME-2" })), ("four", json!({}))] {
        let mut p = json!({ "epic": "THEME", "title": title });
        p.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        assert_eq!(call(&boss, "tickets.create", p).await[0]["type"], "created");
    }
    let g = one(&boss, "members.grant", json!({ "principal": principal(&ADA), "scope": "THEME", "role": "editor" })).await;
    assert_ne!(g["type"], "error", "{g}");
    let ada = as_key(port, &ADA, "ada").await;

    // Elsewhere: refused in band, naming the rule; nothing moved.
    let e = one(&ada, "tickets.rename", json!({ "id": "THEME-4", "to": "THEME-2.1" })).await;
    assert_eq!(e["type"], "error", "{e}");
    assert!(e["message"].as_str().unwrap().contains("a subtask id is"), "{e}");
    assert_eq!(one(&ada, "tickets.get", json!({ "id": "THEME-4" })).await["ticket"]["id"], "THEME-4");
    // A malformed id is refused before the method runs.
    let bad = call(&ada, "tickets.get", json!({ "id": "THEME-2.x" })).await;
    assert!(bad.last().unwrap().to_string().contains("not a ticket"), "{bad:?}");

    // Under its parent: renamed, and the answer says the move.
    let done = one(&ada, "tickets.rename", json!({ "id": "theme-3", "to": "theme-2.1" })).await;
    assert_eq!(done["type"], "reshortcoded", "{done}");
    assert_eq!((done["moves"][0]["from"].as_str(), done["moves"][0]["to"].as_str()), (Some("THEME-3"), Some("THEME-2.1")), "{done}");
    // Read by the new id, the old, and the address.
    for id in ["THEME-2.1", "theme-2.1", "THEME-3", "hypermemetic:THEME-2.1"] {
        let t = one(&ada, "tickets.get", json!({ "id": id })).await;
        assert_eq!((t["ticket"]["id"].as_str(), t["ticket"]["parent"].as_str()), (Some("THEME-2.1"), Some("THEME-2")), "{id}: {t}");
    }
    let t = one(&ada, "tickets.get", json!({ "id": "THEME-2.1" })).await;
    assert!(t["ticket"]["address"].as_str().unwrap().ends_with("THEME-2.1"), "{t}");
    // Named as a parent and a blocker; the filter's `under` reads it.
    let made = one(&ada, "tickets.create", json!({ "epic": "THEME", "title": "child", "parent": "THEME-2.1", "blocked_by": ["THEME-2.1"] })).await;
    assert_eq!((made["ticket"]["parent"].as_str(), made["ticket"]["blocked_by"][0].as_str()), (Some("THEME-2.1"), Some("THEME-2.1")), "{made}");
    for under in ["THEME-2.1", "THEME-3"] {
        let listed = call(&ada, "tickets.list", json!({ "filter": format!("under {under}"), "summary": true })).await;
        let mut ids: Vec<&str> = listed.iter().filter_map(|e| e["summary"]["id"].as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["THEME-2.1", "THEME-5"], "under {under}: {listed:?}");
    }
}

/// TICKETS-28: `tickets.subtasks.create` over the wire, as an editor of the
/// shortcode: `.1 .2 .3`, hidden, absent from the nav's views, present in
/// `subtasks.list` and `list --parent`; a missing parent refused in band.
#[tokio::test]
async fn subtasks_create_names_the_next_dot_n_and_hides_it() {
    let port = start().await;
    let boss = as_key(port, &BOSS, "boss").await;
    for (title, extra) in [("the theme", json!({ "kind": "scope" })), ("area", json!({ "kind": "execution" }))] {
        let mut p = json!({ "epic": "THEME", "title": title });
        p.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        assert_eq!(call(&boss, "tickets.create", p).await[0]["type"], "created");
    }
    let g = one(&boss, "members.grant", json!({ "principal": principal(&ADA), "scope": "THEME", "role": "editor" })).await;
    assert_ne!(g["type"], "error", "{g}");
    let ada = as_key(port, &ADA, "ada").await;

    let mut made = Vec::new();
    for title in ["one", "two", "three"] {
        let t = one(&ada, "tickets.subtasks.create", json!({ "parent": "THEME-2", "title": title, "body": format!("the body of {title}") })).await;
        assert_eq!(t["type"], "created", "{t}");
        made.push(t["ticket"].clone());
    }
    assert_eq!(made.iter().map(|t| t["id"].as_str().unwrap()).collect::<Vec<_>>(), ["THEME-2.1", "THEME-2.2", "THEME-2.3"]);
    assert!(made.iter().all(|t| t["hidden"] == true && t["parent"] == "THEME-2"), "{made:?}");

    // In the parent's subtasks, in order, and its children; in no nav view.
    let subs = call(&ada, "tickets.subtasks.list", json!({ "parent": "THEME-2" })).await;
    let ids = |evs: &[Value]| evs.iter().filter_map(|e| e["summary"]["id"].as_str().map(String::from)).collect::<Vec<_>>();
    assert_eq!(ids(&subs), ["THEME-2.1", "THEME-2.2", "THEME-2.3"], "{subs:?}");
    let kids = call(&ada, "tickets.list", json!({ "parent": "THEME-2", "summary": true })).await;
    assert_eq!(ids(&kids), ["THEME-2.1", "THEME-2.2", "THEME-2.3"], "{kids:?}");
    let top = call(&ada, "tickets.nav.tree", json!({ "epic": "THEME", "filter": "not category done", "matches_only": true })).await;
    assert!(!top.is_empty() && !top.iter().any(|e| e.to_string().contains("THEME-2.")), "{top:?}");
    let all = call(&ada, "tickets.list", json!({ "filter": "in THEME", "summary": true })).await;
    assert_eq!(ids(&all), ["THEME-1", "THEME-2"], "{all:?}");

    // A parent that is no ticket: refused in band, nothing written.
    let e = one(&ada, "tickets.subtasks.create", json!({ "parent": "THEME-99", "title": "x" })).await;
    assert_eq!(e["type"], "error", "{e}");
    assert_eq!(one(&ada, "tickets.subtasks.create", json!({ "parent": "THEME-2", "title": "four" })).await["ticket"]["id"], "THEME-2.4");
}
