//! MCP (Model Context Protocol) endpoint, `POST /mcp`, Streamable HTTP transport with plain JSON
//! replies. Without a token it reaches the public board; with an account's token
//! (`Authorization: Bearer …`, made in the page) also that account's personal board.

use axum::{
    Json,
    body::{Body, Bytes},
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use serde_json::{Value, json};

use crate::{
    auth::Who,
    store::{Item, Kind, now_ms, valid_id},
    web::{
        ApiError, AppState, NewItem, SendBody, base_url, can_delete, can_touch, clean_name, file_mime_for, receive,
        resolve_board, send_item, ttl_secs,
    },
};

const PROTOCOL: &str = "2025-06-18";
/// Text returned inline up to this size; images inline up to `IMAGE_MAX`.
const TEXT_MAX: u64 = 1 << 20;
const IMAGE_MAX: u64 = 5 << 20;

pub async fn post(State(state): State<AppState>, headers: HeaderMap, who: Who, body: Bytes) -> Response {
    if !origin_ok(&state, &headers) {
        return (StatusCode::FORBIDDEN, "origin").into_response();
    }
    let req: Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return Json(error(Value::Null, -32700, "parse error")).into_response(),
    };
    let replies: Vec<Value> = match req {
        Value::Array(batch) => {
            let mut out = Vec::new();
            for r in batch {
                if let Some(reply) = handle(&state, &who, &headers, r).await {
                    out.push(reply);
                }
            }
            if out.is_empty() {
                return StatusCode::ACCEPTED.into_response();
            }
            return Json(Value::Array(out)).into_response();
        }
        single => handle(&state, &who, &headers, single).await.into_iter().collect(),
    };
    match replies.into_iter().next() {
        Some(r) => Json(r).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    }
}

/// No server-initiated stream: GET and DELETE are not offered.
pub async fn other() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "POST")]).into_response()
}

/// DNS-rebinding guard from the MCP spec: a browser Origin must be this server, under its public
/// URL or the address the request actually came to.
fn origin_ok(state: &AppState, headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else { return true };
    let h = |name: header::HeaderName| headers.get(name).and_then(|v| v.to_str().ok()).and_then(|s| s.split(',').next()).map(str::trim);
    let host = h(header::HeaderName::from_static("x-forwarded-host")).or_else(|| h(header::HOST));
    let proto = h(header::HeaderName::from_static("x-forwarded-proto")).unwrap_or("http");
    origin == base_url(&state.cfg, headers) || host.is_some_and(|host| origin == format!("{proto}://{host}"))
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

async fn handle(state: &AppState, who: &Who, headers: &HeaderMap, req: Value) -> Option<Value> {
    let id = req.get("id").cloned()?; // notifications get no reply
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let version = params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL);
            ok(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "hole", "title": state.cfg.name, "version": env!("CARGO_PKG_VERSION") },
                "instructions": instructions(state, who),
            }))
        }
        "ping" => ok(id, json!({})),
        "tools/list" => ok(id, json!({ "tools": tools(who) })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match call(state, who, headers, name, &args).await {
                Ok(content) => ok(id, json!({ "content": content, "isError": false })),
                Err(msg) => ok(id, json!({ "content": [{ "type": "text", "text": msg }], "isError": true })),
            }
        }
        _ => error(id, -32601, "method not found"),
    })
}

fn instructions(state: &AppState, who: &Who) -> String {
    let me = match &who.user {
        Some(u) => format!("You act as the account \"{}\": board \"me\" is its personal board (only the items its owner shared with MCP).", u.name),
        None => "No token: only the public board. An account's token (made in the web page) adds its personal board.".into(),
    };
    format!(
        "{name} is a LAN drop box for moving text and files between devices. Everything expires within \
         minutes (lifetimes: {ttls}). Boards: \"public\" (everyone on the LAN) and \"me\". {me} \
         Use hole_list to see what is there, hole_read to fetch an item, hole_put_text / hole_put_file to \
         drop something. Item links (url) open on any device.",
        name = state.cfg.name,
        ttls = state.cfg.ttls_for(who.user.is_some()).iter().map(|t| format!("{t}s")).collect::<Vec<_>>().join(", "),
    )
}

