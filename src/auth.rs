//! Who is asking: an OIDC login kept in an encrypted cookie, or a trusted proxy header, and
//! for browsers without login a random board key in a long-lived encrypted cookie.

use std::{
    collections::BTreeMap,
    convert::Infallible,
    path::PathBuf,
    sync::Mutex,
};

use anyhow::{Context, Result, anyhow};
use axum::{
    Json,
    extract::{FromRequestParts, Query, State},
    http::{HeaderMap, StatusCode, request::Parts},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Cookie, Key, PrivateCookieJar, SameSite};
use openidconnect::{
    AuthorizationCode, ClientId, ClientSecret, CsrfToken, IssuerUrl, Nonce, OAuth2TokenResponse,
    PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreGenderClaim, CoreProviderMetadata},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;

use crate::{
    config::OidcConfig,
    store::{Board, Item, new_id, now_ms},
    web::{AppState, base_url},
};

const SESSION_COOKIE: &str = "hole_s";
const FLOW_COOKIE: &str = "hole_o";
const ANON_COOKIE: &str = "hole_a";
const INCOGNITO_COOKIE: &str = "hole_i";
const SESSION_DAYS: u64 = 30;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub name: String,
}

/// The caller.
pub struct Who {
    /// Logged in and not incognito.
    pub user: Option<User>,
    /// Logged in, incognito or not.
    pub account: Option<User>,
    pub incognito: bool,
    /// This browser's own board key (cookie), used while nobody is logged in.
    pub anon: Option<String>,
}

impl Who {
    /// The board behind "me": the account's, else this browser's.
    pub fn me_board(&self) -> Option<Board> {
        match (&self.user, &self.anon) {
            (Some(u), _) => Some(Board::User(u.name.clone())),
            (None, Some(a)) => Some(Board::Anon(a.clone())),
            _ => None,
        }
    }

    /// Public tag for items put in without login (never the board key itself).
    pub fn tag(&self) -> Option<String> {
        if self.user.is_some() { None } else { self.anon.as_deref().map(anon_tag) }
    }

    /// Put in by this caller (as the account, or as this browser without login).
    pub fn owns(&self, item: &Item) -> bool {
        match &self.user {
            Some(u) => item.from.as_deref() == Some(u.name.as_str()),
            None => item.from.is_none() && item.from_anon.is_some() && item.from_anon == self.tag(),
        }
    }
}

impl FromRequestParts<AppState> for Who {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let jar = PrivateCookieJar::from_headers(&parts.headers, state.key.clone());
        let account = current_user(state, &parts.headers);
        let incognito = account.is_some() && jar.get(INCOGNITO_COOKIE).is_some();
        let anon = jar.get(ANON_COOKIE).map(|c| c.value().to_string()).filter(|v| valid_anon(v));
        Ok(Who { user: if incognito { None } else { account.clone() }, account, incognito, anon })
    }
}

