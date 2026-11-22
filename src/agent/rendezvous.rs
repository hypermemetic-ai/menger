//! The ACP rendezvous shared by the native and Menger activation adapters.
use futures::{
    StreamExt,
    channel::oneshot,
    stream::{self, BoxStream},
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};

pub const MAX_FRAME: usize = 1024 * 1024;

pub fn validate(json: &str) -> Result<(), &'static str> {
    if json.len() > MAX_FRAME || json.contains(['\n', '\r']) {
        return Err("expected one bounded ACP line");
    }
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| "invalid ACP JSON")?;
    if v["jsonrpc"] != "2.0" {
        return Err("expected JSON-RPC 2.0");
    }
    let id = v.get("id");
    if id.is_some_and(|id| !(id.is_string() || id.is_i64() || id.is_u64())) {
        return Err("invalid ACP request ID");
    }
    let request = v.get("method").is_some_and(|m| m.is_string())
        && v.get("error").is_none()
        && v.get("result").is_none();
    let response = id.is_some()
        && v.get("method").is_none()
        && (v.get("result").is_some() ^ v.get("error").is_some());
    if !request && !response {
        return Err("invalid ACP envelope");
    }
    Ok(())
}
type Messages = BoxStream<'static, String>;
type Key = (String, String, bool);
type Table = Arc<Mutex<HashMap<Key, VecDeque<Offer>>>>;

struct Offer {
    marker: Arc<()>,
    messages: Messages,
    matched: oneshot::Sender<Messages>,
}

// Each pending call removes only its own offer on cancellation.
struct Waiting {
    table: Table,
    key: Key,
    marker: Arc<()>,
}
impl Drop for Waiting {
    fn drop(&mut self) {
        let mut table = self.table.lock().unwrap();
        if let Some(q) = table.get_mut(&self.key) {
            q.retain(|offer| !Arc::ptr_eq(&offer.marker, &self.marker));
            if q.is_empty() {
                table.remove(&self.key);
            }
        }
    }
}

#[derive(Default, Clone)]
pub struct Rendezvous {
    table: Table,
}

impl Rendezvous {
    pub fn available(&self, user: &str) -> Vec<String> {
        let entries = self.table.lock().unwrap();
        let mut names: Vec<_> = entries
            .keys()
            .filter(|(owner, _, attach)| *attach && owner == user)
            .map(|(_, name, _)| name.clone())
            .collect();
        names.sort();
        names
    }
}
impl Rendezvous {
    pub fn exchange(
        &self,
        attach: bool,
        owner: String,
        name: Option<String>,
        messages: Messages,
    ) -> BoxStream<'static, String> {
        let table = self.table.clone();
        let name = name.unwrap_or_else(|| "default".into());
        stream::once(async move {
            let key = (owner.clone(), name.clone(), attach);
            let opposite = (owner, name, !attach);
            let (tx, rx) = oneshot::channel();
            let wait = {
                let mut entries = table.lock().unwrap();
                let mut ours = messages;
                if let Some(q) = entries.get_mut(&opposite) {
                    while let Some(peer) = q.pop_front() {
                        match peer.matched.send(ours) {
                            Ok(()) => {
                                if q.is_empty() {
                                    entries.remove(&opposite);
                                }
                                return Some(peer.messages);
                            }
                            Err(back) => ours = back,
                        }
                    }
                    entries.remove(&opposite);
                }
                let marker = Arc::new(());
                entries.entry(key.clone()).or_default().push_back(Offer {
                    marker: marker.clone(),
                    messages: ours,
                    matched: tx,
                });
                Waiting {
                    table: table.clone(),
                    key,
                    marker,
                }
            };
            let peer = rx.await.ok();
            drop(wait);
            peer
        })
        .filter_map(|v| async { v })
        .flatten()
        .take_while(|v| futures::future::ready(validate(v).is_ok()))
        .boxed()
    }
}
