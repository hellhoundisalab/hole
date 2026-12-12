//! HTTP: the page, the JSON API, downloads, live updates, curl uploads and the setup page.

use std::{convert::Infallible, path::PathBuf, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, FromRef, Path, Query, Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{
        Html, IntoResponse, Redirect, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post, put},
};
use axum_extra::extract::cookie::Key;
use futures_util::{Stream, StreamExt};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use serde_json::json;
use tokio::{io::AsyncWriteExt, sync::Notify};
use tokio_stream::wrappers::{BroadcastStream, errors::BroadcastStreamRecvError};
use tower::ServiceExt;
use tower_http::{services::ServeFile, trace::TraceLayer};

use crate::{
    auth::{self, Oidc, Tokens, Users, Who},
    config::{Config, parse_duration},
    store::{Board, Gone, Item, Kind, Limits, Owner, PREVIEW_LEN, PartGuard, Store, StoreError, new_id, now_ms, valid_id},
};

const INDEX_HTML: &str = include_str!("../web/index.html");
const SETUP_HTML: &str = include_str!("../web/setup.html");
const APP_JS: &str = include_str!("../web/app.js");
const APP_CSS: &str = include_str!("../web/app.css");
const ICON_SVG: &str = include_str!("../web/icon.svg");
const ICON_192: &[u8] = include_bytes!("../web/icon-192.png");
const ICON_512: &[u8] = include_bytes!("../web/icon-512.png");
const SW_JS: &str = include_str!("../web/sw.js");

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub store: Arc<Store>,
    pub key: Key,
    pub users: Arc<Users>,
    pub oidc: Option<Arc<Oidc>>,
    pub tokens: Arc<Tokens>,
    /// Last storage check: (when, writable).
    pub health: Arc<std::sync::Mutex<Option<(u64, bool)>>>,
}

impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Key {
        state.key.clone()
    }
}

pub async fn serve(cfg: Config, storage: PathBuf) -> anyhow::Result<()> {
    let limits = Limits { total: cfg.max_total, anon: cfg.anon_quota, user: cfg.user_quota };
    let store = Store::open(&storage, limits)?;
    store.set_grace(cfg.grace * 1000);
    store.spawn_sweeper();
    std::fs::create_dir_all(&cfg.data_dir).ok();
    let state = AppState {
        key: auth::load_key(&cfg),
        users: Arc::new(Users::load(cfg.data_dir.join("users.json"))),
        tokens: Arc::new(Tokens::load(cfg.data_dir.join("tokens.json"))),
        health: Arc::new(std::sync::Mutex::new(None)),
        oidc: cfg.oidc.clone().map(Oidc::new).transpose()?.map(Arc::new),
        store,
        cfg: Arc::new(cfg),
    };
    let bind = state.cfg.bind;
    tracing::info!(
        %bind,
        public = state.cfg.public_board,
        oidc = state.oidc.is_some(),
        header_auth = state.cfg.auth_header.is_some(),
        mcp = state.cfg.mcp,
        max_size = state.cfg.max_size,
        max_ttl = state.cfg.max_ttl(),
        "hole is open"
    );
    let app = router(state);
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let server = axum::serve(listener, app).with_graceful_shutdown(shutdown_signal());
    // Live-update streams never end by themselves, so do not wait for them forever.
    tokio::select! {
        r = server => r?,
        _ = async { shutdown_signal().await; tokio::time::sleep(Duration::from_secs(2)).await } => {}
    }
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
}

pub fn router(state: AppState) -> Router {
    let mcp = state.cfg.mcp;
    let app = Router::new()
        .route("/", get(page_public).post(curl_text))
        .route("/me", get(page_me))
        .route("/healthz", get(|| async { "ok" }))
        .route("/api/state", get(api_state))
        .route("/api/items", get(api_list).post(api_upload))
        .route("/api/items/{id}", axum::routing::delete(api_delete))
        .route("/api/items/{id}/send", post(api_send))
        .route("/api/items/{id}/touch", post(api_touch))
        .route("/api/items/{id}/place", post(api_place))
        .route("/api/items/{id}/mcp", post(api_mcp_flag))
        .route("/api/items/{id}/restore", post(api_restore))
        .route("/api/hole", get(api_hole))
        .route("/api/health", get(api_health))
        .route("/api/events", get(api_events))
        .route("/api/incognito", post(auth::incognito))
        .route("/i/{id}", get(download))
        .route("/i/{id}/qr.svg", get(qr))
        .route("/assets/{file}", get(asset))
        .route("/manifest.webmanifest", get(manifest))
        .route("/sw.js", get(service_worker))
        .route("/share", post(share))
        .route("/auth/login", get(auth::login))
        .route("/auth/callback", get(auth::callback))
        .route("/auth/logout", get(auth::logout).post(auth::logout))
        .route("/{name}", put(curl_put).get(not_found));
    let app = if mcp {
        app.route("/mcp", post(crate::mcp::post).get(crate::mcp::other).delete(crate::mcp::other))
            .route("/api/token", get(api_token_get).post(api_token_new).delete(api_token_revoke))
    } else {
        app
    };
    app.fallback(not_found)
        .layer(DefaultBodyLimit::disable())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

// ---------- helpers ----------

pub fn base_url(cfg: &Config, headers: &HeaderMap) -> String {
    if let Some(url) = &cfg.public_url {
        return url.clone();
    }
    let h = |name: &str| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    let host = h("x-forwarded-host").or_else(|| h("host")).unwrap_or_else(|| "localhost".into());
    let proto = h("x-forwarded-proto").unwrap_or_else(|| "http".into());
    format!("{proto}://{host}")
}

pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// A tiny page with one big glyph, for errors and dead links.
pub fn glyph_page(status: StatusCode, glyph: &str, detail: &str) -> Response {
    let body = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{code}</title><link rel="icon" href="/assets/icon.svg"><link rel="stylesheet" href="/assets/app.css"><script>try{{const t=localStorage.getItem("hole.theme");if(t)document.documentElement.dataset.theme=t}}catch(e){{}}</script></head>
<body class="glyph-page"><main><a href="/" class="icon-btn" aria-label="home" title="home"><svg viewBox="0 0 24 24"><path d="M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z"/></svg></a><div class="code">{code}</div><div class="glyph-name">{glyph}</div><pre class="detail">{detail}</pre></main></body></html>"#,
        code = status.as_u16(),
        glyph = html_escape(glyph),
        detail = html_escape(detail),
    );
    (status, Html(body)).into_response()
}

