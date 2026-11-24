//! The operator may share a single owner/name rendezvous in one organization.
use super::grant::Grant;
use anyhow::{Result, ensure};
use menger_tickets_api::Store;
use plexus_rpc::auth_core::identity::Principal;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
enum Method {
    #[serde(rename = "agent.connect")]
    Connect,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    org: String,
    owner: Principal,
    agent: String,
}

#[derive(Default)]
pub(super) struct Policy {
    owners: HashMap<String, HashMap<String, Slot>>,
}

struct Slot {
    org: String,
    delegates: HashSet<String>,
}

impl Policy {
    pub fn load(store: &Store) -> Result<Self> {
        let entries = Grant::load_file_from_env("MENGER_GRANTS", None)?;
        Self::build(entries, |scope| {
            store
                .org(scope)
                .is_some_and(|o| scope == format!("{}:", o.name.as_str()))
        })
    }

    fn build(
        entries: Vec<Grant<Principal, Method, Target>>,
        known_org: impl Fn(&str) -> bool,
    ) -> Result<Self> {
        let mut policy = Self::default();
        for (i, grant) in entries.into_iter().enumerate() {
            let n = i + 1;
            let Target { org, owner, agent } = grant.target;
            ensure!(
                known_org(&org),
                "MENGER_GRANTS grant {n}: expected an existing organization scope, got {org:?}"
            );
            ensure!(
                !agent.trim().is_empty() && !agent.contains('*'),
                "MENGER_GRANTS grant {n}: expected an exact agent name"
            );
            let slot = policy
                .owners
                .entry(owner.to_string())
                .or_default()
                .entry(agent)
                .or_insert_with(|| Slot {
                    org: org.clone(),
                    delegates: HashSet::new(),
                });
            ensure!(
                slot.org == org,
                "MENGER_GRANTS grant {n}: one owner/name slot cannot belong to two organizations"
            );
            slot.delegates.insert(grant.principal.to_string());
        }
        Ok(policy)
    }

    pub fn allows(
        &self,
        caller: &str,
        owner: &str,
        name: &str,
        holds_on: impl FnOnce(&str) -> bool,
    ) -> bool {
        match self.owners.get(owner).and_then(|names| names.get(name)) {
            None => caller == owner,
            Some(slot) => {
                (caller == owner || slot.delegates.contains(caller)) && holds_on(&slot.org)
            }
        }
    }
}
