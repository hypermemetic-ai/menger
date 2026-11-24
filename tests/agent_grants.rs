//! A startup delegation exercised on the published WebSocket protocol.
mod support;
use futures::{StreamExt, stream};
use plexus_rpc::client::{InputItem, MethodRef, StreamItem, Transport, WsTransport};
use serde_json::{Value, json};
use std::time::Duration;
use support::{call, connect, connect_as, free_port, principal_of};

async fn socket(port: u16, seed: &[u8; 32]) -> WsTransport {
    let proof = support::proof_of(seed, port);
    WsTransport::connect_with_headers(
        &format!("ws://127.0.0.1:{port}"),
        "menger",
        &[("authorization".into(), format!("Bearer {proof}"))],
    )
    .await
    .unwrap()
}

async fn forbidden(c: &jsonrpsee::ws_client::WsClient, params: Value) {
    let items = call(c, "agent.connect", params).await;
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["error_kind"], "forbidden", "{items:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_the_named_delegate_can_drive_the_exact_slot_in_its_org() {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let db = dir.path().join("grants.db");
    let extra = ["--no-shell".into()];
    let port = free_port().await;
    let setup = support::spawn_menger(port, &db, &extra).await;
    let admin = connect(port).await;
    let owner = [0x41; 32];
    let builder = [0x42; 32];
    let other_member = [0x43; 32];
    let other_org = [0x44; 32];
    for org in ["acme", "elsewhere"] {
        let made = call(&admin, "orgs.create", json!({"name":org})).await;
        assert!(!made.is_empty() && made[0]["type"] != "error", "{made:?}");
    }
    for (key, scope) in [
        (&owner, "acme:"),
        (&builder, "acme:"),
        (&builder, "elsewhere:"),
        (&other_member, "acme:"),
        (&other_org, "elsewhere:"),
    ] {
        let granted = call(
            &admin,
            "members.grant",
            json!({"principal":principal_of(key),"scope":scope,"role":"agent_user"}),
        )
        .await;
        assert_eq!(granted[0]["type"], "grant", "{granted:?}");
    }
    drop(admin);
    drop(setup);

    let owner_id = principal_of(&owner);
    let file = dir.path().join("access.grants");
    let policy = format!(
        r#"
        principal(builder = "{}")
        principal(owner = "{owner_id}")
        principal(elsewhere = "{}")
        grant(principal = builder, method = agent.connect, target = {{ org: "acme:", owner: owner, agent: "notes" }})
        grant(principal = elsewhere, method = agent.connect, target = {{ org: "acme:", owner: owner, agent: "notes" }})
    "#,
        principal_of(&builder),
        principal_of(&other_org)
    );
    std::fs::write(&file, policy).unwrap();
    let port = free_port().await;
    let _server = support::spawn_with_grant_file(port, &db, &extra, Some(&file)).await;
    let builder_ws = connect_as(&builder, port).await;
    let addr = json!({"name":"notes","owner":owner_id});
    forbidden(&connect_as(&other_member, port).await, addr.clone()).await;
    forbidden(&connect_as(&other_org, port).await, addr.clone()).await;
    forbidden(&connect(port).await, addr.clone()).await;
    forbidden(&builder_ws, json!({"owner":owner_id,"name":"work"})).await;
    forbidden(
        &builder_ws,
        json!({"owner":principal_of(&other_member),"name":"notes"}),
    )
    .await;
    let forged = call(&builder_ws, "agent.attach", addr.clone()).await;
    assert_eq!(forged[0]["error_kind"], "invalid_params", "{forged:?}");

    let token = call(
        &builder_ws,
        "session.login",
        json!({"scope":["agent_user@elsewhere:"]}),
    )
    .await;
    let scoped = token[0]["token"].as_str().expect("scoped session");
    let mut headers = jsonrpsee::ws_client::HeaderMap::new();
    headers.insert("authorization", format!("Bearer {scoped}").parse().unwrap());
    let scoped_ws = jsonrpsee::ws_client::WsClientBuilder::default()
        .set_headers(headers)
        .build(format!("ws://127.0.0.1:{port}"))
        .await
        .unwrap();
    forbidden(&scoped_ws, addr.clone()).await;

    let host = socket(port, &owner).await;
    let delegate = socket(port, &builder).await;
    let prompt = json!({"json":r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#});
    let reply = json!({"json":r#"{"jsonrpc":"2.0","id":1,"result":{}}"#});
    let input = |v| Box::pin(stream::iter([Ok(InputItem::Json(v))]).chain(stream::pending()));
    let mut pending = delegate.call_with_input(
        MethodRef::named("agent", "connect"),
        addr,
        input(prompt.clone()),
    );
    assert!(
        tokio::time::timeout(Duration::from_millis(100), pending.next())
            .await
            .is_err(),
        "an admitted offline call waits"
    );
    let mut offer = host.call_with_input(
        MethodRef::named("agent", "attach"),
        json!({"name":"notes"}),
        input(reply.clone()),
    );
    let (a, b) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(pending.next(), offer.next())
    })
    .await
    .unwrap();
    for (got, want) in [(a, reply), (b, prompt)] {
        assert!(
            matches!(got, Some(Ok(StreamItem::Data { ref content, .. })) if content == &want),
            "{got:?}"
        );
    }
}

#[tokio::test]
async fn invalid_policy_refuses_startup() {
    use std::process::{Command, Stdio};
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let db = dir.path().join("startup.db");
    let file = dir.path().join("access.grants");
    let port = free_port().await;
    let setup = support::spawn_menger(port, &db, &["--no-shell".into()]).await;
    let admin = connect(port).await;
    for name in ["acme", "other"] {
        let org = call(&admin, "orgs.create", json!({"name":name})).await;
        assert_ne!(org[0]["type"], "error");
    }
    drop(admin);
    drop(setup);
    let text = format!(
        r#"grant(principal = "{0}", method = agent.connect, target = {{ org: "acme:", owner: "{0}", agent: "notes" }})"#,
        support::admin()
    );
    for (bad, detail) in [
        (text.replace("acme:", "*"), "organization"),
        (text.replace("acme:", "missing:"), "organization"),
        (text.replace("notes", "*"), "exact agent"),
        (
            text.replace("agent.connect", "agent.attach"),
            "agent.attach",
        ),
        (text.replace(&support::admin(), "builder"), "entry 1"),
        (text.replace("owner:", "typo:"), "typo"),
        (
            format!("{text}\n{}", text.replace("acme:", "other:")),
            "two organizations",
        ),
    ] {
        std::fs::write(&file, bad).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_menger"))
            .args(["start", "--foreground", "--no-shell", "--port"])
            .arg(port.to_string())
            .args(support::login_args())
            .arg("--db-path")
            .arg(&db)
            .arg("--data-dir")
            .arg(dir.path())
            .env("MENGER_GRANTS", &file)
            .env("PLEXUS_NO_REGISTRY", "1")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let exited = tokio::time::timeout(Duration::from_secs(5), async {
            while child.try_wait().unwrap().is_none() {
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        })
        .await
        .is_ok();
        if !exited {
            child.kill().unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let msg = String::from_utf8_lossy(&out.stderr);
        assert!(
            exited
                && !out.status.success()
                && msg.contains("MENGER_GRANTS")
                && msg.contains(detail),
            "{msg}"
        );
        assert!(
            tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .is_err()
        );
    }
}