async fn not_found() -> Response {
    glyph_page(StatusCode::NOT_FOUND, "gone", "")
}

pub(crate) struct ApiError(pub StatusCode, pub &'static str);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

pub(crate) type ApiResult<T> = Result<T, ApiError>;

pub(crate) fn resolve_board(state: &AppState, who: &Who, board: &str) -> ApiResult<Board> {
    match board {
        "me" => who.me_board().ok_or(ApiError(StatusCode::UNAUTHORIZED, "no board")),
        _ if state.cfg.public_board => Ok(Board::Public),
        _ => Err(ApiError(StatusCode::FORBIDDEN, "no public board")),
    }
}

/// Whose quota the caller's uploads and copies count against.
pub(crate) fn owner_of(who: &Who) -> Owner {
    who.user.as_ref().map(|u| Owner::User(u.name.clone())).unwrap_or(Owner::Anon)
}

/// Deleting: on the public board only whoever put it in; on a personal board its owner.
pub(crate) fn can_delete(state: &AppState, who: &Who, item: &Item) -> bool {
    match &item.board {
        Board::Public => state.cfg.public_board && who.owns(item),
        board => who.me_board().as_ref() == Some(board),
    }
}

/// The black hole shows a caller: what fell off their own board, public items that expired, and
/// public items they deleted themselves. Never anyone else's personal items, nor public items
/// their uploader deleted.
pub(crate) fn sees_fallen(state: &AppState, who: &Who, item: &Item) -> bool {
    match &item.board {
        Board::Public => state.cfg.public_board && (item.gone == Some(Gone::Expired) || who.owns(item)),
        board => who.me_board().as_ref() == Some(board),
    }
}

pub(crate) fn can_touch(state: &AppState, who: &Who, item: &Item) -> bool {
    match &item.board {
        Board::Public => state.cfg.public_board,
        board => who.me_board().as_ref() == Some(board),
    }
}

pub(crate) fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = base.chars().filter(|c| !c.is_control()).take(200).collect();
    let cleaned = cleaned.trim().trim_matches('.').to_string();
    if cleaned.is_empty() { "file".into() } else { cleaned }
}

/// Requested lifetime, capped by what this caller may use (accounts get longer ones).
pub(crate) fn ttl_secs(state: &AppState, who: &Who, ttl: Option<&str>) -> u64 {
    let max = *state.cfg.ttls_for(who.user.is_some()).last().unwrap_or(&state.cfg.max_ttl());
    ttl.and_then(|t| parse_duration(t).ok()).filter(|t| *t > 0).map(|t| t.min(max)).unwrap_or(max)
}

/// Gives quota back if the upload does not make it.
struct Reservation<'a> {
    store: &'a Store,
    owner: Owner,
    bytes: u64,
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.store.release(&self.owner, self.bytes);
    }
}

/// What an upload becomes.
pub(crate) struct NewItem {
    pub board: Board,
    pub kind: Kind,
    pub name: String,
    pub mime: String,
    pub ttl: u64,
    /// Read-once: deleted after the first download or view.
    pub once: bool,
    /// Visible to MCP clients (personal boards).
    pub mcp: bool,
    /// Optional title (for secrets: what it is, without showing it).
    pub title: Option<String>,
}

/// A title as given: one line, no control characters, at most 120 characters.
pub(crate) fn clean_title(t: Option<&str>) -> Option<String> {
    let t: String = t?.chars().filter(|c| !c.is_control()).take(120).collect();
    let t = t.trim();
    (!t.is_empty()).then(|| t.to_string())
}

