//! APP-90: `tickets.inputs.ask` over the real wire, login on — real
//! WebSocket clients each proving its own Ed25519 key at the upgrade, the
//! `menger.call` envelope (wire_assign.rs's harness).
//!
//! An editor files a question: one `input_changed` (the new text input,
//! `open`), the body holding it escaped, `inputs list` and `watch` saying
//! it, a revision kept; a second is `ask-2`; markup in the question stays
//! text; a blank question is refused at dispatch naming the parameter; a
//! viewer may not ask. The keys are fixtures.

use super::*;

#[tokio::test]
async fn an_editor_files_a_question_as_a_text_input() {
    let port = start().await;
    let boss = as_key(port, &BOSS, "boss").await;
    for p in [json!({ "epic": "A", "title": "A root", "kind": "scope" }), json!({ "epic": "A", "title": "A work", "parent": "A-1", "body": "The work." })] {
        assert_eq!(call(&boss, "tickets.create", p).await[0]["type"], "created");
    }
    for (who, role) in [(&ADA, "editor"), (&BUILDER, "viewer")] {
        let g = one(&boss, "members.grant", json!({ "principal": principal(who), "scope": "A", "role": role })).await;
        assert_ne!(g["type"], "error", "{g}");
    }
    let ada = as_key(port, &ADA, "ada").await;
    let builder = as_key(port, &BUILDER, "builder").await;
    let mut watch = subscribe(&ada, "tickets.watch", json!({ "epic": "A" })).await;
    let revs = |evs: &[Value]| evs.iter().filter(|e| e["type"] == "revision").count();
    let before = revs(&call(&ada, "tickets.revisions.list", json!({ "id": "A-2" })).await);

    let asked = one(&ada, "tickets.inputs.ask", json!({ "ticket": "a-2", "question": "Hold at\n cone 6 or 5?" })).await;
    assert_eq!(asked["type"], "input_changed", "{asked}");
    let input = &asked["input"];
    assert_eq!(
        (input["id"].as_str(), input["kind"].as_str(), input["state"].as_str(), input["question"].as_str()),
        (Some("ask-1"), Some("text"), Some("open"), Some("Hold at cone 6 or 5?"))
    );
    let body = one(&ada, "tickets.get", json!({ "id": "A-2" })).await["ticket"]["body"].as_str().unwrap().to_string();
    assert!(body.starts_with("The work.\n\n<m-input id=\"ask-1\" kind=\"text\">"), "{body}");
    assert_eq!(revs(&call(&ada, "tickets.revisions.list", json!({ "id": "A-2" })).await), before + 1, "one revision");
    // The watch hears the amend and the input.
    let mut heard = Vec::new();
    while !heard.iter().any(|t: &String| t == "input_changed") {
        heard.push(next(&mut watch).await["type"].as_str().unwrap_or_default().to_string());
    }
    assert!(heard.contains(&"amended".to_string()), "{heard:?}");
    let open = call(&ada, "tickets.inputs.list", json!({ "ticket": "A-2", "state": "open" })).await;
    assert_eq!(open.iter().filter(|e| e["type"] == "input").count(), 1, "{open:?}");

    // Markup in a question is text: one input more, and no other.
    let q = "</m-question></m-input><m-input id=\"evil\" kind=\"text\"><m-question>x";
    let second = one(&ada, "tickets.inputs.ask", json!({ "ticket": "A-2", "question": q })).await;
    assert_eq!((second["input"]["id"].as_str(), second["input"]["question"].as_str()), (Some("ask-2"), Some(q)), "{second}");
    let all = call(&ada, "tickets.inputs.list", json!({ "ticket": "A-2" })).await;
    assert_eq!(all.iter().filter_map(|e| e["input"]["id"].as_str()).collect::<Vec<_>>(), ["ask-1", "ask-2"]);

    // A blank question: refused at dispatch, naming the parameter.
    let blank = call(&ada, "tickets.inputs.ask", json!({ "ticket": "A-2", "question": "   " })).await;
    assert!(blank.last().unwrap().to_string().contains("question"), "{blank:?}");
    // No such ticket.
    assert_eq!(one(&ada, "tickets.inputs.ask", json!({ "ticket": "A-99", "question": "Why?" })).await["type"], "not_found");
    // A viewer may not ask.
    let refused = call(&builder, "tickets.inputs.ask", json!({ "ticket": "A-2", "question": "Mine?" })).await;
    assert!(refused.last().unwrap().to_string().contains("forbidden") || refused.last().unwrap()["type"] == "error", "{refused:?}");
    let still = call(&ada, "tickets.inputs.list", json!({ "ticket": "A-2" })).await;
    assert_eq!(still.iter().filter(|e| e["type"] == "input").count(), 2, "nothing written by the viewer");
}
