//! Organization-owned course trees, served through the study activation.
mod activation;
mod caller;
mod events;
mod read;
mod store;
mod vocab;

pub use activation::StudyClient;
pub use caller::{Caller, StudyRequest};
pub use events::{Document, Entry, StudyEvent};
pub use store::StudyStore;
pub use vocab::{Kind, StudyBody, StudyId, StudyTitle};

pub const STUDY_DB_FILE: &str = "study.db";

use caller::{Access, Callers};
use futures::{stream, Stream};
use menger_notes::Seam;
use std::sync::Arc;

#[derive(Clone)]
pub struct StudyActivation {
    store: Arc<StudyStore>,
    seam: Seam,
    callers: Callers,
}

impl StudyActivation {
    pub fn new(store: Arc<StudyStore>, seam: Seam) -> Self {
        Self {
            store,
            seam,
            callers: Callers,
        }
    }

    fn answer(
        &self,
        caller: Caller,
        grant: &'static str,
        list_orgs: bool,
        operation: impl FnOnce(&StudyStore, &Access, &[String]) -> crate::store::Result<StudyEvent> + Send + 'static,
    ) -> impl Stream<Item = StudyEvent> + Send + 'static {
        let store = self.store.clone();
        let access = Access {
            caller,
            seam: self.seam.clone(),
            grant,
        };
        stream::once(async move {
            let orgs = if list_orgs {
                match access.orgs().await {
                    Ok(orgs) => orgs,
                    Err(e) => return e.into(),
                }
            } else {
                Vec::new()
            };
            match tokio::task::spawn_blocking(move || operation(&store, &access, &orgs)).await {
                Ok(answer) => answer.unwrap_or_else(Into::into),
                Err(e) => StudyEvent::Error { message: e.to_string() },
            }
        })
    }
}
