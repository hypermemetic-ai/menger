//! KEEL-48: a browser's session on a spawned throwaway, signed in for real.
//!
//! plexus-login 0.5 (KEEL-45, the review's F1) answers the shell's session
//! cookie only for a **browser** session (`Sessions::create`); an agent's
//! minted token (`auth.login`, `mgs_…`) sent as that cookie is nobody. So a
//! test that loads the shell's pages signs a browser in as a browser does:
//! through menger's dev sign-in (`POST /login/dev`, IDENTITY-35 — the one
//! `deploy/probe-auth.mjs` uses on app-test), a real OIDC password grant
//! against [`DevIdp`], a fixture issuer on loopback. Its principal is
//! `idp:<uuid>` ([`principal`]), named `--admin` (or granted) like any
//! other. Nothing of the server is opened for the tests' sake: the dev
//! sign-in is menger's own, `--env test` only.

use axum::{extract::State, routing::get, routing::post, Form, Json, Router};
use jsonrpsee::ws_client::{HeaderMap, HeaderValue, WsClient, WsClientBuilder};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde_json::{json, Value};
use std::collections::HashMap;

/// The password every dev user has at the fixture issuer (`--dev-password`).
pub const DEV_PASSWORD: &str = "keel-48-dev";

/// The fixture's signing key and its JWK (tests/login_page.rs's second pair).
const PEM: &str = "-----BEGIN PRIVATE KEY-----
MIIEvQIBADANBgkqhkiG9w0BAQEFAASCBKcwggSjAgEAAoIBAQC/iZM3Lp2jX5h6
T5hf/XtB9Vw2qSyEHXgvDMh7djnhOJnBm7g0375g+xtv1T2MuJgomsaU5WPnOUq1
8imYFlQPjstvWSU8Kw7JKYmdkMhjlyOQJFfH/Cj2BvoQE3HE67juVOKsybX0FamA
PPg4/e8RDMz5EvKVNNnfH/Eo71rqb0fX57BCxTcQscZUOmayi9XjyMq35dUeGFhT
GAbITVrfI+57TuADpXbotljeJI8E0knAgz/hzGgucl03sA19UEk+k5tHVBauNcFG
/7HH7C3DUsWDxnRMrTZ5m18DsFwkE7s+TT/r9fcZh32kt1rQ5CwWCf4uyZVOJOsM
RJLX6UaBAgMBAAECggEAMqU9AP1Zf2Z6mfTL9K3A1rr7DBUFiVWFfuNha4viWBQw
S8pSFeEHpPsg0RxQbxIsYagzVBGnre8vOxbyOp3E0mxOjH3E47j66uQJ2Fj9M6A2
Lhn+AApEBnHn0zJhBdHSj2pwmYGolAbaT+dPNzql6Rs6Y63H6P4VkfMPQGSx5ITc
6B+//A3LiZAPWbe4QDu4dN3PAykzjTEvs2O+qXSG2Bj+bv4d5zG6Lr4YQrfVNUO1
edH40uDwgt41TEwdNPH0cDwdaW3fLS7xw8Htmyy2QKK1ABxq36qoJaNIu7jaym1I
+JAIPLnCtoQFilTCDSz2B8F80nR5ZcqyjZczuwPVlQKBgQDrN6s9ov7IUlikhCY2
hjcnrzCxOKzYT7s3Jrr4kcBt7ulQgolo6c07F3rTSh2RVe5TCczU+nQ3ajIZ9+Z0
ntILTpnSp9+EIfpt+k0NzKiGOKzDq00bGIDlt0gTNvJ0vnHH40x1jQuZrepzXEJu
zfRY7z889AyP5/tWXKMyGeBV+wKBgQDQdeqxWlSzrvm61YOmfX5fz8egOfqPt47q
ebU7/c4OEJlNvX6G9mUlot74KOhPBX2XWMAKPyS7C0TEF1VIT71vUguEM5CDjW0z
FZHea/KLd8i21NVtpfYK4PkK9hjpjLh8+3dvUGTL42Gm9Z7bShzR8b/jXtqRsY/g
0kqRRKb4swKBgEUHXFDFYeImEG+PfKtprgwOZMrNqCP/GiEwU5SZKZDZmU0QUgUh
ACLEXD5ftNevETb7XEpwieStXLC0SMSWy2uYEJp6u6TKV/UojK5tDlP9k+4Eeqdm
BIXlyNgiuvq53ShdM1YYI3xhRrm+LJzaAkiLRdK8iGc/HEqW+ym74FM7AoGAavbW
gkJzi++QvMmqT9e87LTVHeYiJ3RspOvmju3guV7TCwzcy6vKotE7z+JNsZ6DnxEv
GRLlagSSOHwwinZAIcrble5PjPEYw0miG5sQTXgdSZNUIHs0EMj3gSReDBjk4Vy3
ICsETYpTJTSLWsJgn2mIqMaXKIMP7LB7CqdLdfkCgYEAmj473lfYT1iLmEocy/+C
b/5rWyUCu4XxBmLVdJcJVezQpXg3Xyr9v84jqHg8PFEpIAEqE1uykJ+i3GaSYJae
y76z91PE0xvQex21id3PvJoJo5w4FUsVWAx0HorzOILaLYohoYvLfEe9xEvlHFrd
h+pCFWMecrkGFQZJTLoU4FY=
-----END PRIVATE KEY-----";
const JWK: &str = r#"{"kty": "RSA", "use": "sig", "alg": "RS256", "kid": "idp-1", "n": "v4mTNy6do1-Yek-YX_17QfVcNqkshB14LwzIe3Y54TiZwZu4NN--YPsbb9U9jLiYKJrGlOVj5zlKtfIpmBZUD47Lb1klPCsOySmJnZDIY5cjkCRXx_wo9gb6EBNxxOu47lTirMm19BWpgDz4OP3vEQzM-RLylTTZ3x_xKO9a6m9H1-ewQsU3ELHGVDpmsovV48jKt-XVHhhYUxgGyE1a3yPue07gA6V26LZY3iSPBNJJwIM_4cxoLnJdN7ANfVBJPpObR1QWrjXBRv-xx-wtw1LFg8Z0TK02eZtfA7BcJBO7Pk0_6_X3GYd9pLda0OQsFgn-LsmVTiTrDESS1-lGgQ", "e": "AQAB"}"#;