/// Streams an upload to disk and turns it into an item.
pub(crate) async fn receive<S, E>(
    state: &AppState,
    new: NewItem,
    who: &Who,
    headers: &HeaderMap,
    mut stream: S,
) -> ApiResult<Item>
where
    S: Stream<Item = Result<axum::body::Bytes, E>> + Unpin,
{
    let NewItem { board, kind, name, mime, ttl, once, mcp, title } = new;
    let max = state.cfg.max_size;
    let declared =
        headers.get(header::CONTENT_LENGTH).and_then(|v| v.to_str().ok()).and_then(|v| v.parse::<u64>().ok());
    if declared.is_some_and(|n| n > max) {
        return Err(ApiError(StatusCode::PAYLOAD_TOO_LARGE, "too big"));
    }
    let store = &*state.store;
    let owner = owner_of(who);
    let initial = declared.unwrap_or(0);
    if !store.reserve(&owner, initial) {
        return Err(ApiError(StatusCode::INSUFFICIENT_STORAGE, "full"));
    }
    let mut reservation = Reservation { store, owner: owner.clone(), bytes: initial };

    let id = new_id();
    let mut guard = PartGuard { path: store.part_path(&id), armed: true };
    let file = tokio::fs::File::create(&guard.path).await.map_err(|e| {
        tracing::error!(error = %e, path = %guard.path.display(), "cannot create upload file");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage")
    })?;
    let mut out = tokio::io::BufWriter::with_capacity(1 << 18, file);
    let mut size: u64 = 0;
    let mut head: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| ApiError(StatusCode::BAD_REQUEST, "interrupted"))?;
        size += chunk.len() as u64;
        if size > max {
            return Err(ApiError(StatusCode::PAYLOAD_TOO_LARGE, "too big"));
        }
        if size > reservation.bytes {
            // claim quota in 8 MB steps; near the limit, just what is needed
            let needed = size - reservation.bytes;
            let extra = if store.reserve(&owner, needed.max(8 << 20)) {
                needed.max(8 << 20)
            } else if store.reserve(&owner, needed) {
                needed
            } else {
                return Err(ApiError(StatusCode::INSUFFICIENT_STORAGE, "full"));
            };
            reservation.bytes += extra;
        }
        if kind == Kind::Text && head.len() < PREVIEW_LEN {
            let take = (PREVIEW_LEN - head.len()).min(chunk.len());
            head.extend_from_slice(&chunk[..take]);
        }
        out.write_all(&chunk).await.map_err(|e| {
            tracing::error!(error = %e, "write failed");
            ApiError(StatusCode::INSUFFICIENT_STORAGE, "storage")
        })?;
    }
    out.flush().await.map_err(|_| ApiError(StatusCode::INSUFFICIENT_STORAGE, "storage"))?;
    drop(out);
    if size == 0 {
        return Err(ApiError(StatusCode::BAD_REQUEST, "empty"));
    }

    // a read-once item keeps no preview, so lists never show it
    let text = (kind == Kind::Text && !once).then(|| match std::str::from_utf8(&head) {
        Ok(s) => s.to_string(),
        // cut in the middle of a character by the preview limit
        Err(e) if e.error_len().is_none() => String::from_utf8_lossy(&head[..e.valid_up_to()]).into_owned(),
        Err(_) => String::from_utf8_lossy(&head).into_owned(),
    });
    let now = now_ms();
    let item = Item {
        id,
        board,
        kind,
        name,
        mime,
        size,
        created: now,
        expires: now + ttl * 1000,
        from: who.user.as_ref().map(|u| u.name.clone()),
        from_anon: who.tag(),
        text,
        title,
        ttl,
        once,
        mcp,
        gone: None,
        gone_at: 0,
        payer: None,
        pos: 0.0,
    };
    let reserved = std::mem::take(&mut reservation.bytes);
    let item = match store.commit(item, reserved).await {
        Ok(item) => item,
        Err(e) => {
            store.release(&owner, reserved);
            tracing::error!(error = %e, "commit failed");
            return Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"));
        }
    };
    guard.armed = false;
    tracing::info!(id = %item.id, board = %item.board, size, kind = ?item.kind, "stored");
    Ok(item)
}

pub(crate) fn file_mime_for(name: &str) -> String {
    mime_guess::from_path(name).first_or_octet_stream().to_string()
}

fn file_mime(name: &str, headers: &HeaderMap) -> String {
    let declared = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .filter(|m| !m.is_empty() && !m.starts_with("application/x-www-form-urlencoded"));
    match declared {
        Some(m) if m != "application/octet-stream" => m.to_string(),
        _ => file_mime_for(name),
    }
}

// ---------- pages ----------

fn index(state: &AppState) -> Response {
    let html = INDEX_HTML.replace("{{NAME}}", &html_escape(&state.cfg.name));
    (
        [(header::CACHE_CONTROL, "no-cache"), (header::X_CONTENT_TYPE_OPTIONS, "nosniff")],
        Html(html),
    )
        .into_response()
}

async fn page_public(State(state): State<AppState>) -> Response {
    if !state.cfg.public_board {
        return Redirect::to("/me").into_response();
    }
    index(&state)
}

/// Everyone has a personal board: the account's, or this browser's own.
async fn page_me(State(state): State<AppState>) -> Response {
    index(&state)
}

async fn asset(Path(file): Path<String>) -> Response {
    let (body, mime) = match file.as_str() {
        "app.js" => (APP_JS, "text/javascript; charset=utf-8"),
        "app.css" => (APP_CSS, "text/css; charset=utf-8"),
        "icon.svg" => (ICON_SVG, "image/svg+xml"),
        "icon-192.png" => return ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "max-age=86400")], ICON_192).into_response(),
        "icon-512.png" => return ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "max-age=86400")], ICON_512).into_response(),
        _ => return not_found().await,
    };
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, "no-cache")], body).into_response()
}

// ---------- installable app ----------

/// Web app manifest: installable from the browser, and a share target (Android: Share -> hole).
async fn manifest(State(state): State<AppState>) -> Response {
    let body = json!({
        "name": state.cfg.name,
        "short_name": state.cfg.name,
        "start_url": "/me",
        "scope": "/",
        "display": "standalone",
        "background_color": "#131318",
        "theme_color": "#131318",
        "icons": [
            { "src": "/assets/icon-192.png", "sizes": "192x192", "type": "image/png", "purpose": "any" },
            { "src": "/assets/icon-512.png", "sizes": "512x512", "type": "image/png", "purpose": "any" },
            { "src": "/assets/icon.svg", "sizes": "any", "type": "image/svg+xml" }
        ],
        "share_target": {
            "action": "/share",
            "method": "POST",
            "enctype": "multipart/form-data",
            "params": { "title": "title", "text": "text", "url": "url", "files": [{ "name": "files", "accept": ["*/*"] }] }
        }
    });
    ([(header::CONTENT_TYPE, "application/manifest+json"), (header::CACHE_CONTROL, "no-cache")], body.to_string()).into_response()
}

