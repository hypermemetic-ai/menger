//! An authenticated framebuffer bridge. The worker provides an isolated browser session.
//! Only framebuffer traffic crosses the private Unix socket.
use crate::shell::Who;
use axum::{
    body::Bytes,
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use std::{path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::UnixStream,
};

#[derive(Clone)]
struct Browser {
    who: Who,
    socket: PathBuf,
    origin: String,
    viewer: Bytes,
}

pub(crate) fn routes(who: Who) -> Router {
    let embeds = Router::new()
        .route("/browser/embed/status", get(|| async { StatusCode::NO_CONTENT }))
        .route("/browser/embed", get(|| async {
            ([(header::CONTENT_TYPE, "text/html; charset=utf-8"),
              (header::REFERRER_POLICY, "no-referrer"),
              (header::CONTENT_SECURITY_POLICY, "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; frame-src https:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'")],
             include_str!("../browser/client/embed.html"))
        }))
        .route("/browser/embed.js", get(|| async {
            ([(header::CONTENT_TYPE, "text/javascript")], include_str!("../browser/client/embed.js"))
        }));
    let socket = std::env::var_os("MENGER_BROWSER_SOCKET");
    let viewer = std::env::var_os("MENGER_BROWSER_VIEWER_JS").and_then(|p| std::fs::read(p).ok());
    let origin = std::env::var("MENGER_BROWSER_ORIGIN")
        .ok()
        .and_then(|s| crate::shell::check_origin(&s).ok());
    let (Some(socket), Some(viewer), Some(origin)) = (socket, viewer, origin) else {
        return embeds.route(
            "/browser/status",
            get(|| async { StatusCode::SERVICE_UNAVAILABLE }),
        );
    };
    let browser = Browser {
        who,
        socket: socket.into(),
        origin,
        viewer: viewer.into(),
    };
    Router::new()
        .route("/browser/status", get(|| async { StatusCode::NO_CONTENT }))
        .route("/browser/view", get(|| async {
            ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CONTENT_SECURITY_POLICY,
                "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; connect-src 'self'; img-src 'self' data: blob:; frame-ancestors 'self'; base-uri 'none'")],
             include_str!("../browser/client/viewer.html"))
        }))
        .route("/browser/client.js", get(|State(b): State<Browser>| async move {
            ([(header::CONTENT_TYPE, "text/javascript")], b.viewer.clone())
        }))
        .route("/browser/connect", get(connect))
        .with_state(browser)
        .merge(embeds)
}

async fn connect(State(b): State<Browser>, headers: HeaderMap, ws: WebSocketUpgrade) -> Response {
    let Some(caller) = b.who.of(&headers) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(owner) = caller.principal() else {
        return StatusCode::FORBIDDEN.into_response();
    };
    // Browser WebSocket upgrades carry Origin. Host has already passed the shell's HostList.
    let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
    if origin != Some(b.origin.as_str()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(mut worker) = UnixStream::connect(&b.socket).await else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let mut hello = serde_json::json!({"owner": owner.to_string()})
        .to_string()
        .into_bytes();
    hello.push(b'\n');
    if worker.write_all(&hello).await.is_err() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    ws.protocols(["binary"])
        .max_message_size(1024 * 1024)
        .on_upgrade(move |ws| relay(ws, worker))
}

async fn relay(mut ws: WebSocket, mut worker: UnixStream) {
    let mut chunk = vec![0; 64 * 1024];
    loop {
        tokio::select! {
            message = ws.recv() => match message {
                Some(Ok(Message::Binary(bytes))) => {
                    if !matches!(tokio::time::timeout(Duration::from_secs(15), worker.write_all(&bytes)).await, Ok(Ok(()))) { break }
                }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => break,
            },
            count = worker.read(&mut chunk) => match count {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if !matches!(tokio::time::timeout(Duration::from_secs(15), ws.send(Message::Binary(chunk[..n].to_vec().into()))).await, Ok(Ok(()))) { break }
                }
            }
        }
    }
}
