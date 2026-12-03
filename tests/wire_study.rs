//! STUDY-2 through the binary, its login gate and the menger.call envelope.
mod support;
use jsonrpsee::ws_client::WsClient;
use serde_json::{json, Value};

struct Server {
    _process: support::Spawned,
    _dir: tempfile::TempDir,
    admin: WsClient,
    port: u16,
}

impl Server {
    async fn start() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let port = support::free_port().await;
        let shell = support::free_port().await;
        let study = dir.path().join("courses.db");
        let extra = [
            "--shell-port".into(),
            shell.to_string(),
            "--no-shell".into(),
            "--study-db-path".into(),
            study.display().to_string(),
        ];
        let process = support::spawn_menger(port, &dir.path().join("tickets.db"), &extra).await;
        let admin = support::connect(port).await;
        assert_eq!(one(&admin, "orgs.create", json!({"name":"study-school"})).await["type"], "created");
        assert!(study.is_file());
        assert!(!dir.path().join("study.db").exists());
        Self {
            _process: process,
            _dir: dir,
            admin,
            port,
        }
    }
}

async fn one(client: &WsClient, method: &str, params: Value) -> Value {
    let events = support::call(client, method, params).await;
    assert_eq!(events.len(), 1, "{method}: {events:?}");
    events.into_iter().next().unwrap()
}

async fn make(client: &WsClient, kind: &str, parent: Option<&str>, title: &str) -> String {
    let e = one(client, "study.create", json!({ "kind":kind, "parent":parent, "title":title })).await;
    assert_eq!(e["type"], "created", "{e}");
    e["id"].as_str().unwrap().into()
}

async fn outline(c: &WsClient, id: Option<&str>) -> Vec<Value> {
    let e = one(c, "study.outline", json!({"id": id})).await;
    assert_eq!(e["type"], "outline", "{e}");
    e["items"].as_array().unwrap().to_vec()
}

async fn get(c: &WsClient, id: &str) -> Value {
    let e = one(c, "study.get", json!({"id": id})).await;
    assert_eq!(e["type"], "document", "{e}");
    e
}

fn ids(rows: &[Value]) -> Vec<&str> {
    rows.iter().map(|row| row["id"].as_str().unwrap()).collect()
}

#[tokio::test]
async fn allowed_and_refused_places() {
    let server = Server::start().await;
    let c = &server.admin;
    let root = make(c, "course", None, "Trees").await;
    let unit = make(c, "unit", Some(&root), "Nodes").await;
    let lesson = make(c, "lesson", Some(&root), "Branches").await;
    make(c, "concept", Some(&unit), "Leaf").await;
    let concept = make(c, "concept", Some(&lesson), "Edge").await;
    let before = outline(c, Some(&root)).await;
    for (kind, parent, parent_kind) in [
        ("course", Some(&root), "course"),
        ("unit", Some(&lesson), "lesson"),
        ("lesson", Some(&lesson), "lesson"),
        ("unit", None, "no parent"),
        ("course", Some(&concept), "concept"),
        ("unit", Some(&concept), "concept"),
        ("lesson", Some(&concept), "concept"),
        ("concept", Some(&concept), "concept"),
    ] {
        let e = one(c, "study.create", json!({"kind": kind, "title": "Bad", "parent": parent})).await;
        assert_eq!(e["reason"], "misplaced", "{e}");
        let msg = e["message"].as_str().unwrap();
        assert!(msg.contains(kind) && msg.contains(parent_kind), "{msg}");
        assert_eq!(outline(c, Some(&root)).await, before);
    }
    assert_eq!(ids(&outline(c, None).await), [&root]);
}