async fn service_worker() -> Response {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")],
        SW_JS,
    )
        .into_response()
}

/// Share target, for when the service worker is not running yet: shared files and text land on
/// the sharer's personal board. Never on the public one, so nothing private leaks there.
async fn share(State(state): State<AppState>, who: Who, mut form: axum::extract::Multipart) -> Response {
    let Some(board) = who.me_board() else {
        return glyph_page(StatusCode::UNAUTHORIZED, "open hole once", "Then share again.");
    };
    let ttl = ttl_secs(&state, &who, None).min(300);
    let mut texts: Vec<String> = Vec::new();
    while let Ok(Some(field)) = form.next_field().await {
        if let Some(file_name) = field.file_name().map(clean_name) {
            let mime = field.content_type().map(String::from).unwrap_or_else(|| file_mime_for(&file_name));
            let new = NewItem { board: board.clone(), kind: Kind::File, name: file_name, mime, ttl, once: false, mcp: false, title: None };
            let mut stream = Box::pin(field);
            if let Err(e) = receive(&state, new, &who, &HeaderMap::new(), &mut stream).await {
                return glyph_page(e.0, e.1, "");
            }
        } else if let Ok(t) = field.text().await {
            if !t.trim().is_empty() {
                texts.push(t);
            }
        }
    }
    if !texts.is_empty() {
        let new = NewItem {
            board: board.clone(),
            kind: Kind::Text,
            name: "text".into(),
            mime: "text/plain; charset=utf-8".into(),
            ttl,
            once: false,
            mcp: false,
            title: None,
        };
        let body = futures_util::stream::iter([Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(texts.join("\n")))]);
        if let Err(e) = receive(&state, new, &who, &HeaderMap::new(), body).await {
            return glyph_page(e.0, e.1, "");
        }
    }
    Redirect::to("/me").into_response()
}

// ---------- API ----------

async fn api_state(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: axum_extra::extract::cookie::PrivateCookieJar,
    mut who: Who,
) -> Response {
    let jar = auth::ensure_anon(&state, &headers, jar, &mut who);
    let user = who.user.clone();
    let auth = if state.oidc.is_some() {
        Some("oidc")
    } else if state.cfg.auth_header.is_some() {
        Some("header")
    } else {
        None
    };
    let users: Vec<String> = match &user {
        Some(u) => state.users.names().into_iter().filter(|n| n != &u.name).collect(),
        None => vec![],
    };
    let body = Json(json!({
        "name": state.cfg.name,
        "me": user.as_ref().map(|u| u.name.clone()),
        "tag": who.tag(),
        "account": who.account.as_ref().map(|u| u.name.clone()),
        "incognito": who.incognito,
        "auth": auth,
        "public": state.cfg.public_board,
        "mcp": state.cfg.mcp,
        "users": users,
        "ttls": state.cfg.ttls_for(user.is_some()),
        "max_size": state.cfg.max_size,
        "now": now_ms(),
    }));
    (jar, body).into_response()
}

#[derive(Deserialize)]
struct BoardQuery {
    board: Option<String>,
}

async fn api_list(
    State(state): State<AppState>,
    who: Who,
    Query(q): Query<BoardQuery>,
) -> ApiResult<Response> {
    let board = resolve_board(&state, &who, q.board.as_deref().unwrap_or("public"))?;
    let items = state.store.list(&board);
    Ok(Json(json!({ "now": now_ms(), "items": items })).into_response())
}

#[derive(Deserialize)]
struct UploadQuery {
    board: Option<String>,
    kind: Option<String>,
    name: Option<String>,
    ttl: Option<String>,
    once: Option<String>,
    title: Option<String>,
}

fn flag(v: &Option<String>) -> bool {
    v.as_deref().is_some_and(|v| v != "0" && v != "false")
}