fn tools(who: &Who) -> Value {
    let boards: Vec<&str> = if who.user.is_some() { vec!["public", "me"] } else { vec!["public"] };
    let board = json!({ "type": "string", "enum": boards, "default": "public", "description": "\"public\" or \"me\" (personal, needs a token)" });
    let ttl = json!({ "type": "string", "description": "Lifetime like \"60\", \"5m\" or \"1h\"; capped at the maximum allowed. Default: the maximum." });
    let id = json!({ "type": "string", "description": "Item id (from hole_list)" });
    json!([
        {
            "name": "hole_list",
            "title": "List items",
            "description": "List the items on a board, newest/topmost first, with id, kind, name, size, seconds left and link.",
            "inputSchema": { "type": "object", "properties": { "board": board } },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "hole_read",
            "title": "Read an item",
            "description": "Fetch an item: text (and text files up to 1 MB) as text, images up to 5 MB as images, anything else as its link. Returning text or image content consumes a read-once item; returning only its link does not.",
            "inputSchema": { "type": "object", "properties": { "id": id }, "required": ["id"] },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "hole_put_text",
            "title": "Drop text",
            "description": "Put a text item on a board. Returns its id and link.",
            "inputSchema": { "type": "object", "properties": { "text": { "type": "string" }, "once": { "type": "boolean", "description": "Read-once secret: deleted after the first read" }, "title": { "type": "string", "description": "Optional title, shown instead of a secret's content" }, "board": board, "ttl": ttl }, "required": ["text"] }
        },
        {
            "name": "hole_put_file",
            "title": "Drop a file",
            "description": "Put a file on a board from base64 content. Returns its id and link.",
            "inputSchema": { "type": "object", "properties": {
                "name": { "type": "string", "description": "File name" },
                "content_base64": { "type": "string" },
                "mime": { "type": "string", "description": "Optional media type; guessed from the name otherwise" },
                "once": { "type": "boolean", "description": "Read-once secret: deleted after the first read" }, "title": { "type": "string", "description": "Optional title, shown instead of a secret's content" }, "board": board, "ttl": ttl
            }, "required": ["name", "content_base64"] }
        },
        {
            "name": "hole_send",
            "title": "Move or copy an item",
            "description": "Send an item to \"public\", \"me\" or (with a token) another account's name. Own items move, others' are copied (mode: auto | move | copy).",
            "inputSchema": { "type": "object", "properties": {
                "id": id,
                "to": { "type": "string" },
                "mode": { "type": "string", "enum": ["auto", "move", "copy"], "default": "auto" }
            }, "required": ["id", "to"] }
        },
        {
            "name": "hole_restart",
            "title": "Restart a timer",
            "description": "Give an item its full lifetime again.",
            "inputSchema": { "type": "object", "properties": { "id": id }, "required": ["id"] }
        },
        {
            "name": "hole_delete",
            "title": "Delete an item",
            "description": "Delete an item now.",
            "inputSchema": { "type": "object", "properties": { "id": id }, "required": ["id"] },
            "annotations": { "destructiveHint": true }
        }
    ])
}

fn board_of(state: &AppState, who: &Who, args: &Value) -> Result<crate::store::Board, String> {
    let name = arg(args, "board").unwrap_or("public");
    if name == "me" && who.user.is_none() {
        return Err("the personal board needs a token: log in to the page, open the console (>_) and create one".into());
    }
    resolve_board(state, who, name).map_err(api_err)
}

fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn api_err(e: ApiError) -> String {
    e.1.to_string()
}

fn describe(state: &AppState, headers: &HeaderMap, item: &Item) -> Value {
    json!({
        "id": item.id,
        "kind": item.kind,
        "name": if item.kind == Kind::File { Some(&item.name) } else { None },
        "text": item.text.as_ref().map(|t| t.chars().take(200).collect::<String>()),
        "title": item.title,
        "once": item.once,
        "mime": item.mime,
        "size": item.size,
        "seconds_left": item.expires.saturating_sub(now_ms()) / 1000,
        "from": item.from,
        "url": format!("{}/i/{}", base_url(&state.cfg, headers), item.id),
    })
}

fn text(v: impl Into<String>) -> Vec<Value> {
    vec![json!({ "type": "text", "text": v.into() })]
}

/// Personal items reach MCP only when their owner made them visible.
fn visible(item: &Item) -> bool {
    item.board == crate::store::Board::Public || item.mcp
}

fn find(state: &AppState, args: &Value) -> Result<Item, String> {
    let id = arg(args, "id").ok_or("id is required")?;
    if !valid_id(id) {
        return Err("no such item".into());
    }
    state.store.get(id).filter(visible).ok_or_else(|| "no such item (it may have expired or be hidden from MCP)".into())
}