#[tokio::test]
async fn reordering_a_cycle_and_reading_on() {
    let server = Server::start().await;
    let c = &server.admin;
    let course = make(c, "course", None, "Order").await;
    let a = make(c, "unit", Some(&course), "A").await;
    let b = make(c, "unit", Some(&course), "B").await;
    let x = make(c, "lesson", Some(&a), "X").await;
    let y = make(c, "lesson", Some(&a), "Y").await;
    let z = make(c, "lesson", Some(&a), "Z").await;
    let w = make(c, "lesson", Some(&b), "W").await;
    let next_course = make(c, "course", None, "Elsewhere").await;
    assert_eq!(one(c, "study.move", json!({"id":z})).await["type"], "moved");
    let before = outline(c, Some(&course)).await;
    assert_eq!(ids(&before), [&course, &a, &z, &x, &y, &b, &w]);
    for (r, (kind, title, depth, parent)) in before.iter().zip([
        ("course", "Order", 0, None),
        ("unit", "A", 1, Some(&course)),
        ("lesson", "Z", 2, Some(&a)),
        ("lesson", "X", 2, Some(&a)),
        ("lesson", "Y", 2, Some(&a)),
        ("unit", "B", 1, Some(&course)),
        ("lesson", "W", 2, Some(&b)),
    ]) {
        assert_eq!(*r, json!({"id":r["id"],"kind":kind,"title":title,"depth":depth,"parent":parent}));
    }
    for dest in [&y, &a] {
        assert_eq!(one(c, "study.move", json!({"id":a,"parent":dest})).await["reason"], "misplaced");
    }
    assert_eq!(outline(c, Some(&course)).await, before);
    let leaf = get(c, &y).await;
    assert_eq!(leaf["path"], json!([course, a, y]));
    assert_eq!(leaf["previous"], x);
    assert_eq!(leaf["next"], b);
    assert_eq!(get(c, &a).await["children"], json!([z, x, y]));
    assert!(get(c, &course).await["previous"].is_null());
    assert!(get(c, &w).await["next"].is_null());
    let inserted = one(c, "study.create", json!({"kind":"concept","title":"Case","parent":a,"after":x})).await;
    assert_eq!(inserted["type"], "created");
    let child = &inserted["id"];
    assert_eq!(get(c, &a).await["children"], json!([z, x, child, y]));
    assert_eq!(one(c, "study.move", json!({"id":a,"parent":next_course})).await["type"], "moved");
    assert_eq!(get(c, &y).await["path"], json!([next_course, a, y]));
    assert_eq!(one(c, "study.move", json!({"id":z,"parent":b,"after":w})).await["type"], "moved");
    assert_eq!(get(c, &b).await["children"], json!([w, z]));
}

#[tokio::test]
async fn shapes_amendment_and_limits() {
    let server = Server::start().await;
    let c = &server.admin;
    let course = make(c, "course", None, "Shape").await;
    let unit = make(c, "unit", Some(&course), "Start").await;
    let lesson = make(c, "lesson", Some(&course), "Example").await;
    let concept = make(c, "concept", Some(&lesson), "Term").await;
    let overview = vec!["Overview", "Who it is for and what they need first", "What you will be able to do"];
    for (id, expected) in [
        (&course, overview.clone()),
        (&unit, overview),
        (
            &lesson,
            vec!["Objective", "What you need first", "The idea", "Worked example", "Check"],
        ),
        (
            &concept,
            vec!["Definition", "Characteristics", "Example", "Non-example", "Misconception"],
        ),
    ] {
        let d = get(c, id).await;
        let sections: Vec<_> = d["document"]["body"]
            .as_str()
            .unwrap()
            .trim_end()
            .split("\n\n")
            .map(|section| {
                let mut lines = section.lines();
                let heading = lines.next().unwrap().strip_prefix("## ").unwrap();
                assert!(!lines.next().unwrap().trim().is_empty());
                assert_eq!(lines.next(), None);
                heading
            })
            .collect();
        assert_eq!(sections, expected);
    }
    let body = "\tCustom markdown 🪵  \r\n";
    let made = one(
        c,
        "study.create",
        json!({"kind":"lesson","parent":course,"title":"Custom","body":body}),
    )
    .await;
    let id = made["id"].as_str().unwrap();
    assert!(id.len() == 8 && id.bytes().all(|b| b"0123456789abcdefghjkmnpqrstvwxyz".contains(&b)));
    assert_eq!(get(c, &id.to_ascii_uppercase()).await["document"]["body"], body);
    let title = "木".repeat(200);
    assert_eq!(one(c, "study.amend", json!({"id":id,"title":title})).await["type"], "amended");
    assert_eq!(get(c, id).await["document"]["body"], body);
    assert_eq!(one(c, "study.amend", json!({"id":id,"body":""})).await["type"], "amended");
    let amended = get(c, id).await;
    assert_eq!(amended["document"]["title"], title);
    assert_eq!(amended["document"]["body"], "");
    assert_eq!(one(c, "study.amend", json!({"id":id})).await["reason"], "empty_amendment");
    assert_eq!(
        one(c, "study.amend", json!({"id":id,"title":"Both","body":"Changed"})).await["type"],
        "amended"
    );
    for bad in [
        json!({"id":id,"title":" \t "}),
        json!({"id":id,"title":"木".repeat(201)}),
        json!({"id":id,"body":"x".repeat(menger_notes::vocab::BODY_MAX + 1)}),
    ] {
        let e = one(c, "study.amend", bad).await;
        assert_eq!(e["error_kind"], "invalid_params", "{e}");
        assert_eq!(e["code"], "-32602");
    }
    let after = get(c, id).await;
    assert_eq!(after["document"]["title"], "Both");
    assert_eq!(after["document"]["body"], "Changed");
}