async fn api_upload(
    State(state): State<AppState>,
    who: Who,
    Query(q): Query<UploadQuery>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult<Json<Item>> {
    let board = resolve_board(&state, &who, q.board.as_deref().unwrap_or("public"))?;
    let kind = if q.kind.as_deref() == Some("text") { Kind::Text } else { Kind::File };
    let (name, mime) = match kind {
        Kind::Text => ("text".to_string(), "text/plain; charset=utf-8".to_string()),
        Kind::File => {
            let name = clean_name(q.name.as_deref().unwrap_or(""));
            let mime = file_mime(&name, &headers);
            (name, mime)
        }
    };
    let ttl = ttl_secs(&state, &who, q.ttl.as_deref());
    let new = NewItem { board, kind, name, mime, ttl, once: flag(&q.once), mcp: false, title: clean_title(q.title.as_deref()) };
    receive(&state, new, &who, &headers, body.into_data_stream()).await.map(Json)
}

#[derive(Deserialize)]
struct DeleteQuery {
    purge: Option<String>,
}

/// Into the black hole; with `purge`, gone at once (also for what is already in the hole).
async fn api_delete(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
    Query(q): Query<DeleteQuery>,
) -> ApiResult<StatusCode> {
    let purge = flag(&q.purge);
    let item = if purge { state.store.get_any(&id) } else { state.store.get(&id) };
    let item = item.ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if !can_delete(&state, &who, &item) {
        return Err(ApiError(StatusCode::FORBIDDEN, "not yours"));
    }
    if purge {
        state.store.remove(&id).await;
    } else {
        state.store.discard(&id, Gone::Deleted).await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// What is in the caller's black hole (restorable for a few seconds).
async fn api_hole(State(state): State<AppState>, who: Who) -> Json<serde_json::Value> {
    let items: Vec<Item> = state.store.fallen().into_iter().filter(|i| sees_fallen(&state, &who, i)).collect();
    Json(json!({ "now": now_ms(), "grace": state.store.grace(), "items": items }))
}

async fn api_restore(State(state): State<AppState>, who: Who, Path(id): Path<String>) -> ApiResult<Json<Item>> {
    let item = state.store.get_any(&id).filter(|i| i.gone.is_some()).ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if !sees_fallen(&state, &who, &item) {
        return Err(ApiError(StatusCode::NOT_FOUND, "gone"));
    }
    match state.store.restore(&id).await {
        Ok(Some(item)) => Ok(Json(item)),
        Ok(None) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
        Err(e) => {
            tracing::error!(error = %e, "restore failed");
            Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
        }
    }
}

#[derive(Deserialize)]
pub(crate) struct SendBody {
    pub to: String,
    pub mode: Option<String>,
    /// Where to put it on the target board: the items just above and below.
    pub above: Option<String>,
    pub below: Option<String>,
}

#[derive(Deserialize)]
struct PlaceBody {
    above: Option<String>,
    below: Option<String>,
}

/// Reorders an item within its board.
async fn api_place(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
    Json(body): Json<PlaceBody>,
) -> ApiResult<Json<Item>> {
    let item = state.store.get(&id).ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if !can_touch(&state, &who, &item) {
        return Err(ApiError(StatusCode::FORBIDDEN, "not yours"));
    }
    match state.store.place(&id, body.above.as_deref(), body.below.as_deref()).await {
        Ok(Some(item)) => Ok(Json(item)),
        Ok(None) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
        Err(e) => {
            tracing::error!(error = %e, "reorder failed");
            Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
        }
    }
}

/// After a move or copy: the requested place on the target board, if any.
async fn placed(state: &AppState, item: Item, body: &SendBody) -> Item {
    if body.above.is_none() && body.below.is_none() {
        return item;
    }
    match state.store.place(&item.id, body.above.as_deref(), body.below.as_deref()).await {
        Ok(Some(placed)) => placed,
        _ => item,
    }
}

/// `mode`: `move` (own items only), `copy`, or `auto` (own items move, others' are copied so
/// they stay where they were). Without login only the two boards of this browser are targets.
async fn api_send(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
    Json(body): Json<SendBody>,
) -> ApiResult<Response> {
    let (item, copied) = send_item(&state, &who, &id, &body).await?;
    Ok(Json(json!({ "item": item, "copied": copied })).into_response())
}

/// Moves or copies an item (see `api_send`); returns the item where it landed and whether it was copied.
pub(crate) async fn send_item(state: &AppState, who: &Who, id: &str, body: &SendBody) -> ApiResult<(Item, bool)> {
    let item = state.store.get(id).ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if !can_touch(state, who, &item) {
        return Err(ApiError(StatusCode::FORBIDDEN, "not yours"));
    }
    let to = match body.to.as_str() {
        "public" => resolve_board(state, who, "public")?,
        "me" => resolve_board(state, who, "me")?,
        name => match &who.user {
            Some(me) if name == me.name || state.users.exists(name) => Board::User(name.to_string()),
            Some(_) => return Err(ApiError(StatusCode::NOT_FOUND, "no such user")),
            None => return Err(ApiError(StatusCode::UNAUTHORIZED, "login")),
        },
    };
    if to == item.board {
        return Ok((item, false));
    }
    let own = who.owns(&item);
    let copy = match body.mode.as_deref().unwrap_or("auto") {
        "move" if !own => return Err(ApiError(StatusCode::FORBIDDEN, "not yours")),
        "move" => false,
        "copy" => true,
        _ => !own,
    };
    if !copy {
        return match state.store.move_to(id, to).await {
            Ok(Some(item)) => Ok((placed(state, item, body).await, false)),
            Ok(None) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
            Err(e) => {
                tracing::error!(error = %e, "move failed");
                Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
            }
        };
    }
    match state.store.copy_to(id, to, owner_of(who), own).await {
        Ok(item) => Ok((placed(state, item, body).await, true)),
        Err(StoreError::Gone) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
        Err(StoreError::Full) => Err(ApiError(StatusCode::INSUFFICIENT_STORAGE, "full")),
        Err(StoreError::Io(e)) => {
            tracing::error!(error = %e, "copy failed");
            Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
        }
    }
}

#[derive(Deserialize)]
struct FlagBody {
    on: bool,
}

/// Shows or hides an item on the caller's own board from MCP clients.
async fn api_mcp_flag(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
    Json(body): Json<FlagBody>,
) -> ApiResult<Json<Item>> {
    let item = state.store.get(&id).ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if item.board == Board::Public || !can_delete(&state, &who, &item) {
        return Err(ApiError(StatusCode::FORBIDDEN, "not yours"));
    }
    match state.store.set_mcp(&id, body.on).await {
        Ok(Some(item)) => Ok(Json(item)),
        Ok(None) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
        Err(e) => {
            tracing::error!(error = %e, "mcp flag failed");
            Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
        }
    }
}

/// Footer indicators: can the server write to its storage folder (checked at most every 15 s),
/// MCP on/off and this caller's token, the caller's quota, the version.
async fn api_health(State(state): State<AppState>, who: Who) -> Json<serde_json::Value> {
    let storage = state.storage_ok().await;
    let owner = owner_of(&who);
    let quota = if who.user.is_some() { state.cfg.user_quota } else { state.cfg.anon_quota };
    let token = who.user.as_ref().and_then(|u| state.tokens.info(&u.name));
    Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "storage": storage,
        "mcp": state.cfg.mcp,
        "token": token.map(|(created, used)| json!({ "created": created, "used": used })),
        "used": state.store.usage_of(&owner),
        "quota": quota,
        "shared": who.user.is_none(),
    }))
}

