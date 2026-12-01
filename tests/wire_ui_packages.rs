//! PKG-7: menger's ui service takes npm packages from the registry it is
//! started with (`--ui-registry`) — over the socket, a spawned `menger`
//! under the fixture operator with its own ui file, an author key and
//! `--ui-svelte-compiler` (plexus-ui's module, where a package's modules
//! are made). The registry here is the test's own, on this machine: one
//! package, its tarball made in the test and held to its sha512.
//!
//! A package is added by who may push and by no editor, listed, and
//! imported by name by a component `ui.author` compiles into the bundle
//! `notes`; one not held is refused saying how it is added. Started with no
//! registry, every add is refused `no_registry` and nothing else changes.
//! An address that is no registry's, and a registry with no Svelte module,
//! stop the start, naming the flag. Servers on ports the OS hands out,
//! their files under the test's own directory. The page — a component drawn
//! in a note's slot with the package it imports — is `tests/pages/slot.mjs`.

mod support;

use base64::Engine;
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use support::{connect, connect_as, free_port, login_args, principal_of, spawn_menger, ui_args};

/// An editor's key: it authors, and adds no package.
const EDITOR: [u8; 32] = [0x2b; 32];

/// A component that imports `greet` from the package `lib`.
const GREETS: &str = "<script module>\n  export const uses = [];\n</script>\n\n<script>\n  import { greet } from \"lib\";\n  let { name = \"you\" } = $props();\n</script>\n\n<p class=\"hello\">{greet(name)}</p>\n";

/// One that imports a package nobody added.
const ASKS: &str = "<script module>\n  export const uses = [];\n</script>\n\n<script>\n  import { nothing } from \"never-added\";\n  const n = nothing;\n</script>\n\n<p>{typeof n}</p>\n";