fn valid_anon(v: &str) -> bool {
    v.len() == 32 && v.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn anon_tag(key: &str) -> String {
    let digest = Sha256::digest(format!("hole-anon:{key}").as_bytes());
    digest.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Gives a browser its own board key the first time it shows up.
pub fn ensure_anon(state: &AppState, headers: &HeaderMap, jar: PrivateCookieJar, who: &mut Who) -> PrivateCookieJar {
    if who.anon.is_some() {
        return jar;
    }
    let key = format!("{}{}", new_id(), new_id());
    who.anon = Some(key.clone());
    jar.add(cookie(ANON_COOKIE, key, secure(state, headers), (SESSION_DAYS * 86_400) as i64))
}

#[derive(Deserialize)]
pub struct IncognitoBody {
    on: bool,
}

/// Incognito: act as this browser without login while the login itself stays.
pub async fn incognito(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: PrivateCookieJar,
    Json(body): Json<IncognitoBody>,
) -> Response {
    if current_user(&state, &headers).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let jar = if body.on {
        jar.add(cookie(INCOGNITO_COOKIE, "1".into(), secure(&state, &headers), (SESSION_DAYS * 86_400) as i64))
    } else {
        jar.remove(Cookie::build(INCOGNITO_COOKIE).path("/"))
    };
    (jar, StatusCode::NO_CONTENT).into_response()
}

pub fn current_user(state: &AppState, headers: &HeaderMap) -> Option<User> {
    // MCP clients and scripts: an account's token
    if state.cfg.mcp {
        if let Some(token) = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
        {
            return state.tokens.user_for(token.trim()).map(|name| User { name });
        }
    }
    if let Some(header) = &state.cfg.auth_header {
        if let Some(name) = headers.get(header).and_then(|v| v.to_str().ok()).map(str::trim) {
            if valid_name(name) {
                state.users.touch(name);
                return Some(User { name: name.to_string() });
            }
        }
    }
    state.oidc.as_ref()?;
    let jar = PrivateCookieJar::from_headers(headers, state.key.clone());
    let session: Session = serde_json::from_str(jar.get(SESSION_COOKIE)?.value()).ok()?;
    (session.exp > now_ms() && valid_name(&session.u)).then(|| User { name: session.u })
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && !name.chars().any(|c| c.is_control() || c == ':')
}

#[derive(Serialize, Deserialize)]
struct Session {
    u: String,
    exp: u64,
}

/// In-flight login, kept in an encrypted cookie between the redirect and the callback.
#[derive(Serialize, Deserialize)]
struct Flow {
    state: String,
    nonce: String,
    pkce: String,
    ret: String,
}

/// Everyone who has logged in, so items can be sent to them.
pub struct Users {
    path: PathBuf,
    seen: Mutex<BTreeMap<String, u64>>,
}

impl Users {
    pub fn load(path: PathBuf) -> Users {
        let seen = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Users { path, seen: Mutex::new(seen) }
    }

    pub fn touch(&self, name: &str) {
        let now = now_ms();
        let mut seen = self.seen.lock().unwrap();
        let fresh = seen.get(name).is_none_or(|t| now - t > 3_600_000);
        if fresh {
            seen.insert(name.to_string(), now);
            if let Ok(json) = serde_json::to_vec_pretty(&*seen) {
                if let Err(e) = std::fs::write(&self.path, json) {
                    tracing::warn!(error = %e, path = %self.path.display(), "cannot save users");
                }
            }
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.seen.lock().unwrap().keys().cloned().collect()
    }

    pub fn exists(&self, name: &str) -> bool {
        self.seen.lock().unwrap().contains_key(name)
    }
}

/// One access token per account, for MCP clients. Only SHA-256 hashes are stored.
pub struct Tokens {
    path: PathBuf,
    by_hash: Mutex<BTreeMap<String, TokenInfo>>,
}

#[derive(Clone, Serialize, Deserialize)]
struct TokenInfo {
    user: String,
    created: u64,
    /// Last time a client used it.
    #[serde(default)]
    used: Option<u64>,
}

fn token_hash(token: &str) -> String {
    Sha256::digest(format!("hole-token:{token}").as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

impl Tokens {
    pub fn load(path: PathBuf) -> Tokens {
        let by_hash = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Tokens { path, by_hash: Mutex::new(by_hash) }
    }

    fn save(&self, map: &BTreeMap<String, TokenInfo>) {
        let write = serde_json::to_vec_pretty(map).map_err(std::io::Error::other).and_then(|j| std::fs::write(&self.path, j));
        if let Err(e) = write {
            tracing::warn!(error = %e, path = %self.path.display(), "cannot save tokens");
        }
    }

    pub fn user_for(&self, token: &str) -> Option<String> {
        if token.len() < 32 {
            return None;
        }
        let now = now_ms();
        let mut map = self.by_hash.lock().unwrap();
        let t = map.get_mut(&token_hash(token))?;
        let user = t.user.clone();
        // remember the last use; write it down at most once a minute, outside the lock
        let stale = t.used.is_none_or(|u| now.saturating_sub(u) > 60_000);
        t.used = Some(now);
        if stale {
            let (snapshot, path) = (map.clone(), self.path.clone());
            drop(map);
            let write = move || {
                if let Err(e) = serde_json::to_vec_pretty(&snapshot).map_err(std::io::Error::other).and_then(|j| std::fs::write(&path, j)) {
                    tracing::warn!(error = %e, path = %path.display(), "cannot save tokens");
                }
            };
            match tokio::runtime::Handle::try_current() {
                Ok(rt) => drop(rt.spawn_blocking(write)),
                Err(_) => write(),
            }
        }
        Some(user)
    }

    /// (created, last used) of this account's token.
    pub fn info(&self, user: &str) -> Option<(u64, Option<u64>)> {
        self.by_hash.lock().unwrap().values().find(|t| t.user == user).map(|t| (t.created, t.used))
    }

    pub fn issue(&self, user: &str) -> String {
        let token = format!("hole_{}{}{}", new_id(), new_id(), new_id());
        let mut map = self.by_hash.lock().unwrap();
        map.retain(|_, t| t.user != user);
        map.insert(token_hash(&token), TokenInfo { user: user.to_string(), created: now_ms(), used: None });
        self.save(&map);
        tracing::info!(user, "MCP token issued");
        token
    }

    pub fn revoke(&self, user: &str) {
        let mut map = self.by_hash.lock().unwrap();
        map.retain(|_, t| t.user != user);
        self.save(&map);
    }
}

pub struct Oidc {
    cfg: OidcConfig,
    http: openidconnect::reqwest::Client,
    metadata: OnceCell<CoreProviderMetadata>,
}

impl Oidc {
    pub fn new(cfg: OidcConfig) -> Result<Oidc> {
        let http = openidconnect::reqwest::ClientBuilder::new()
            .redirect(openidconnect::reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(15))
            .build()?;
        Ok(Oidc { cfg, http, metadata: OnceCell::new() })
    }

    /// Discovery is lazy so the app starts even while the provider is down.
    async fn metadata(&self) -> Result<CoreProviderMetadata> {
        self.metadata
            .get_or_try_init(|| async {
                let issuer = IssuerUrl::new(self.cfg.issuer.clone())?;
                CoreProviderMetadata::discover_async(issuer, &self.http)
                    .await
                    .with_context(|| format!("OIDC discovery at {}", self.cfg.issuer))
            })
            .await
            .cloned()
    }

    async fn client(
        &self,
        redirect: String,
    ) -> Result<
        CoreClient<
            openidconnect::EndpointSet,
            openidconnect::EndpointNotSet,
            openidconnect::EndpointNotSet,
            openidconnect::EndpointNotSet,
            openidconnect::EndpointMaybeSet,
            openidconnect::EndpointMaybeSet,
        >,
    > {
        Ok(CoreClient::from_provider_metadata(
            self.metadata().await?,
            ClientId::new(self.cfg.client_id.clone()),
            self.cfg.client_secret.clone().map(ClientSecret::new),
        )
        .set_redirect_uri(RedirectUrl::new(redirect)?))
    }
}

fn redirect_uri(state: &AppState, headers: &HeaderMap) -> String {
    format!("{}/auth/callback", base_url(&state.cfg, headers))
}

fn secure(state: &AppState, headers: &HeaderMap) -> bool {
    base_url(&state.cfg, headers).starts_with("https://")
}

fn cookie(name: &'static str, value: String, secure: bool, max_age_secs: i64) -> Cookie<'static> {
    Cookie::build((name, value))
        .path("/")
        .http_only(true)
        .secure(secure)
        .same_site(SameSite::Lax)
        .max_age(time::Duration::seconds(max_age_secs))
        .build()
}

/// Only local paths, so the login cannot be turned into an open redirect.
fn safe_return(ret: Option<String>) -> String {
    match ret {
        Some(r) if r.starts_with('/') && !r.starts_with("//") && !r.contains('\\') => r,
        _ => "/".into(),
    }
}

#[derive(Deserialize)]
pub struct LoginQuery {
    ret: Option<String>,
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: PrivateCookieJar,
    Query(q): Query<LoginQuery>,
) -> Response {
    let Some(oidc) = state.oidc.clone() else { return Redirect::to("/").into_response() };
    let client = match oidc.client(redirect_uri(&state, &headers)).await {
        Ok(c) => c,
        Err(e) => return auth_error(e),
    };
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let mut req = client
        .authorize_url(CoreAuthenticationFlow::AuthorizationCode, CsrfToken::new_random, Nonce::new_random)
        .set_pkce_challenge(challenge);
    for scope in &oidc.cfg.scopes {
        req = req.add_scope(Scope::new(scope.clone()));
    }
    let (url, csrf, nonce) = req.url();
    let flow = Flow {
        state: csrf.secret().clone(),
        nonce: nonce.secret().clone(),
        pkce: verifier.secret().clone(),
        ret: safe_return(q.ret),
    };
    let jar = jar.add(cookie(FLOW_COOKIE, serde_json::to_string(&flow).unwrap(), secure(&state, &headers), 600));
    (jar, Redirect::to(url.as_str())).into_response()
}

#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

pub async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: PrivateCookieJar,
    Query(q): Query<CallbackQuery>,
) -> Response {
    let Some(oidc) = state.oidc.clone() else { return Redirect::to("/").into_response() };
    if let Some(err) = q.error {
        return auth_error(anyhow!("{err}: {}", q.error_description.unwrap_or_default()));
    }
    let flow: Option<Flow> = jar.get(FLOW_COOKIE).and_then(|c| serde_json::from_str(c.value()).ok());
    let jar = jar.remove(Cookie::build(FLOW_COOKIE).path("/"));
    let (Some(flow), Some(code)) = (flow, q.code) else {
        return (jar, Redirect::to("/auth/login")).into_response();
    };
    if q.state.as_deref() != Some(flow.state.as_str()) {
        return (jar, auth_error(anyhow!("state mismatch"))).into_response();
    }
    match finish_login(&oidc, &state, &headers, code, &flow).await {
        Ok(name) => {
            state.users.touch(&name);
            tracing::info!(user = %name, "login");
            let session = Session { u: name, exp: now_ms() + SESSION_DAYS * 86_400_000 };
            let jar = jar.add(cookie(
                SESSION_COOKIE,
                serde_json::to_string(&session).unwrap(),
                secure(&state, &headers),
                (SESSION_DAYS * 86_400) as i64,
            ));
            (jar, Redirect::to(&flow.ret)).into_response()
        }
        Err(e) => (jar, auth_error(e)).into_response(),
    }
}

async fn finish_login(
    oidc: &Oidc,
    state: &AppState,
    headers: &HeaderMap,
    code: String,
    flow: &Flow,
) -> Result<String> {
    let client = oidc.client(redirect_uri(state, headers)).await?;
    let token = client
        .exchange_code(AuthorizationCode::new(code))?
        .set_pkce_verifier(PkceCodeVerifier::new(flow.pkce.clone()))
        .request_async(&oidc.http)
        .await
        .context("token exchange")?;
    let id_token = token.id_token().ok_or_else(|| anyhow!("no id_token in the response"))?;
    let claims = id_token.claims(&client.id_token_verifier(), &Nonce::new(flow.nonce.clone()))?;

    let claim = oidc.cfg.user_claim.as_str();
    if let Some(name) = pick_claim!(claims, claim) {
        return Ok(name);
    }
    // Some providers (Authelia ≥ 4.39) only put profile claims into the userinfo response.
    if let Ok(req) = client.user_info(token.access_token().clone(), Some(claims.subject().clone())) {
        match req.request_async::<openidconnect::EmptyAdditionalClaims, _, CoreGenderClaim>(&oidc.http).await {
            Ok(info) => {
                if let Some(name) = pick_claim!(&info, claim) {
                    return Ok(name);
                }
            }
            Err(e) => tracing::warn!(error = %e, "userinfo request failed"),
        }
    }
    Ok(claims.subject().to_string())
}

/// Reads the configured user claim from ID token or userinfo claims (both have the same accessors).
macro_rules! pick_claim {
    ($claims:expr, $claim:expr) => {{
        let c = $claims;
        let v = match $claim {
            "email" => c.email().map(|v| v.to_string()),
            "name" => c.name().and_then(|n| n.get(None)).map(|v| v.to_string()),
            "sub" => Some(c.subject().to_string()),
            _ => c.preferred_username().map(|v| v.to_string()),
        };
        v.filter(|n| valid_name(n))
    }};
}
use pick_claim;

pub async fn logout(jar: PrivateCookieJar) -> Response {
    let jar = jar.remove(Cookie::build(SESSION_COOKIE).path("/")).remove(Cookie::build(INCOGNITO_COOKIE).path("/"));
    (jar, Redirect::to("/")).into_response()
}

fn auth_error(e: anyhow::Error) -> Response {
    tracing::warn!(error = format!("{e:#}"), "login failed");
    crate::web::glyph_page(axum::http::StatusCode::BAD_GATEWAY, "login", &format!("{e:#}"))
}

pub fn load_key(cfg: &crate::config::Config) -> Key {
    if let Some(secret) = &cfg.secret {
        let mut master = secret.as_bytes().to_vec();
        while master.len() < 32 {
            master.extend_from_slice(secret.as_bytes());
        }
        return Key::derive_from(&master);
    }
    let path = cfg.data_dir.join("session.key");
    if let Ok(bytes) = std::fs::read(&path) {
        if let Ok(key) = Key::try_from(bytes.as_slice()) {
            return key;
        }
    }
    let key = Key::generate();
    let _ = std::fs::create_dir_all(&cfg.data_dir);
    if let Err(e) = std::fs::write(&path, key.master()) {
        tracing::warn!(error = %e, path = %path.display(), "cannot save the session key; logins end on restart");
    }
    key
}