impl AppState {
    /// Writes and removes a probe file in the storage folder; the answer is cached for 15 s.
    pub async fn storage_ok(&self) -> bool {
        {
            let last = self.health.lock().unwrap();
            if let Some((at, ok)) = *last {
                if now_ms().saturating_sub(at) < 15_000 {
                    return ok;
                }
            }
        }
        let probe = self.store.dir().join(format!(".hole-probe-{}", new_id()));
        let ok = tokio::fs::write(&probe, b"ok").await.is_ok() && tokio::fs::remove_file(&probe).await.is_ok();
        if !ok {
            tracing::warn!(dir = %self.store.dir().display(), "storage is not writable");
        }
        *self.health.lock().unwrap() = Some((now_ms(), ok));
        ok
    }
}

// ---------- MCP tokens (one per account) ----------

async fn api_token_get(State(state): State<AppState>, who: Who) -> ApiResult<Json<serde_json::Value>> {
    let user = who.user.ok_or(ApiError(StatusCode::UNAUTHORIZED, "login"))?;
    let info = state.tokens.info(&user.name);
    Ok(Json(json!({ "created": info.map(|i| i.0), "used": info.and_then(|i| i.1) })))
}

/// A new token for this account (replaces the old one). Shown once; only a hash is kept.
async fn api_token_new(State(state): State<AppState>, who: Who) -> ApiResult<Json<serde_json::Value>> {
    let user = who.user.ok_or(ApiError(StatusCode::UNAUTHORIZED, "login"))?;
    Ok(Json(json!({ "token": state.tokens.issue(&user.name) })))
}

async fn api_token_revoke(State(state): State<AppState>, who: Who) -> ApiResult<StatusCode> {
    let user = who.user.ok_or(ApiError(StatusCode::UNAUTHORIZED, "login"))?;
    state.tokens.revoke(&user.name);
    Ok(StatusCode::NO_CONTENT)
}

/// Clicking the countdown: start it again from the item's full lifetime.
async fn api_touch(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
) -> ApiResult<Json<Item>> {
    let item = state.store.get(&id).ok_or(ApiError(StatusCode::NOT_FOUND, "gone"))?;
    if !can_touch(&state, &who, &item) {
        return Err(ApiError(StatusCode::FORBIDDEN, "not yours"));
    }
    match state.store.touch(&id).await {
        Ok(Some(item)) => Ok(Json(item)),
        Ok(None) => Err(ApiError(StatusCode::NOT_FOUND, "gone")),
        Err(e) => {
            tracing::error!(error = %e, "timer reset failed");
            Err(ApiError(StatusCode::INTERNAL_SERVER_ERROR, "storage"))
        }
    }
}

#[derive(Deserialize)]
struct EventsQuery {
    /// Comma-separated: `public`, `me`.
    boards: Option<String>,
    board: Option<String>,
}

/// One stream for every board the page shows; each event names the board that changed.
async fn api_events(
    State(state): State<AppState>,
    who: Who,
    Query(q): Query<EventsQuery>,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    let wanted = q.boards.or(q.board).unwrap_or_else(|| "public".into());
    let mut boards: Vec<(Board, &'static str)> = Vec::new();
    for key in wanted.split(',').map(str::trim) {
        let name = if key == "me" { "me" } else { "public" };
        boards.push((resolve_board(&state, &who, name)?, name));
    }
    let changes = BroadcastStream::new(state.store.subscribe()).filter_map(move |msg| {
        let hit: Vec<&'static str> = match msg {
            Ok(b) => boards.iter().filter(|(x, _)| *x == b).map(|(_, n)| *n).collect(),
            Err(BroadcastStreamRecvError::Lagged(_)) => boards.iter().map(|(_, n)| *n).collect(),
        };
        async move { (!hit.is_empty()).then(|| Ok(Event::default().event("change").data(hit.join(",")))) }
    });
    let hello = futures_util::stream::once(async { Ok(Event::default().event("hello").data("1")) });
    Ok(Sse::new(hello.chain(changes)).keep_alive(KeepAlive::new().interval(Duration::from_secs(20))))
}

// ---------- downloads ----------

#[derive(Deserialize)]
struct DownloadQuery {
    raw: Option<String>,
}

fn inline_ok(mime: &str) -> bool {
    let m = mime.split(';').next().unwrap_or("").trim();
    (m.starts_with("image/") && m != "image/svg+xml")
        || m.starts_with("video/")
        || m.starts_with("audio/")
        || m == "text/plain"
}

fn content_disposition(kind: &str, name: &str) -> HeaderValue {
    let ascii: String =
        name.chars().map(|c| if c.is_ascii_graphic() && c != '"' && c != '\\' || c == ' ' { c } else { '_' }).collect();
    let encoded = utf8_percent_encode(name, NON_ALPHANUMERIC);
    HeaderValue::from_str(&format!("{kind}; filename=\"{ascii}\"; filename*=UTF-8''{encoded}"))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"))
}

