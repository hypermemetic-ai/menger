//! Project the configured WorkOS environment's registered users into the admin directory.
//! Replace the snapshot only after every page has arrived. Registration grants no role
//! but one: ACCESS-77, each registered person's own organization, admin in it (ACCESS-79), made when
//! they are first listed ([`Store::keep_registered_accounts`]) — which is not access given.
use menger_tickets_api::{
    members::MemberIdentity,
    store::{RegisteredAccount, Store},
    vocab::Principal,
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
    time::Duration,
};

#[derive(Deserialize)]
struct Page {
    data: Vec<User>,
    list_metadata: Cursor,
}
#[derive(Deserialize)]
struct Cursor {
    after: Option<String>,
}
#[derive(Deserialize)]
struct User {
    id: String,
    email: String,
    first_name: Option<String>,
    last_name: Option<String>,
    created_at: Option<String>,
}

async fn read(
    client: &reqwest::Client,
    key: &str,
) -> anyhow::Result<BTreeMap<Principal, RegisteredAccount>> {
    let mut accounts = BTreeMap::new();
    let mut cursors = HashSet::new();
    let mut after = None;
    loop {
        let mut request = client
            .get("https://api.workos.com/user_management/users")
            .bearer_auth(key)
            .query(&[("limit", "100")]);
        if let Some(cursor) = &after {
            request = request.query(&[("after", cursor)]);
        }
        let page: Page = request.send().await?.error_for_status()?.json().await?;
        for user in page.data {
            let principal = format!("oidc:workos/{}", user.id)
                .parse()
                .map_err(anyhow::Error::msg)?;
            let name = [user.first_name, user.last_name]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            accounts.insert(
                principal,
                RegisteredAccount {
                    joined_at: user.created_at,
                    identity: MemberIdentity {
                        username: (!name.trim().is_empty()).then(|| name.trim().to_owned()),
                        email: Some(user.email),
                        provider: Some("workos".into()),
                        method: None,
                    },
                },
            );
        }
        after = page.list_metadata.after;
        match &after {
            None => return Ok(accounts),
            Some(cursor) => anyhow::ensure!(
                cursors.insert(cursor.clone()),
                "registration directory repeated its cursor"
            ),
        }
    }
}

pub fn start(store: Arc<Store>, key: String) {
    tokio::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("WorkOS HTTP client");
        loop {
            match read(&client, key.trim()).await {
                Ok(accounts) => match store.keep_registered_accounts(accounts).await {
                    Ok(made) if made.is_empty() => {}
                    // The count alone: a name is an email (ACCESS-72).
                    Ok(made) => tracing::info!(
                        "ACCESS-77: {} own organization(s) made for people registered",
                        made.len()
                    ),
                    Err(error) => tracing::warn!(
                        "ACCESS-77: the registered people's own organizations could not be made: {error}"
                    ),
                },
                Err(error) => {
                    tracing::warn!("Could not refresh the WorkOS registration directory: {error}")
                }
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    });
}
