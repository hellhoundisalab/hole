//! End-to-end tests of the HTTP API and MCP against the real router, in memory.
//! Accounts come from a trusted header (`X-User`) so no identity provider is needed.

use std::{path::PathBuf, sync::Arc};

use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::{
    auth::{self, Tokens, Users},
    config::Config,
    store::{Limits, Store, new_id},
    web::{AppState, router},
};

struct App {
    router: Router,
    store: Arc<Store>,
    dir: PathBuf,
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn app_with(tune: impl FnOnce(&mut Config)) -> App {
    let dir = std::env::temp_dir().join(format!("hole-api-{}", new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut cfg = Config {
        bind: "127.0.0.1:0".parse().unwrap(),
        storage: Some(dir.join("data")),
        data_dir: dir.clone(),
        config_file: dir.join("hole.toml"),
        public_url: Some("http://hole.test".into()),
        name: "hole".into(),
        max_size: 1 << 20,
        max_total: 0,
        anon_quota: 1 << 20,
        user_quota: 1 << 20,
        ttls: vec![60, 300],
        user_ttls: vec![60, 300, 3600],
        public_board: true,
        oidc: None,
        auth_header: Some("X-User".into()),
        secret: Some("test secret, long enough for a key".into()),
        mcp: true,
        grace: 15,
    };
    tune(&mut cfg);
    let limits = Limits { total: cfg.max_total, anon: cfg.anon_quota, user: cfg.user_quota };
    let store = Store::open(&dir.join("data"), limits).unwrap();
    let handle = store.clone();
    let state = AppState {
        key: auth::load_key(&cfg),
        users: Arc::new(Users::load(dir.join("users.json"))),
        tokens: Arc::new(Tokens::load(dir.join("tokens.json"))),
        oidc: None,
        store,
        cfg: Arc::new(cfg),
        health: Arc::new(std::sync::Mutex::new(None)),
    };
    App { router: router(state), store: handle, dir }
}

fn app() -> App {
    app_with(|_| {})
}

struct Resp {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
    /// `name=value` of every cookie set, for sending back.
    fn cookies(&self) -> String {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok()?.split(';').next().map(str::to_string))
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// Who is calling: nobody, a browser (cookie), an account (header) or an MCP token.
#[derive(Clone, Default)]
struct As {
    cookie: Option<String>,
    user: Option<&'static str>,
    bearer: Option<String>,
}

impl App {
    async fn call(&self, who: &As, method: Method, uri: &str, body: impl Into<Body>, json: bool) -> Resp {
        let mut req = Request::builder().method(method).uri(uri);
        if let Some(c) = &who.cookie {
            req = req.header(header::COOKIE, c);
        }
        if let Some(u) = who.user {
            req = req.header("X-User", u);
        }
        if let Some(t) = &who.bearer {
            req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
        }
        if json {
            req = req.header(header::CONTENT_TYPE, "application/json");
        }
        let res = self.router.clone().oneshot(req.body(body.into()).unwrap()).await.unwrap();
        let status = res.status();
        let headers = res.headers().clone();
        let body = to_bytes(res.into_body(), 64 << 20).await.unwrap();
        Resp { status, headers, body }
    }

    async fn get(&self, who: &As, uri: &str) -> Resp {
        self.call(who, Method::GET, uri, Body::empty(), false).await
    }
    async fn post(&self, who: &As, uri: &str, body: &str) -> Resp {
        self.call(who, Method::POST, uri, body.to_string(), false).await
    }
    async fn post_json(&self, who: &As, uri: &str, body: Value) -> Resp {
        self.call(who, Method::POST, uri, body.to_string(), true).await
    }
    async fn delete(&self, who: &As, uri: &str) -> Resp {
        self.call(who, Method::DELETE, uri, Body::empty(), false).await
    }

    /// A browser without login: its board cookie comes from /api/state.
    async fn browser(&self) -> As {
        let r = self.get(&As::default(), "/api/state").await;
        As { cookie: Some(r.cookies()), ..Default::default() }
    }

    async fn put_text(&self, who: &As, board: &str, text: &str, extra: &str) -> Value {
        let r = self.post(who, &format!("/api/items?board={board}&kind=text{extra}"), text).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.text());
        r.json()
    }

    async fn texts(&self, who: &As, board: &str) -> Vec<String> {
        let r = self.get(who, &format!("/api/items?board={board}")).await;
        r.json()["items"].as_array().unwrap().iter().map(|i| i["text"].as_str().unwrap_or("").to_string()).collect()
    }

    async fn mcp(&self, who: &As, method: &str, params: Value) -> Value {
        let r = self.post_json(who, "/mcp", json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })).await;
        assert_eq!(r.status, StatusCode::OK, "{}", r.text());
        r.json()["result"].clone()
    }

    async fn tool(&self, who: &As, name: &str, args: Value) -> (bool, String) {
        let r = self.mcp(who, "tools/call", json!({ "name": name, "arguments": args })).await;
        (r["isError"].as_bool().unwrap(), r["content"][0]["text"].as_str().unwrap_or("").to_string())
    }
}

fn id(v: &Value) -> String {
    v["id"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn public_text_round_trip() {
    let app = app();
    let anyone = As::default();
    let item = app.put_text(&anyone, "public", "hello", "&ttl=1m").await;
    assert_eq!(item["ttl"], 60);
    assert_eq!(app.texts(&anyone, "public").await, ["hello"]);
    let r = app.get(&anyone, &format!("/i/{}?raw=1", id(&item))).await;
    assert_eq!(r.text(), "hello");
    assert_eq!(r.headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
}

#[tokio::test]
async fn lifetimes_are_capped_by_login() {
    let app = app();
    let anon = app.put_text(&As::default(), "public", "a", "&ttl=1h").await;
    assert_eq!(anon["ttl"], 300, "without login: 5 minutes at most");
    let max = As { user: Some("max"), ..Default::default() };
    let user = app.put_text(&max, "public", "b", "&ttl=1h").await;
    assert_eq!(user["ttl"], 3600, "accounts may use an hour");
}

#[tokio::test]
async fn browser_boards_are_private() {
    let app = app();
    let (a, b) = (app.browser().await, app.browser().await);
    app.put_text(&a, "me", "only a", "").await;
    assert_eq!(app.texts(&a, "me").await, ["only a"]);
    assert!(app.texts(&b, "me").await.is_empty());
    let r = app.get(&As::default(), "/api/items?board=me").await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn public_items_belong_to_their_uploader() {
    let app = app();
    let (a, b) = (app.browser().await, app.browser().await);
    let item = app.put_text(&a, "public", "a's", "").await;
    let uri = format!("/api/items/{}", id(&item));
    assert_eq!(app.delete(&b, &uri).await.status, StatusCode::FORBIDDEN, "strangers cannot delete");
    let r = app.post_json(&b, &format!("{uri}/send"), json!({ "to": "me", "mode": "move" })).await;
    assert_eq!(r.status, StatusCode::FORBIDDEN, "nor move");
    let r = app.post_json(&b, &format!("{uri}/send"), json!({ "to": "me" })).await;
    assert_eq!(r.json()["copied"], true, "but copy");
    assert_eq!(app.texts(&a, "public").await, ["a's"], "the original stays");
    assert_eq!(app.texts(&b, "me").await, ["a's"]);
    assert_eq!(app.delete(&a, &uri).await.status, StatusCode::NO_CONTENT, "the uploader can");
}

#[tokio::test]
async fn own_items_move() {
    let app = app();
    let a = app.browser().await;
    let item = app.put_text(&a, "me", "mine", "").await;
    let r = app.post_json(&a, &format!("/api/items/{}/send", id(&item)), json!({ "to": "public" })).await;
    assert_eq!(r.json()["copied"], false);
    assert!(app.texts(&a, "me").await.is_empty());
    assert_eq!(app.texts(&a, "public").await, ["mine"]);
}

#[tokio::test]
async fn sending_to_people_needs_an_account() {
    let app = app();
    let ann = As { user: Some("ann"), ..Default::default() };
    app.get(&ann, "/api/state").await; // ann is known now
    let anon = app.browser().await;
    let item = app.put_text(&anon, "me", "x", "").await;
    let r = app.post_json(&anon, &format!("/api/items/{}/send", id(&item)), json!({ "to": "ann" })).await;
    assert_eq!(r.status, StatusCode::UNAUTHORIZED);
    let max = As { user: Some("max"), ..Default::default() };
    let item = app.put_text(&max, "me", "for ann", "").await;
    let r = app.post_json(&max, &format!("/api/items/{}/send", id(&item)), json!({ "to": "ann" })).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(app.texts(&ann, "me").await, ["for ann"]);
}

#[tokio::test]
async fn reorder() {
    let app = app();
    let a = app.browser().await;
    let one = app.put_text(&a, "me", "one", "").await;
    tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    let two = app.put_text(&a, "me", "two", "").await;
    assert_eq!(app.texts(&a, "me").await, ["two", "one"]);
    let r = app.post_json(&a, &format!("/api/items/{}/place", id(&two)), json!({ "above": id(&one) })).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(app.texts(&a, "me").await, ["one", "two"]);
}

#[tokio::test]
async fn read_once() {
    let app = app();
    let item = app.put_text(&As::default(), "public", "secret", "&once=1").await;
    assert!(item["text"].is_null(), "no preview is kept");
    let uri = format!("/i/{}?raw=1", id(&item));
    assert_eq!(app.get(&As::default(), &uri).await.text(), "secret");
    assert_eq!(app.get(&As::default(), &uri).await.status, StatusCode::NOT_FOUND, "gone after one read");
}

#[tokio::test]
async fn quotas() {
    let app = app_with(|c| {
        c.anon_quota = 10;
        c.user_quota = 10;
    });
    let (a, b) = (app.browser().await, app.browser().await);
    app.put_text(&a, "me", "12345678", "").await;
    let r = app.post(&b, "/api/items?board=public&kind=text", "12345").await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE, "everyone without login shares one quota");
    let max = As { user: Some("max"), ..Default::default() };
    app.put_text(&max, "me", "1234567890", "").await; // accounts have their own
    let r = app.post(&max, "/api/items?board=me&kind=text", "1").await;
    assert_eq!(r.status, StatusCode::INSUFFICIENT_STORAGE);
}

#[tokio::test]
async fn timer_restart() {
    let app = app();
    let item = app.put_text(&As::default(), "public", "t", "&ttl=1m").await;
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    let r = app.post(&As::default(), &format!("/api/items/{}/touch", id(&item)), "").await;
    assert!(r.json()["expires"].as_u64().unwrap() > item["expires"].as_u64().unwrap());
}

#[tokio::test]
async fn curl_upload() {
    let app = app();
    let r = app.call(&As::default(), Method::PUT, "/notes.txt", "hi there", false).await;
    assert!(r.text().starts_with("http://hole.test/i/"));
    let r = app.post(&As::default(), "/", "piped").await;
    assert!(r.text().ends_with('\n'));
    assert_eq!(app.texts(&As::default(), "public").await.len(), 2);
}

#[tokio::test]
async fn health() {
    let app = app();
    let h = app.get(&As::default(), "/api/health").await.json();
    assert_eq!(h["storage"], true);
    assert_eq!(h["mcp"], true);
    assert_eq!(h["version"], env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn mcp_without_token_sees_public_only() {
    let app = app();
    let init = app.mcp(&As::default(), "initialize", json!({ "protocolVersion": "2025-06-18" })).await;
    assert_eq!(init["serverInfo"]["name"], "hole");
    let tools = app.mcp(&As::default(), "tools/list", json!({})).await;
    assert_eq!(tools["tools"][0]["inputSchema"]["properties"]["board"]["enum"], json!(["public"]));
    let (err, _) = app.tool(&As::default(), "hole_put_text", json!({ "text": "from an agent" })).await;
    assert!(!err);
    let (err, text) = app.tool(&As::default(), "hole_list", json!({ "board": "me" })).await;
    assert!(err && text.contains("token"), "{text}");
    let r = app
        .call(&As::default(), Method::POST, "/mcp", r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, true)
        .await;
    assert_eq!(r.status, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn mcp_token_sees_only_shared_personal_items() {
    let app = app();
    let max = As { user: Some("max"), ..Default::default() };
    let token = app.post(&max, "/api/token", "").await.json()["token"].as_str().unwrap().to_string();
    let agent = As { bearer: Some(token.clone()), ..Default::default() };

    let hidden = app.put_text(&max, "me", "private", "").await;
    let shown = app.put_text(&max, "me", "for the agent", "").await;
    app.post_json(&max, &format!("/api/items/{}/mcp", id(&shown)), json!({ "on": true })).await;

    let (_, list) = app.tool(&agent, "hole_list", json!({ "board": "me" })).await;
    assert!(list.contains("for the agent") && !list.contains("\"private\""), "{list}");
    let (err, _) = app.tool(&agent, "hole_read", json!({ "id": id(&hidden) })).await;
    assert!(err, "hidden items cannot be read");

    let (err, _) = app.tool(&agent, "hole_put_text", json!({ "text": "agent note", "board": "me" })).await;
    assert!(!err);
    let items = app.get(&max, "/api/items?board=me").await.json();
    let note = items["items"].as_array().unwrap().iter().find(|i| i["text"] == "agent note").unwrap().clone();
    assert_eq!(note["mcp"], true, "what the agent brings stays visible to it");
    assert_eq!(note["from"], "max");

    assert!(app.get(&max, "/api/token").await.json()["used"].is_u64(), "token use is recorded");
    app.delete(&max, "/api/token").await;
    let (err, _) = app.tool(&agent, "hole_list", json!({ "board": "me" })).await;
    assert!(err, "revoked");
}

#[tokio::test]
async fn mcp_refuses_foreign_origins() {
    let app = app();
    let req = Request::post("/mcp")
        .header(header::ORIGIN, "http://evil.example")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#))
        .unwrap();
    assert_eq!(app.router.clone().oneshot(req).await.unwrap().status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn share_never_posts_publicly() {
    let app = app();
    let boundary = "XyZ";
    let form = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"text\"\r\n\r\nshared\r\n--{boundary}--\r\n");
    let req = |cookie: Option<&str>| {
        let mut r = Request::post("/share").header(header::CONTENT_TYPE, format!("multipart/form-data; boundary={boundary}"));
        if let Some(c) = cookie {
            r = r.header(header::COOKIE, c);
        }
        r.body(Body::from(form.clone())).unwrap()
    };
    let res = app.router.clone().oneshot(req(None)).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    assert!(app.texts(&As::default(), "public").await.is_empty());
    let a = app.browser().await;
    let res = app.router.clone().oneshot(req(a.cookie.as_deref())).await.unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(app.texts(&a, "me").await, ["shared"]);
}

#[tokio::test]
async fn read_once_survives_head_and_partial_reads() {
    let app = app();
    let item = app.put_text(&As::default(), "public", "0123456789", "&once=1").await;
    let uri = format!("/i/{}?raw=1", id(&item));
    let r = app.call(&As::default(), Method::HEAD, &uri, Body::empty(), false).await;
    assert_eq!(r.status, StatusCode::OK);
    let req = Request::get(&uri).header(header::RANGE, "bytes=0-3").body(Body::empty()).unwrap();
    let res = app.router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::RANGE_NOT_SATISFIABLE);
    assert!(to_bytes(res.into_body(), 1024).await.unwrap().is_empty());
    assert_eq!(app.get(&As::default(), &uri).await.text(), "0123456789", "still there for the full read");
    assert_eq!(app.get(&As::default(), &uri).await.status, StatusCode::NOT_FOUND);
}

async fn html_request(app: &App, method: Method, uri: &str) -> (StatusCode, Bytes) {
    let req = Request::builder().method(method).uri(uri).header(header::ACCEPT, "text/html").body(Body::empty()).unwrap();
    let res = app.router.clone().oneshot(req).await.unwrap();
    (res.status(), to_bytes(res.into_body(), 1 << 20).await.unwrap())
}

#[tokio::test]
async fn html_head_does_not_consume_read_once() {
    let app = app();
    let owner = app.browser().await;
    let item = app.put_text(&owner, "public", "html-head-marker", "&once=1").await;
    let uri = format!("/i/{}", id(&item));
    let (status, body) = html_request(&app, Method::HEAD, &uri).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.is_empty());
    let (status, body) = html_request(&app, Method::GET, &uri).await;
    assert_eq!(status, StatusCode::OK);
    assert!(String::from_utf8_lossy(&body).contains("html-head-marker"));
    assert_eq!(html_request(&app, Method::GET, &uri).await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn raw_html_and_mcp_share_one_read() {
    let app = app();
    let owner = app.browser().await;
    let reader = As::default();
    let marker = "mixed-reader-marker";
    let item = app.put_text(&owner, "public", marker, "&once=1").await;
    let uri = format!("/i/{}", id(&item));
    let raw_uri = format!("{uri}?raw=1");
    let (raw, (status, html), (err, text)) = tokio::join!(
        app.get(&reader, &raw_uri),
        html_request(&app, Method::GET, &uri),
        app.tool(&reader, "hole_read", json!({ "id": id(&item) }))
    );
    let mut winners = 0;
    for (status, body) in [(raw.status, raw.text()), (status, String::from_utf8_lossy(&html).into_owned())] {
        if status == StatusCode::OK {
            winners += 1;
            assert!(body.contains(marker));
        } else {
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert!(!body.contains(marker));
        }
    }
    assert_eq!(text.contains(marker), !err);
    assert_eq!(winners + usize::from(!err), 1);
    assert_eq!(app.get(&reader, &uri).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn only_one_non_owner_can_copy_a_read_once_item() {
    let app = app();
    let owner = app.browser().await;
    let item = app.put_text(&owner, "public", "board-copy-marker", "&once=1").await;
    let send = format!("/api/items/{}/send", id(&item));
    let (a, b) = (app.browser().await, app.browser().await);
    let (first, second) = tokio::join!(
        app.post_json(&a, &send, json!({ "to": "me" })),
        app.post_json(&b, &send, json!({ "to": "me" }))
    );
    let mut copies = 0;
    for (reader, response) in [(&a, first), (&b, second)] {
        let board = app.get(reader, "/api/items?board=me").await.json();
        let items = board["items"].as_array().unwrap();
        if response.status == StatusCode::OK {
            assert_eq!(items.len(), 1);
            let uri = format!("/i/{}?raw=1", id(&items[0]));
            assert_eq!(app.get(reader, &uri).await.text(), "board-copy-marker");
            copies += 1;
        } else {
            assert_eq!(response.status, StatusCode::NOT_FOUND);
            assert!(items.is_empty());
        }
    }
    assert_eq!(copies, 1);
    assert_eq!(app.get(&owner, &format!("/i/{}", id(&item))).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn mcp_link_only_read_preserves_the_download() {
    let app = app();
    let owner = app.browser().await;
    let reader = As::default();
    let bytes = b"\x00binary-marker";
    let upload = app.post(&owner, "/api/items?board=public&kind=file&name=data.bin&once=1", "\0binary-marker").await;
    assert_eq!(upload.status, StatusCode::OK);
    let item = upload.json();
    let uri = format!("/i/{}", id(&item));
    let (err, link) = app.tool(&reader, "hole_read", json!({ "id": id(&item) })).await;
    assert!(!err && link.contains(&uri));
    assert!(!link.contains("binary-marker"));
    let download = app.get(&reader, &uri).await;
    assert_eq!(download.status, StatusCode::OK);
    assert_eq!(download.body.as_ref(), bytes);
    assert_eq!(app.get(&reader, &uri).await.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn copies_count_against_the_copier() {
    let app = app_with(|c| {
        c.user_quota = 10;
        c.anon_quota = 100;
    });
    let max = As { user: Some("max"), ..Default::default() };
    let item = app.put_text(&max, "public", "123456789", "").await;
    let b = app.browser().await;
    let send = format!("/api/items/{}/send", id(&item));
    for _ in 0..3 {
        assert_eq!(app.post_json(&b, &send, json!({ "to": "me" })).await.status, StatusCode::OK);
    }
    // max's own quota is untouched by the three copies
    let h = app.get(&max, "/api/health").await.json();
    assert_eq!(h["used"], 9);
}

#[tokio::test]
async fn mcp_send_to_someone_else_stays_hidden_from_their_mcp() {
    let app = app();
    let ann = As { user: Some("ann"), ..Default::default() };
    app.get(&ann, "/api/state").await;
    let max = As { user: Some("max"), ..Default::default() };
    let token = app.post(&max, "/api/token", "").await.json()["token"].as_str().unwrap().to_string();
    let agent = As { bearer: Some(token), ..Default::default() };
    let item = app.put_text(&max, "public", "for ann", "").await;
    let (err, _) = app.tool(&agent, "hole_send", json!({ "id": id(&item), "to": "ann" })).await;
    assert!(!err);
    let items = app.get(&ann, "/api/items?board=me").await.json();
    assert_eq!(items["items"][0]["mcp"], Value::Null, "ann decides what her MCP clients see");
}

#[tokio::test]
async fn mcp_accepts_the_page_on_any_address_of_this_server() {
    let app = app(); // public URL is http://hole.test
    let req = Request::post("/mcp")
        .header(header::HOST, "192.168.1.108:8080")
        .header(header::ORIGIN, "http://192.168.1.108:8080")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#))
        .unwrap();
    assert_eq!(app.router.clone().oneshot(req).await.unwrap().status(), StatusCode::OK);
}

async fn hole_texts(app: &App, who: &As) -> Vec<String> {
    let r = app.get(who, "/api/hole").await;
    r.json()["items"].as_array().unwrap().iter().map(|i| i["text"].as_str().unwrap_or("").to_string()).collect()
}

#[tokio::test]
async fn black_hole_shows_only_what_you_may_see() {
    let app = app();
    let (a, b) = (app.browser().await, app.browser().await);
    let private = app.put_text(&a, "me", "a private", "").await;
    let public = app.put_text(&a, "public", "a public", "").await;
    app.delete(&a, &format!("/api/items/{}", id(&private))).await;
    app.delete(&a, &format!("/api/items/{}", id(&public))).await;
    let mut mine = hole_texts(&app, &a).await;
    mine.sort();
    assert_eq!(mine, ["a private", "a public"]);
    assert!(hole_texts(&app, &b).await.is_empty(), "others see neither a's private item nor what a deleted");
    let r = app.post(&b, &format!("/api/items/{}/restore", id(&private)), "").await;
    assert_eq!(r.status, StatusCode::NOT_FOUND, "nor can they restore it");
    let r = app.post(&a, &format!("/api/items/{}/restore", id(&private)), "").await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(app.texts(&a, "me").await, ["a private"], "back on the board");
    assert_eq!(hole_texts(&app, &a).await, ["a public"]);
}

#[tokio::test]
async fn expired_public_items_fall_in_for_everyone() {
    let app = app_with(|c| c.ttls = vec![1, 300]);
    let (a, b) = (app.browser().await, app.browser().await);
    app.put_text(&a, "public", "short", "&ttl=1").await;
    let private = app.put_text(&a, "me", "short private", "&ttl=1").await;
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    app.store.sweep();
    assert!(app.texts(&b, "public").await.is_empty());
    assert_eq!(hole_texts(&app, &b).await, ["short"], "an expired public item is everyone's");
    let mut mine = hole_texts(&app, &a).await;
    mine.sort();
    assert_eq!(mine, ["short", "short private"]);
    // anyone who sees it may bring an expired public item back
    let fallen = app.get(&b, "/api/hole").await.json()["items"][0].clone();
    assert_eq!(app.post(&b, &format!("/api/items/{}/restore", id(&fallen)), "").await.status, StatusCode::OK);
    assert_eq!(app.texts(&b, "public").await, ["short"]);
    assert_eq!(app.get(&b, &format!("/i/{}?raw=1", id(&private))).await.status, StatusCode::OK, "links still work while it falls");
}

#[tokio::test]
async fn secrets_have_titles_survive_their_owner_and_vanish_once_read() {
    let app = app();
    let (a, b) = (app.browser().await, app.browser().await);
    let item = app.put_text(&a, "public", "hunter2", "&once=1&title=wifi%20password").await;
    assert_eq!(item["title"], "wifi password");
    assert!(item["text"].is_null());
    let uri = format!("/i/{}?raw=1", id(&item));
    assert_eq!(app.get(&a, &uri).await.text(), "hunter2", "the uploader may check it...");
    assert_eq!(app.get(&a, &uri).await.text(), "hunter2", "...as often as they like");
    assert_eq!(app.get(&b, &uri).await.text(), "hunter2", "the first other reader gets it");
    assert_eq!(app.get(&b, &uri).await.status, StatusCode::NOT_FOUND, "and it is gone");
    assert!(hole_texts(&app, &a).await.is_empty(), "no black hole for a read secret");
    let item = app.put_text(&a, "me", "pin", "&once=1&title=pin").await;
    app.delete(&a, &format!("/api/items/{}", id(&item))).await;
    let hole = app.get(&a, "/api/hole").await.json();
    assert_eq!(hole["items"][0]["title"], "pin", "a deleted one falls in like anything else");
    assert!(hole["items"][0]["text"].is_null(), "still without its content");
    assert_eq!(app.post(&a, &format!("/api/items/{}/restore", id(&item)), "").await.status, StatusCode::OK);
    app.delete(&a, &format!("/api/items/{}?purge=1", id(&item))).await;
    assert!(app.get(&a, "/api/hole").await.json()["items"].as_array().unwrap().is_empty(), "purged: gone");
}

#[tokio::test]
async fn purge_skips_the_hole() {
    let app = app();
    let a = app.browser().await;
    let now = app.put_text(&a, "me", "now", "").await;
    assert_eq!(app.delete(&a, &format!("/api/items/{}?purge=1", id(&now))).await.status, StatusCode::NO_CONTENT);
    assert!(hole_texts(&app, &a).await.is_empty(), "purged items do not fall into the hole");
    let later = app.put_text(&a, "me", "later", "").await;
    app.delete(&a, &format!("/api/items/{}", id(&later))).await;
    assert_eq!(hole_texts(&app, &a).await, ["later"]);
    let b = app.browser().await;
    assert_eq!(app.delete(&b, &format!("/api/items/{}?purge=1", id(&later))).await.status, StatusCode::FORBIDDEN);
    app.delete(&a, &format!("/api/items/{}?purge=1", id(&later))).await;
    assert!(hole_texts(&app, &a).await.is_empty(), "and can be purged from the hole");
    assert_eq!(app.get(&a, &format!("/i/{}?raw=1", id(&later))).await.status, StatusCode::NOT_FOUND);
}