async fn call(state: &AppState, who: &Who, headers: &HeaderMap, name: &str, args: &Value) -> Result<Vec<Value>, String> {
    match name {
        "hole_list" => {
            let board = board_of(state, who, args)?;
            let items: Vec<Value> =
                state.store.list(&board).iter().filter(|i| visible(i)).map(|i| describe(state, headers, i)).collect();
            Ok(text(serde_json::to_string_pretty(&items).unwrap_or_default()))
        }
        "hole_read" => {
            let item = find(state, args)?;
            read_item(state, headers, &item).await
        }
        "hole_put_text" => {
            let body = arg(args, "text").ok_or("text is required")?.to_string();
            let board = board_of(state, who, args)?;
            let ttl = ttl_secs(state, who, arg(args, "ttl"));
            let new = NewItem {
                board,
                kind: Kind::Text,
                name: "text".into(),
                mime: "text/plain; charset=utf-8".into(),
                ttl,
                once: args.get("once").and_then(Value::as_bool).unwrap_or(false),
                mcp: true,
                title: crate::web::clean_title(arg(args, "title")),
            };
            let item =
                receive(state, new, who, &HeaderMap::new(), Body::from(body).into_data_stream()).await.map_err(api_err)?;
            Ok(text(describe(state, headers, &item).to_string()))
        }
        "hole_put_file" => {
            let name = clean_name(arg(args, "name").ok_or("name is required")?);
            let data = B64
                .decode(arg(args, "content_base64").ok_or("content_base64 is required")?.trim())
                .map_err(|_| "content_base64 is not valid base64")?;
            let board = board_of(state, who, args)?;
            let ttl = ttl_secs(state, who, arg(args, "ttl"));
            let mime = arg(args, "mime").map(String::from).unwrap_or_else(|| file_mime_for(&name));
            let once = args.get("once").and_then(Value::as_bool).unwrap_or(false);
            let new = NewItem { board, kind: Kind::File, name, mime, ttl, once, mcp: true, title: crate::web::clean_title(arg(args, "title")) };
            let item =
                receive(state, new, who, &HeaderMap::new(), Body::from(data).into_data_stream()).await.map_err(api_err)?;
            Ok(text(describe(state, headers, &item).to_string()))
        }
        "hole_send" => {
            let item = find(state, args)?;
            let body = SendBody {
                to: arg(args, "to").ok_or("to is required")?.to_string(),
                mode: arg(args, "mode").map(String::from),
                above: None,
                below: None,
            };
            let (mut moved, copied) = send_item(state, who, &item.id, &body).await.map_err(api_err)?;
            // what an MCP client brings to a personal board stays visible to it
            // (only on the caller's own board; another account decides for its own)
            if Some(&moved.board) == who.me_board().as_ref() && !moved.mcp {
                if let Ok(Some(i)) = state.store.set_mcp(&moved.id, true).await {
                    moved = i;
                }
            }
            let mut v = describe(state, headers, &moved);
            v["copied"] = json!(copied);
            Ok(text(v.to_string()))
        }
        "hole_restart" => {
            let item = find(state, args)?;
            if !can_touch(state, who, &item) {
                return Err("not yours".into());
            }
            let item = state.store.touch(&item.id).await.map_err(|_| "storage")?.ok_or("gone")?;
            Ok(text(describe(state, headers, &item).to_string()))
        }
        "hole_delete" => {
            let item = find(state, args)?;
            if !can_delete(state, who, &item) {
                return Err("not yours".into());
            }
            state.store.discard(&item.id, crate::store::Gone::Deleted).await;
            Ok(text(format!("deleted {}", item.id)))
        }
        _ => Err(format!("unknown tool {name}")),
    }
}

async fn read_item(state: &AppState, headers: &HeaderMap, item: &Item) -> Result<Vec<Value>, String> {
    let meta = describe(state, headers, item);
    let path = state.store.blob_path(&item.id);
    let link_only = || text(format!("Binary or large item; download it from the link.\n{meta}"));
    let content = if item.mime.starts_with("image/") && item.mime != "image/svg+xml" && item.size <= IMAGE_MAX {
        let bytes = tokio::fs::read(&path).await.map_err(|_| "cannot read the item")?;
        json!({ "type": "image", "data": B64.encode(bytes), "mimeType": item.mime })
    } else if item.size <= TEXT_MAX {
        let bytes = tokio::fs::read(&path).await.map_err(|_| "cannot read the item")?;
        let looks_text = !bytes.iter().take(8192).any(|b| *b == 0);
        let (true, Ok(s)) = (looks_text, String::from_utf8(bytes)) else { return Ok(link_only()) };
        json!({ "type": "text", "text": s })
    } else {
        return Ok(link_only());
    };
    if item.once && state.store.remove(&item.id).await.is_none() {
        return Err("gone".into());
    }
    Ok(vec![content, json!({ "type": "text", "text": meta.to_string() })])
}