async fn download(
    State(state): State<AppState>,
    who: Who,
    Path(id): Path<String>,
    Query(q): Query<DownloadQuery>,
    req: Request,
) -> Response {
    let Some(item) = valid_id(&id).then(|| state.store.get_any(&id)).flatten() else {
        return glyph_page(StatusCode::NOT_FOUND, "gone", "");
    };
    let wants_html = req
        .headers()
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|a| a.contains("text/html"));
    // a secret is used up by its first read, except the uploader's own (they may check it)
    let burns = item.once && !who.owns(&item);
    let get = req.method() == axum::http::Method::GET;
    if burns && get && req.headers().contains_key(header::RANGE) {
        return (StatusCode::RANGE_NOT_SATISFIABLE, [(header::CACHE_CONTROL, "no-store")]).into_response();
    }
    // Large secrets have no stored preview: serve the file instead of burning an empty page.
    if item.kind == Kind::Text && q.raw.is_none() && wants_html && (!item.once || item.size <= SHOW_MAX) {
        if !get {
            return ([(header::CONTENT_TYPE, "text/html; charset=utf-8"), (header::CACHE_CONTROL, "no-store")], ()).into_response();
        }
        let page = text_page(&state, &item).await;
        if burns && page.status() == StatusCode::OK && state.store.remove(&item.id).await.is_none() {
            return glyph_page(StatusCode::NOT_FOUND, "gone", "");
        }
        return page;
    }

    let mime = item.mime.parse::<mime_guess::mime::Mime>().unwrap_or(mime_guess::mime::APPLICATION_OCTET_STREAM);
    let name = match item.kind {
        Kind::Text => format!("hole-{}.txt", item.id),
        Kind::File => item.name.clone(),
    };
    let disposition = if q.raw.is_some() && inline_ok(&item.mime) { "inline" } else { "attachment" };
    let left = item.expires.saturating_sub(now_ms()) / 1000;

    let mut res = match ServeFile::new_with_mime(state.store.blob_path(&item.id), &mime).oneshot(req).await {
        Ok(r) => r.map(Body::new),
        Err(_) => return glyph_page(StatusCode::NOT_FOUND, "gone", ""),
    };
    if res.status() == StatusCode::NOT_FOUND {
        return glyph_page(StatusCode::NOT_FOUND, "gone", "");
    }
    // Only the request that removes the index entry may return its open file.
    if burns && get && res.status() == StatusCode::OK && state.store.remove(&item.id).await.is_none() {
        return glyph_page(StatusCode::NOT_FOUND, "gone", "");
    }
    let h = res.headers_mut();
    h.insert(header::CONTENT_DISPOSITION, content_disposition(disposition, &name));
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("sandbox; default-src 'none'; img-src 'self'; media-src 'self'; style-src 'unsafe-inline'"));
    let cache = if item.once { "no-store".to_string() } else { format!("private, max-age={left}") };
    h.insert(header::CACHE_CONTROL, HeaderValue::from_str(&cache).unwrap());
    res
}

const LOCK: &str = "M18 8h-1V6c0-2.76-2.24-5-5-5S7 3.24 7 6v2H6c-1.1 0-2 .9-2 2v10c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V10c0-1.1-.9-2-2-2zm-6 9c-1.1 0-2-.9-2-2s.9-2 2-2 2 .9 2 2-.9 2-2 2zm3.1-9H8.9V6c0-1.71 1.39-3.1 3.1-3.1 1.71 0 3.1 1.39 3.1 3.1v2z";

const SHOW_MAX: u64 = 1 << 20;

async fn text_page(state: &AppState, item: &Item) -> Response {
    let full = if item.size <= SHOW_MAX {
        tokio::fs::read(state.store.blob_path(&item.id)).await.ok().map(|b| String::from_utf8_lossy(&b).into_owned())
    } else {
        None
    };
    if item.once && full.is_none() {
        return glyph_page(StatusCode::NOT_FOUND, "gone", "");
    }
    let truncated = full.is_none();
    let text = full.or_else(|| item.text.clone()).unwrap_or_default();
    let body = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{name}</title><link rel="icon" href="/assets/icon.svg"><link rel="stylesheet" href="/assets/app.css"><script>try{{const t=localStorage.getItem("hole.theme");if(t)document.documentElement.dataset.theme=t}}catch(e){{}}</script></head>
<body class="text-page" data-expires="{expires}" data-now="{now}"><header class="bar"><a href="/" class="icon-btn" aria-label="home" title="home"><svg viewBox="0 0 24 24"><path d="M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z"/></svg></a><span class="spacer"></span><span class="ring" id="ring"></span>
<button class="icon-btn" id="copy" title="copy" aria-label="copy"><svg viewBox="0 0 24 24"><path d="M16 1H4c-1.1 0-2 .9-2 2v14h2V3h12V1zm3 4H8c-1.1 0-2 .9-2 2v14c0 1.1.9 2 2 2h11c1.1 0 2-.9 2-2V7c0-1.1-.9-2-2-2zm0 16H8V7h11v14z"/></svg></button>
{download}</header>
<main>{heading}<pre id="text" class="text-full{masked}" {reveal}>{text}</pre>{more}</main><div id="snack" class="snack"></div><script src="/assets/app.js"></script></body></html>"#,
        name = html_escape(&state.cfg.name),
        expires = item.expires,
        now = now_ms(),
        text = html_escape(&text),
        more = if truncated { "<p class=\"more\">…</p>" } else { "" },
        // a secret: masked until tapped (or h); no download link, the read already used it up
        download = if item.once {
            String::new()
        } else {
            format!(r#"<a class="icon-btn" href="/i/{}?raw=1" download title="download" aria-label="download"><svg viewBox="0 0 24 24"><path d="M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z"/></svg></a>"#, item.id)
        },
        heading = if item.once {
            format!(r#"<h1 class="secret-title"><svg viewBox="0 0 24 24"><path d="{LOCK}"/></svg>{}</h1>"#, html_escape(item.title.as_deref().unwrap_or("")))
        } else {
            String::new()
        },
        masked = if item.once { " masked" } else { "" },
        reveal = if item.once { r#"data-reveal title="tap or h to show""# } else { "" },
    );
    ([(header::CACHE_CONTROL, "no-store")], Html(body)).into_response()
}

async fn qr(State(state): State<AppState>, Path(id): Path<String>, headers: HeaderMap) -> Response {
    if !valid_id(&id) || state.store.get(&id).is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let url = format!("{}/i/{}", base_url(&state.cfg, &headers), id);
    let Ok(code) = qrcode::QrCode::with_error_correction_level(url.as_bytes(), qrcode::EcLevel::M) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let svg = code
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(256, 256)
        .dark_color(qrcode::render::svg::Color("#000000"))
        .light_color(qrcode::render::svg::Color("#ffffff"))
        .quiet_zone(true)
        .build();
    ([(header::CONTENT_TYPE, "image/svg+xml"), (header::CACHE_CONTROL, "private, max-age=300")], svg).into_response()
}

// ---------- curl ----------

#[derive(Deserialize)]
struct CurlQuery {
    ttl: Option<String>,
    once: Option<String>,
    title: Option<String>,
}

fn curl_reply(state: &AppState, headers: &HeaderMap, item: &Item) -> Response {
    let url = format!("{}/i/{}\n", base_url(&state.cfg, headers), item.id);
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], url).into_response()
}