#[tokio::test]
async fn deleting_a_unit_counts_its_four_lessons() {
    let server = Server::start().await;
    let c = &server.admin;
    let root = make(c, "course", None, "Delete").await;
    let unit = make(c, "unit", Some(&root), "Group").await;
    for title in ["one", "two", "three", "four"] {
        make(c, "lesson", Some(&unit), title).await;
    }
    let before = outline(c, Some(&root)).await;
    let no = one(c, "study.delete", json!({"id":unit})).await;
    assert_eq!(no["reason"], "has_children");
    assert!(no["message"].as_str().unwrap().contains("4 descendants"));
    assert_eq!(outline(c, Some(&root)).await, before);
    assert_eq!(
        one(c, "study.delete", json!({"id":unit,"subtree":true})).await,
        json!({"type":"deleted","id":unit,"count":5})
    );
    assert_eq!(ids(&outline(c, Some(&root)).await), [&root]);
    assert_eq!(one(c, "study.delete", json!({"id":root})).await["count"], 1);
    assert!(outline(c, None).await.is_empty());
}

#[tokio::test]
async fn other_organizations_are_hidden_and_viewers_cannot_write() {
    let server = Server::start().await;
    let admin = &server.admin;
    for org in ["academy", "college"] {
        assert_eq!(one(admin, "orgs.create", json!({"name":org})).await["type"], "created");
    }
    let editor_seed = [41; 32];
    let viewer_seed = [42; 32];
    for (seed, role) in [(&editor_seed, "editor"), (&viewer_seed, "viewer")] {
        let e = one(
            admin,
            "members.grant",
            json!({"principal":support::principal_of(seed),"role":role,"scope":"academy:"}),
        )
        .await;
        assert_eq!(e["type"], "grant", "{e}");
    }
    let editor = support::connect_as(&editor_seed, server.port).await;
    let viewer = support::connect_as(&viewer_seed, server.port).await;
    let own = make(&editor, "course", None, "My course").await;
    assert_eq!(get(&viewer, &own).await["document"]["org"], "academy");
    let foreign = one(admin, "study.create", json!({"kind":"course","title":"Elsewhere","org":"college"})).await;
    let foreign = foreign["id"].as_str().unwrap();
    for client in [&editor, &viewer] {
        assert_eq!(ids(&outline(client, None).await), [&own]);
    }
    let missing = make(&editor, "course", None, "Removed").await;
    assert_eq!(one(&editor, "study.delete", json!({"id":missing})).await["count"], 1);
    for method in ["get", "outline", "amend", "delete", "move"] {
        let named = |id: &str| {
            if method == "amend" {
                json!({"id":id,"body":"change"})
            } else {
                json!({"id":id})
            }
        };
        let method = format!("study.{method}");
        assert_eq!(one(&editor, &method, named(foreign)).await, json!({"type":"not_found"}));
        assert_eq!(one(&editor, &method, named(&missing)).await, json!({"type":"not_found"}));
    }
    assert_eq!(
        one(&editor, "study.create", json!({"kind":"unit","parent":foreign,"title":"hidden"})).await["type"],
        "not_found"
    );
    let unit = make(&editor, "unit", Some(&own), "local").await;
    assert_eq!(
        one(&editor, "study.move", json!({"id":unit,"parent":foreign})).await["type"],
        "not_found"
    );
    let cross = one(admin, "study.move", json!({"id":unit,"parent":foreign})).await;
    assert_eq!(cross["reason"], "misplaced");
    assert_eq!(get(&editor, &unit).await["document"]["parent"], own);
    for (method, params) in [
        ("create", json!({"kind":"course","title":"Cannot"})),
        ("amend", json!({"id":own,"body":"bad"})),
        ("move", json!({"id":own})),
        ("delete", json!({"id":own})),
    ] {
        let method = format!("study.{method}");
        let e = one(&viewer, &method, params).await;
        assert_eq!(e["error_kind"], "forbidden", "{e}");
        assert_eq!(e["grant"], method);
    }
    assert_eq!(one(&editor, "study.delete", json!({"id":own,"subtree":true})).await["count"], 2);
}