/// A dev user's `sub` at the fixture issuer: a UUID made from its name, so
/// its principal is known before it signs in.
pub fn sub(user: &str) -> String {
    let h = user.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) & 0xffff_ffff_ffff;
    format!("d0000000-0000-4000-8000-{h:012x}")
}

/// A dev user's principal, as menger names it: `idp:<sub>`.
pub fn principal(user: &str) -> String {
    format!("idp:{}", sub(user))
}

/// A fixture OIDC issuer on loopback: discovery, JWKS, and the password
/// grant for any dev user with [`DEV_PASSWORD`].
pub struct DevIdp {
    pub iss: String,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

async fn token(State(iss): State<String>, Form(f): Form<HashMap<String, String>>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let (Some("password"), Some(user), Some(DEV_PASSWORD)) =
        (f.get("grant_type").map(String::as_str), f.get("username"), f.get("password").map(String::as_str))
    else {
        return (axum::http::StatusCode::BAD_REQUEST, Json(json!({ "error": "invalid_grant" }))).into_response();
    };
    let mut h = Header::new(Algorithm::RS256);
    h.kid = Some("idp-1".into());
    let claims = json!({ "iss": iss, "aud": f.get("audience").cloned().unwrap_or_default(), "sub": sub(user), "exp": now() + 600, "iat": now() - 5, "username": user, "nickname": user });
    let jwt = encode(&h, &claims, &EncodingKey::from_rsa_pem(PEM.as_bytes()).unwrap()).unwrap();
    Json(json!({ "access_token": jwt, "expires_in": 600 })).into_response()
}

impl DevIdp {
    /// The issuer, serving until the test's runtime ends.
    pub async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        let discovery = json!({ "issuer": base, "jwks_uri": format!("{base}/jwks.json"), "token_endpoint": format!("{base}/token") });
        let jwks = json!({ "keys": [serde_json::from_str::<Value>(JWK).unwrap()] });
        let app = Router::new()
            .route("/.well-known/openid-configuration", get(move || async move { Json(discovery) }))
            .route("/jwks.json", get(move || async move { Json(jwks) }))
            .route("/token", post(token))
            .with_state(base.clone());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        Self { iss: base }
    }

    /// The flags a throwaway takes for the dev sign-in through this issuer
    /// (`--env test` alone allows it), each of `admins` an `--admin` too.
    /// `--dev-idp-ws` is where a refused user would be registered: never
    /// dialed here, since the fixture grants every dev user.
    pub fn args(&self, admins: &[&str]) -> Vec<String> {
        let mut a: Vec<String> = [
            "--env", "test",
            "--auth-provider", &format!("idp={},plexus:menger", self.iss),
            "--dev-login", "plexus-idp",
            "--dev-password", DEV_PASSWORD,
            "--dev-idp-ws", "ws://127.0.0.1:9/",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        for user in admins {
            a.extend(["--admin".to_string(), principal(user)]);
        }
        a
    }
}

/// The shell's session cookie's name at `shell`.
pub fn cookie_name(shell: u16) -> String {
    menger::login_names().session_cookie_for(&format!("http://127.0.0.1:{shell}"))
}

/// `Cookie:` carrying browser session `id` at `shell`.
pub fn cookie(shell: u16, id: &str) -> String {
    format!("{}={id}", cookie_name(shell))
}

/// A browser signed in as dev user `user` at the shell on `shell`, as a
/// browser does it — `POST /login/dev` from the shell's own page — and the
/// session id its cookie carries.
pub async fn session(shell: u16, user: &str) -> String {
    let http = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build().unwrap();
    let origin = format!("http://127.0.0.1:{shell}");
    let r = http.post(format!("{origin}/login/dev")).header("origin", &origin).form(&[("user", user), ("next", "/")]).send().await.unwrap();
    let name = format!("{}=", cookie_name(shell));
    let set: Vec<String> = r.headers().get_all("set-cookie").iter().filter_map(|v| v.to_str().ok().map(str::to_string)).collect();
    set.iter()
        .find_map(|c| c.strip_prefix(&name).map(|v| v.split(';').next().unwrap_or("").to_string()))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| panic!("the dev sign-in as {user} set no session ({}): {set:?}", r.status()))
}

/// A socket on `ws` carrying the browser session `id` of the shell on
/// `shell`, as the app's page opens it: the browser's own principal.
pub async fn socket(ws: u16, shell: u16, id: &str) -> WsClient {
    let mut h = HeaderMap::new();
    h.insert("cookie", HeaderValue::from_str(&cookie(shell, id)).unwrap());
    h.insert("origin", HeaderValue::from_str(&format!("http://127.0.0.1:{shell}")).unwrap());
    WsClientBuilder::default().set_headers(h).build(format!("ws://127.0.0.1:{ws}")).await.expect("the browser's session opens the socket")
}