/// `files` as npm packs them: a gzipped tar under `package/`.
fn tarball(files: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default()));
    for (path, text) in files {
        let mut h = tar::Header::new_gnu();
        h.set_size(text.len() as u64);
        h.set_mode(0o644);
        h.set_cksum();
        tar.append_data(&mut h, format!("package/{path}"), text.as_bytes()).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

/// A registry on this machine that has `lib` 0.2.0 and nothing else,
/// answering as npm's does: a version's document, the package's, the
/// tarball. Its address.
async fn registry() -> String {
    use axum::routing::get;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let tgz = tarball(&[
        ("package.json", r#"{"name":"lib","version":"0.2.0","type":"module","license":"MIT","exports":{".":"./index.js"}}"#),
        ("index.js", "export const greet = (name) => `hello, ${name}`;\n"),
    ]);
    let integrity = format!("sha512-{}", base64::engine::general_purpose::STANDARD.encode(Sha512::digest(&tgz)));
    let doc = json!({ "name": "lib", "version": "0.2.0", "license": "MIT", "dist": { "tarball": format!("{base}/t/lib-0.2.0.tgz"), "integrity": integrity } });
    let all = json!({ "name": "lib", "dist-tags": { "latest": "0.2.0" }, "versions": { "0.2.0": doc } });
    let app = axum::Router::new()
        .route("/lib/0.2.0", get(move || { let d = doc.clone(); async move { axum::Json(d) } }))
        .route("/lib", get(move || { let d = all.clone(); async move { axum::Json(d) } }))
        .route("/t/lib-0.2.0.tgz", get(move || { let t = tgz.clone(); async move { t } }));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    base
}

struct Server {
    _s: support::Spawned,
    ws: u16,
    _dir: tempfile::TempDir,
}

/// A menger that authors `svelte/1`, taking packages from `registry` when one is named.
async fn spawn(registry: Option<&str>) -> Server {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let ws = free_port().await;
    let mut extra = vec!["--no-shell".to_string()];
    extra.extend(ui_args(&dir.path().join("ui.db")));
    extra.extend(["--ui-author-key".to_string(), dir.path().join("author.key").display().to_string()]);
    extra.extend(["--ui-svelte-compiler".to_string(), support::svelte_compiler_wasm().display().to_string()]);
    if let Some(r) = registry {
        extra.extend(["--ui-registry".to_string(), r.to_string()]);
    }
    let s = spawn_menger(ws, &dir.path().join("t.db"), &extra).await;
    Server { _s: s, ws, _dir: dir }
}

/// A call's items, as `support::call` reads them — but waited on for a
/// minute an item: a package is fetched and its modules made before the
/// call says so.
async fn call(c: &jsonrpsee::ws_client::WsClient, method: &str, params: Value) -> Vec<Value> {
    use jsonrpsee::core::client::{Subscription, SubscriptionClientT};
    use jsonrpsee::core::params::ObjectParams;
    let mut p = ObjectParams::new();
    p.insert("method", method).unwrap();
    p.insert("params", params).unwrap();
    let mut s: Subscription<Value> = c.subscribe("menger.call", p, "menger.call_unsub").await.unwrap();
    let mut out = Vec::new();
    while let Ok(Some(Ok(item))) = tokio::time::timeout(std::time::Duration::from_secs(60), s.next()).await {
        match item["type"].as_str() {
            Some("data") => match item["content"].clone() {
                c if c["type"] == "rows" => out.extend(c["items"].as_array().cloned().unwrap_or_default()),
                c => out.push(c),
            },
            Some("error") => {
                out.push(item);
                break;
            }
            _ => break,
        }
    }
    out
}

fn author(name: &str, source: &str) -> Value {
    json!({ "bundle": "notes", "sources": [{ "name": name, "source": source, "profile": "svelte/1" }] })
}

fn held(list: &[Value]) -> Vec<(String, String)> {
    list.iter().filter(|e| e["type"] == "package").map(|e| (e["name"].as_str().unwrap().to_string(), e["version"].as_str().unwrap().to_string())).collect()
}

/// Started with a registry: who may push adds a package, an editor does
/// not; it is listed; a component authored into the bundle `notes` imports
/// it by name, and one importing a package nobody added is refused saying
/// how it is added.
#[tokio::test]
async fn a_package_is_added_and_an_authored_component_imports_it() {
    let m = spawn(Some(&registry().await)).await;
    let admin = connect(m.ws).await;

    // The grant is a push's: the deployer's, and no editor's.
    for method in ["ui.packages.add", "ui.packages.remove"] {
        let req = call(&admin, "auth.requires", json!({ "method": method })).await;
        assert_eq!(req[0]["roles"], json!(["deployer", "admin"]), "{method}: {req:?}");
    }
    let granted = call(&admin, "members.grant", json!({ "principal": principal_of(&EDITOR), "scope": "*", "role": "editor" })).await;
    assert!(granted.iter().all(|e| e["type"] != "error"), "{granted:?}");
    let editor = connect_as(&EDITOR, m.ws).await;
    let no = call(&editor, "ui.packages.add", json!({ "name": "lib", "version": "0.2.0" })).await;
    assert!(no.iter().any(|e| e["type"] == "error") && no.iter().all(|e| e["type"] != "package_added"), "an editor adds none: {no:?}");
    assert!(held(&call(&editor, "ui.packages.list", json!({})).await).is_empty(), "and nothing was kept; the list is a reader's");

    let added = call(&admin, "ui.packages.add", json!({ "name": "lib", "version": "0.2.0" })).await;
    let a = added.iter().find(|e| e["type"] == "package_added").unwrap_or_else(|| panic!("lib is added: {added:?}"));
    assert_eq!((a["name"].as_str(), a["version"].as_str(), a["license"].as_str(), a["new"].as_bool()), (Some("lib"), Some("0.2.0"), Some("MIT"), Some(true)), "{a}");
    assert_eq!(held(&call(&admin, "ui.packages.list", json!({})).await), [("lib".to_string(), "0.2.0".to_string())]);

    // The editor authors a component that imports it by name.
    let made = call(&editor, "ui.author", author("x-greets", GREETS)).await;
    assert_eq!(made[0]["type"], "authored", "{made:?}");

    // One nobody added: refused at its line, saying what adds it.
    let asked = call(&editor, "ui.author", author("x-asks", ASKS)).await;
    assert_eq!((asked[0]["type"].as_str(), asked[0]["reason"].as_str(), asked[0]["name"].as_str()), (Some("refused"), Some("compile_failed"), Some("x-asks")), "{asked:?}");
    assert!(asked[0]["message"].as_str().unwrap().contains("ui.packages add --name never-added"), "{asked:?}");

    // A package the registry does not have.
    let none = call(&admin, "ui.packages.add", json!({ "name": "never-published", "version": "1.0.0" })).await;
    assert_eq!((none[0]["type"].as_str(), none[0]["reason"].as_str()), (Some("refused"), Some("unknown_package")), "{none:?}");
}

/// Started with no registry, menger takes packages from nowhere: every add
/// is refused `no_registry`, the list is empty, and an author is as it was.
#[tokio::test]
async fn without_a_registry_every_add_is_refused() {
    let m = spawn(None).await;
    let c = connect(m.ws).await;
    let no = call(&c, "ui.packages.add", json!({ "name": "lib", "version": "0.2.0" })).await;
    assert_eq!((no[0]["type"].as_str(), no[0]["reason"].as_str()), (Some("refused"), Some("no_registry")), "{no:?}");
    assert!(no[0]["message"].as_str().unwrap().contains("--ui-registry"), "it names the flag: {no:?}");
    assert!(held(&call(&c, "ui.packages.list", json!({})).await).is_empty());
    let made = call(&c, "ui.author", author("x-asks", ASKS)).await;
    assert_eq!((made[0]["type"].as_str(), made[0]["reason"].as_str()), (Some("refused"), Some("compile_failed")), "an npm import is refused as it always was: {made:?}");
}

/// What a start with `flags` says when it does not start.
async fn refused_start(flags: &[&str]) -> String {
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_menger"));
    cmd.args(["start", "--foreground"]).arg("--port").arg(free_port().await.to_string()).arg("--db-path").arg(dir.path().join("t.db")).arg("--data-dir").arg(dir.path()).arg("--no-shell");
    cmd.args(login_args()).args(ui_args(&dir.path().join("ui.db"))).args(flags);
    cmd.env("PLEXUS_NO_REGISTRY", "1").env_remove("MENGER_UI_SVELTE_COMPILER").env_remove("MENGER_UI_REGISTRY").stdin(std::process::Stdio::null());
    let out = tokio::task::spawn_blocking(move || cmd.output().expect("menger runs")).await.unwrap();
    assert!(!out.status.success(), "it does not start: {:?}", out.status);
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// An address that is no registry's stops the start, naming the flag; so
/// does a registry with no Svelte compiler module to make a package in.
#[tokio::test]
async fn what_cannot_take_packages_stops_the_start() {
    let module = support::svelte_compiler_wasm().display().to_string();
    let said = refused_start(&["--ui-svelte-compiler", &module, "--ui-registry", "http://registry.example"]).await;
    assert!(said.contains("--ui-registry") && said.contains("not https"), "names the flag and why: {said}");
    let said = refused_start(&["--ui-registry", "https://registry.npmjs.org"]).await;
    assert!(said.contains("--ui-registry") && said.contains("--ui-svelte-compiler"), "names both flags: {said}");
}