/// `curl -T file https://hole/` → URL of the new item on the public board.
async fn curl_put(
    State(state): State<AppState>,
    who: Who,
    Path(name): Path<String>,
    Query(q): Query<CurlQuery>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult<Response> {
    let board = resolve_board(&state, &who, "public")?;
    let name = clean_name(&name);
    let mime = file_mime(&name, &headers);
    let ttl = ttl_secs(&state, &who, q.ttl.as_deref());
    let new = NewItem { board, kind: Kind::File, name, mime, ttl, once: flag(&q.once), mcp: false, title: clean_title(q.title.as_deref()) };
    let item = receive(&state, new, &who, &headers, body.into_data_stream()).await?;
    Ok(curl_reply(&state, &headers, &item))
}

/// `echo hi | curl --data-binary @- https://hole/` → text item.
async fn curl_text(
    State(state): State<AppState>,
    who: Who,
    Query(q): Query<CurlQuery>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult<Response> {
    let board = resolve_board(&state, &who, "public")?;
    let ttl = ttl_secs(&state, &who, q.ttl.as_deref());
    let new = NewItem {
        board,
        kind: Kind::Text,
        name: "text".into(),
        mime: "text/plain; charset=utf-8".into(),
        ttl,
        once: flag(&q.once),
        mcp: false,
        title: clean_title(q.title.as_deref()),
    };
    let item = receive(&state, new, &who, &headers, body.into_data_stream()).await?;
    Ok(curl_reply(&state, &headers, &item))
}

// ---------- first-run setup ----------

#[derive(Clone)]
struct SetupState {
    cfg: Arc<Config>,
    done: Arc<Notify>,
}

/// Serves only the setup page until a storage folder is chosen, then returns.
pub async fn serve_setup(cfg: Config) -> anyhow::Result<()> {
    let done = Arc::new(Notify::new());
    let bind = cfg.bind;
    tracing::warn!(%bind, config = %cfg.config_file.display(), "no storage set: open the page to choose one (or set HOLE_STORAGE)");
    let state = SetupState { cfg: Arc::new(cfg), done: done.clone() };
    let app = Router::new()
        .route("/api/setup", get(setup_info).post(setup_save))
        .route("/assets/{file}", get(asset))
        .route("/healthz", get(|| async { "setup" }))
        .fallback(|| async { ([(header::CACHE_CONTROL, "no-cache")], Html(SETUP_HTML)) })
        .with_state(state);
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let wait = done.clone();
    tokio::select! {
        r = axum::serve(listener, app).with_graceful_shutdown(async move { wait.notified().await }) => r?,
        _ = shutdown_signal() => std::process::exit(0),
    }
    Ok(())
}

fn suggestions() -> Vec<String> {
    let mut out = Vec::new();
    if std::path::Path::new("/data").is_dir() {
        out.push("/data".to_string());
    }
    // no real home inside a container: skip the bogus /.local/share
    if let (Some(d), Some(home)) = (dirs::data_local_dir(), dirs::home_dir()) {
        if home.parent().is_some() {
            out.push(d.join("hole").to_string_lossy().into_owned());
        }
    }
    out.push(std::env::temp_dir().join("hole").to_string_lossy().into_owned());
    out
}

async fn setup_info(State(state): State<SetupState>) -> Json<serde_json::Value> {
    Json(json!({
        "suggest": suggestions(),
        "config": state.cfg.config_file.to_string_lossy(),
        "windows": cfg!(windows),
    }))
}

#[derive(Deserialize)]
struct SetupBody {
    path: String,
}

async fn setup_save(State(state): State<SetupState>, Json(body): Json<SetupBody>) -> Response {
    let path = PathBuf::from(body.path.trim());
    if path.as_os_str().is_empty() || !path.is_absolute() {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "absolute path needed" }))).into_response();
    }
    let probe = path.join(format!(".hole-probe-{}", new_id()));
    let check = async {
        tokio::fs::create_dir_all(&path).await?;
        tokio::fs::write(&probe, b"ok").await?;
        tokio::fs::remove_file(&probe).await
    };
    if let Err(e) = check.await {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": e.to_string() }))).into_response();
    }
    if let Err(e) = state.cfg.save_storage(&path) {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": format!("{e:#}") }))).into_response();
    }
    tracing::info!(storage = %path.display(), "storage chosen");
    let done = state.done.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        done.notify_one();
    });
    Json(json!({ "ok": true })).into_response()
}
