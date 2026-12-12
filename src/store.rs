//! Items on disk: `hole-<id>.bin` (content) + `hole-<id>.json` (metadata), uploads land in
//! `hole-<id>.part`. Only files with this naming are ever touched, so the storage folder can be
//! shared with other things. The index lives in memory and is rebuilt from the JSON files on start.

use std::{
    collections::HashMap,
    fmt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use tokio::sync::broadcast;

const PREFIX: &str = "hole-";
const ID_LEN: usize = 16;
const ID_ALPHABET: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
/// Text items keep this much of their content in the index for the list view.
pub const PREVIEW_LEN: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Board {
    Public,
    User(String),
    /// A browser without login, known by its cookie.
    Anon(String),
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Board::Public => f.write_str("public"),
            Board::User(u) => write!(f, "u:{u}"),
            Board::Anon(a) => write!(f, "a:{a}"),
        }
    }
}

impl Serialize for Board {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Board {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        Ok(if let Some(u) = s.strip_prefix("u:") {
            Board::User(u.to_string())
        } else if let Some(a) = s.strip_prefix("a:") {
            Board::Anon(a.to_string())
        } else {
            Board::Public
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    File,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub board: Board,
    pub kind: Kind,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// Unix milliseconds.
    pub created: u64,
    pub expires: u64,
    /// Who put it in, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Owner tag of a browser without login that put it in (a hash, not the board key).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_anon: Option<String>,
    /// Start of the content, for text items.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What a secret (read-once) item is, shown instead of its content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Lifetime in seconds; the timer resets to this.
    #[serde(default)]
    pub ttl: u64,
    /// Read-once: deleted after the first download or view.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// Set while it is in the black hole: removed or expired, purged a grace period after `gone_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gone: Option<Gone>,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub gone_at: u64,
    /// Whose quota pays for it when that is not the uploader (copies: whoever copied).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<Owner>,
    /// On a personal board: MCP clients (with the owner's token) may see it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mcp: bool,
    /// Place in the list, higher first. 0 = by creation time (newest first).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pos: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

/// Why an item fell into the black hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gone {
    Deleted,
    Expired,
}

/// How long removed and expired items stay in the black hole (restorable) before they are purged.
/// Default black-hole grace period (`HOLE_GRACE`).
pub const GRACE_MS: u64 = 15_000;

/// Whose quota an item counts against: the account that put it in, or everyone without login.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Owner {
    Anon,
    User(String),
}

/// Storage limits in bytes; 0 = no limit.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub total: u64,
    /// Shared by everything put in without login.
    pub anon: u64,
    /// Per account.
    pub user: u64,
}

impl Item {
    /// On its board and not expired.
    pub fn live(&self, now: u64) -> bool {
        self.gone.is_none() && self.expires > now
    }

    pub fn owner(&self) -> Owner {
        self.from.clone().map(Owner::User).unwrap_or(Owner::Anon)
    }

    /// Whose quota it counts against.
    pub fn payer(&self) -> Owner {
        self.payer.clone().unwrap_or_else(|| self.owner())
    }

    /// Sort key: higher is nearer the top.
    pub fn rank(&self) -> f64 {
        if self.pos != 0.0 { self.pos } else { self.created as f64 }
    }

    pub fn lifetime_ms(&self) -> u64 {
        if self.ttl > 0 { self.ttl * 1000 } else { self.expires.saturating_sub(self.created).max(1000) }
    }
}

#[derive(Debug)]
pub enum StoreError {
    Gone,
    Full,
    Io(anyhow::Error),
}

impl From<std::io::Error> for StoreError {
    fn from(e: std::io::Error) -> Self {
        StoreError::Io(e.into())
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn new_id() -> String {
    (0..ID_LEN)
        .map(|_| ID_ALPHABET[rand::random_range(0..ID_ALPHABET.len())] as char)
        .collect()
}

pub fn valid_id(id: &str) -> bool {
    id.len() == ID_LEN && id.bytes().all(|b| ID_ALPHABET.contains(&b))
}

struct Inner {
    items: HashMap<String, Item>,
    /// Bytes of stored items plus bytes reserved by uploads in flight.
    used: u64,
    /// The same, per owner.
    by_owner: HashMap<Owner, u64>,
    /// Files that could not be deleted yet (Windows keeps open files locked).
    doomed: Vec<PathBuf>,
}

impl Inner {
    fn add(&mut self, owner: &Owner, bytes: u64) {
        self.used += bytes;
        *self.by_owner.entry(owner.clone()).or_default() += bytes;
    }

    fn sub(&mut self, owner: &Owner, bytes: u64) {
        self.used = self.used.saturating_sub(bytes);
        if let Some(v) = self.by_owner.get_mut(owner) {
            *v = v.saturating_sub(bytes);
        }
    }
}

pub struct Store {
    dir: PathBuf,
    limits: Limits,
    grace_ms: std::sync::atomic::AtomicU64,
    inner: Mutex<Inner>,
    changes: broadcast::Sender<Board>,
}

impl Store {
    pub fn open(dir: &Path, limits: Limits) -> Result<Arc<Store>> {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        let store = Store {
            dir: dir.to_path_buf(),
            limits,
            grace_ms: std::sync::atomic::AtomicU64::new(GRACE_MS),
            inner: Mutex::new(Inner { items: HashMap::new(), used: 0, by_owner: HashMap::new(), doomed: Vec::new() }),
            changes: broadcast::channel(256).0,
        };
        store.recover()?;
        Ok(Arc::new(store))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// How long items stay in the black hole.
    pub fn set_grace(&self, ms: u64) {
        self.grace_ms.store(ms, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn grace(&self) -> u64 {
        self.grace_ms.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn blob_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{PREFIX}{id}.bin"))
    }
    fn meta_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{PREFIX}{id}.json"))
    }
    pub fn part_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{PREFIX}{id}.part"))
    }

    /// Rebuilds the index from disk and removes leftovers: unfinished uploads, expired items,
    /// blobs without metadata and metadata without blobs.
    fn recover(&self) -> Result<()> {
        let now = now_ms();
        let mut ids: HashMap<String, (bool, bool)> = HashMap::new();
        for entry in std::fs::read_dir(&self.dir).with_context(|| format!("reading {}", self.dir.display()))? {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
            let Some(rest) = name.strip_prefix(PREFIX) else { continue };
            let Some((id, ext)) = rest.split_once('.') else { continue };
            if !valid_id(id) {
                continue;
            }
            match ext {
                "bin" => ids.entry(id.to_string()).or_default().0 = true,
                "json" => ids.entry(id.to_string()).or_default().1 = true,
                "part" => remove_quiet(&path),
                _ => {}
            }
        }
        let mut inner = self.inner.lock().unwrap();
        let mut dropped = 0;
        for (id, (has_bin, has_meta)) in ids {
            let item = has_meta
                .then(|| std::fs::read(self.meta_path(&id)).ok())
                .flatten()
                .and_then(|b| serde_json::from_slice::<Item>(&b).ok());
            match item {
                Some(item) if has_bin && item.live(now) && item.id == id => {
                    inner.add(&item.payer(), item.size);
                    inner.items.insert(id, item);
                }
                _ => {
                    remove_quiet(&self.blob_path(&id));
                    remove_quiet(&self.meta_path(&id));
                    dropped += 1;
                }
            }
        }
        tracing::info!(kept = inner.items.len(), dropped, dir = %self.dir.display(), "storage ready");
        Ok(())
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Board> {
        self.changes.subscribe()
    }

    fn notify(&self, board: &Board) {
        let _ = self.changes.send(board.clone());
    }

    /// Claims `bytes` of the owner's quota (and the total) for an upload. False when it does not fit.
    pub fn reserve(&self, owner: &Owner, bytes: u64) -> bool {
        let mut inner = self.inner.lock().unwrap();
        let limit = match owner {
            Owner::Anon => self.limits.anon,
            Owner::User(_) => self.limits.user,
        };
        let mine = inner.by_owner.get(owner).copied().unwrap_or(0);
        if (limit > 0 && mine + bytes > limit) || (self.limits.total > 0 && inner.used + bytes > self.limits.total) {
            return false;
        }
        inner.add(owner, bytes);
        true
    }

    pub fn release(&self, owner: &Owner, bytes: u64) {
        self.inner.lock().unwrap().sub(owner, bytes);
    }

    /// Turns a finished `.part` file into an item. `reserved` is what the upload claimed.
    pub async fn commit(&self, item: Item, reserved: u64) -> Result<Item> {
        tokio::fs::rename(self.part_path(&item.id), self.blob_path(&item.id)).await?;
        tokio::fs::write(self.meta_path(&item.id), serde_json::to_vec(&item)?).await?;
        {
            let mut inner = self.inner.lock().unwrap();
            let payer = item.payer();
            inner.sub(&payer, reserved);
            inner.add(&payer, item.size);
            inner.items.insert(item.id.clone(), item.clone());
        }
        self.notify(&item.board);
        Ok(item)
    }

    /// A live item.
    pub fn get(&self, id: &str) -> Option<Item> {
        let inner = self.inner.lock().unwrap();
        inner.items.get(id).filter(|i| i.live(now_ms())).cloned()
    }

    /// A live item or one still in the black hole.
    pub fn get_any(&self, id: &str) -> Option<Item> {
        let now = now_ms();
        let inner = self.inner.lock().unwrap();
        inner.items.get(id).filter(|i| i.live(now) || i.gone.is_some()).cloned()
    }

    /// Everything in the black hole, most recent first.
    pub fn fallen(&self) -> Vec<Item> {
        let inner = self.inner.lock().unwrap();
        let mut items: Vec<Item> = inner.items.values().filter(|i| i.gone.is_some()).cloned().collect();
        items.sort_by(|a, b| b.gone_at.cmp(&a.gone_at).then_with(|| a.id.cmp(&b.id)));
        items
    }

    /// Into the black hole (secrets too; a secret that has been read is removed instead).
    pub async fn discard(&self, id: &str, why: Gone) -> Option<Item> {
        // the lock must not live across an await (not Send)
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let item = inner.items.get_mut(id).filter(|i| i.gone.is_none())?;
            item.gone = Some(why);
            item.gone_at = now_ms();
            item.clone()
        };
        if let Ok(json) = serde_json::to_vec(&item) {
            let _ = tokio::fs::write(self.meta_path(id), json).await;
        }
        self.notify(&item.board);
        Some(item)
    }

    /// Back out of the black hole, with a fresh lifetime.
    pub async fn restore(&self, id: &str) -> Result<Option<Item>> {
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let Some(item) = inner.items.get_mut(id).filter(|i| i.gone.is_some()) else { return Ok(None) };
            item.gone = None;
            item.gone_at = 0;
            item.expires = now_ms() + item.lifetime_ms();
            item.clone()
        };
        tokio::fs::write(self.meta_path(id), serde_json::to_vec(&item)?).await?;
        self.notify(&item.board);
        Ok(Some(item))
    }

    pub fn list(&self, board: &Board) -> Vec<Item> {
        let now = now_ms();
        let inner = self.inner.lock().unwrap();
        let mut items: Vec<Item> = inner.items.values().filter(|i| &i.board == board && i.live(now)).cloned().collect();
        items.sort_by(|a, b| b.rank().total_cmp(&a.rank()).then_with(|| a.id.cmp(&b.id)));
        items
    }

    pub fn usage(&self) -> u64 {
        self.inner.lock().unwrap().used
    }

    pub fn usage_of(&self, owner: &Owner) -> u64 {
        self.inner.lock().unwrap().by_owner.get(owner).copied().unwrap_or(0)
    }

    pub async fn remove(&self, id: &str) -> Option<Item> {
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let item = inner.items.remove(id)?;
            inner.sub(&item.payer(), item.size);
            item
        };
        self.delete_files(id);
        self.notify(&item.board);
        Some(item)
    }

    pub async fn move_to(&self, id: &str, to: Board) -> Result<Option<Item>> {
        let (item, from) = {
            let mut inner = self.inner.lock().unwrap();
            let Some(item) = inner.items.get_mut(id) else { return Ok(None) };
            let from = std::mem::replace(&mut item.board, to);
            (item.clone(), from)
        };
        tokio::fs::write(self.meta_path(id), serde_json::to_vec(&item)?).await?;
        self.notify(&from);
        self.notify(&item.board);
        Ok(Some(item))
    }

    /// Copies onto another board, consuming a read-once original unless the caller owns it.
    /// `is_owner` is an identity check, not a comparison of (possibly shared) quota buckets.
    pub async fn copy_to(self: &Arc<Self>, id: &str, to: Board, payer: Owner, is_owner: bool) -> Result<Item, StoreError> {
        let src = self.get(id).ok_or(StoreError::Gone)?;
        let store = Arc::clone(self);
        // Once started, finish or roll back even if the request future is dropped.
        tokio::task::spawn_blocking(move || {
            if !store.reserve(&payer, src.size) {
                return Err(StoreError::Full);
            }
            let mut item = src.clone();
            item.id = new_id();
            item.board = to;
            item.payer = (payer != item.owner()).then(|| payer.clone());
            let from = store.blob_path(&src.id);
            let dest = store.blob_path(&item.id);
            let consume = src.once && !is_owner;
            let result = (|| -> Result<(), StoreError> {
                if std::fs::hard_link(&from, &dest).is_err() {
                    std::fs::copy(&from, &dest)?;
                }
                let json = serde_json::to_vec(&item).map_err(std::io::Error::other)?;
                let mut inner = store.inner.lock().unwrap();
                // A download, delete or another copy may have won while the blob was staged.
                let live = inner.items.get(&src.id).filter(|i| i.live(now_ms()) && i.board == src.board)
                    .ok_or(StoreError::Gone)?;
                if consume {
                    // Retire the recovery record before publishing another recoverable secret.
                    // Stage the new metadata first so a write failure leaves the source intact.
                    std::fs::write(store.part_path(&item.id), json)?;
                    std::fs::remove_file(store.meta_path(&src.id))?;
                    if let Err(e) = std::fs::rename(store.part_path(&item.id), store.meta_path(&item.id)) {
                        std::fs::write(store.meta_path(&src.id), serde_json::to_vec(live).map_err(std::io::Error::other)?)?;
                        return Err(e.into());
                    }
                    inner.items.remove(&src.id);
                    inner.sub(&src.payer(), src.size);
                } else {
                    std::fs::write(store.meta_path(&item.id), json)?;
                }
                inner.items.insert(item.id.clone(), item.clone());
                Ok(())
            })();
            if let Err(e) = result {
                store.delete_files(&item.id);
                remove_quiet(&store.part_path(&item.id));
                store.release(&payer, src.size);
                // A winning consumer may already have unlinked the blob before we staged it.
                return Err(if store.get(&src.id).is_none() { StoreError::Gone } else { e });
            }
            if consume {
                store.delete_files(&src.id);
                store.notify(&src.board);
            }
            store.notify(&item.board);
            Ok(item)
        }).await.map_err(|e| StoreError::Io(e.into()))?
    }

    /// Puts an item between two neighbours on its board (`above` is shown above it). Missing or
    /// foreign neighbours count as the end of the list.
    pub async fn place(&self, id: &str, above: Option<&str>, below: Option<&str>) -> Result<Option<Item>> {
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let Some(board) = inner.items.get(id).map(|i| i.board.clone()) else { return Ok(None) };
            let rank_of = |other: Option<&str>| {
                other.filter(|o| *o != id).and_then(|o| inner.items.get(o)).filter(|i| i.board == board).map(Item::rank)
            };
            let (a, b) = (rank_of(above), rank_of(below));
            let pos = match (a, b) {
                (Some(a), Some(b)) => (a + b) / 2.0,
                (None, Some(b)) => (b + 1.0).max(now_ms() as f64),
                (Some(a), None) => a - 1000.0,
                (None, None) => return Ok(inner.items.get(id).cloned()),
            };
            let item = inner.items.get_mut(id).unwrap();
            item.pos = pos;
            item.clone()
        };
        tokio::fs::write(self.meta_path(id), serde_json::to_vec(&item)?).await?;
        self.notify(&item.board);
        Ok(Some(item))
    }

    /// Shows or hides an item from MCP clients.
    pub async fn set_mcp(&self, id: &str, on: bool) -> Result<Option<Item>> {
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let Some(item) = inner.items.get_mut(id) else { return Ok(None) };
            item.mcp = on;
            item.clone()
        };
        tokio::fs::write(self.meta_path(id), serde_json::to_vec(&item)?).await?;
        self.notify(&item.board);
        Ok(Some(item))
    }

    /// Restarts an item's countdown from its full lifetime.
    pub async fn touch(&self, id: &str) -> Result<Option<Item>> {
        let item = {
            let mut inner = self.inner.lock().unwrap();
            let Some(item) = inner.items.get_mut(id) else { return Ok(None) };
            item.expires = now_ms() + item.lifetime_ms();
            item.clone()
        };
        tokio::fs::write(self.meta_path(id), serde_json::to_vec(&item)?).await?;
        self.notify(&item.board);
        Ok(Some(item))
    }

    fn delete_files(&self, id: &str) {
        for path in [self.meta_path(id), self.blob_path(id)] {
            if let Err(e) = std::fs::remove_file(&path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    self.inner.lock().unwrap().doomed.push(path);
                }
            }
        }
    }

    /// Expired items fall into the black hole; what has been
    /// there longer than the grace period is purged. Also retries deletions that failed earlier.
    pub fn sweep(&self) {
        let now = now_ms();
        let grace = self.grace();
        let (expired, fell, doomed) = {
            let mut inner = self.inner.lock().unwrap();
            let mut fell = Vec::new();
            for item in inner.items.values_mut() {
                if item.gone.is_none() && item.expires <= now {
                    item.gone = Some(Gone::Expired);
                    item.gone_at = now;
                    fell.push(item.clone());
                }
            }
            let ids: Vec<String> = inner
                .items
                .values()
                .filter(|i| i.gone.is_some() && i.gone_at + grace <= now)
                .map(|i| i.id.clone())
                .collect();
            let mut expired = Vec::new();
            for id in ids {
                if let Some(item) = inner.items.remove(&id) {
                    inner.sub(&item.payer(), item.size);
                    expired.push(item);
                }
            }
            (expired, fell, std::mem::take(&mut inner.doomed))
        };
        for item in &fell {
            if let Ok(json) = serde_json::to_vec(item) {
                let _ = std::fs::write(self.meta_path(&item.id), json);
            }
        }
        for path in doomed {
            if let Err(e) = std::fs::remove_file(&path) {
                if e.kind() != std::io::ErrorKind::NotFound {
                    self.inner.lock().unwrap().doomed.push(path);
                }
            }
        }
        for item in &expired {
            tracing::debug!(id = %item.id, "expired");
            self.delete_files(&item.id);
        }
        let boards: std::collections::HashSet<&Board> = expired.iter().chain(&fell).map(|i| &i.board).collect();
        for b in boards {
            self.notify(b);
        }
    }

    pub fn spawn_sweeper(self: &Arc<Self>) {
        let store = Arc::clone(self);
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(1));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tick.tick().await;
                store.sweep();
            }
        });
    }
}

fn remove_quiet(path: &Path) {
    let _ = std::fs::remove_file(path);
}

/// Deletes the `.part` file of an upload unless it was committed.
pub struct PartGuard {
    pub path: PathBuf,
    pub armed: bool,
}

impl Drop for PartGuard {
    fn drop(&mut self) {
        if self.armed {
            remove_quiet(&self.path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, board: Board, expires: u64) -> Item {
        Item {
            id: id.into(),
            board,
            kind: Kind::Text,
            name: "t".into(),
            mime: "text/plain".into(),
            size: 3,
            created: now_ms(),
            expires,
            from: None,
            from_anon: None,
            text: Some("abc".into()),
            title: None,
            ttl: 60,
            once: false,
            mcp: false,
            gone: None,
            gone_at: 0,
            payer: None,
            pos: 0.0,
        }
    }

    #[tokio::test]
    async fn black_hole() {
        let dir = std::env::temp_dir().join(format!("hole-test-{}", new_id()));
        let store = Store::open(&dir, Limits { total: 0, anon: 0, user: 0 }).unwrap();
        store.set_grace(60);
        let put = |text: &str, ttl_ms: u64| {
            let id = new_id();
            assert!(store.reserve(&Owner::Anon, 3));
            std::fs::write(store.part_path(&id), text).unwrap();
            (id.clone(), item(&id, Board::Public, now_ms() + ttl_ms))
        };
        let (a, ia) = put("abc", 60_000);
        store.commit(ia, 3).await.unwrap();
        store.discard(&a, Gone::Deleted).await.unwrap();
        assert!(store.get(&a).is_none() && store.list(&Board::Public).is_empty(), "off the board");
        assert_eq!(store.fallen()[0].gone, Some(Gone::Deleted), "in the hole");
        assert!(store.get_any(&a).is_some(), "still downloadable");
        store.restore(&a).await.unwrap();
        assert!(store.get(&a).is_some(), "restored");

        let (b, ib) = put("abc", 20);
        store.commit(ib, 3).await.unwrap();
        tokio::time::sleep(Duration::from_millis(30)).await;
        store.sweep();
        assert_eq!(store.fallen()[0].gone, Some(Gone::Expired), "expired items fall in");
        tokio::time::sleep(Duration::from_millis(80)).await;
        store.sweep();
        assert!(store.get_any(&b).is_none() && !store.blob_path(&b).exists(), "purged after the grace");
        assert_eq!(store.usage(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn only_one_non_owner_can_copy_a_read_once_item() {
        let dir = std::env::temp_dir().join(format!("hole-test-{}", new_id()));
        let limits = Limits { total: 0, anon: 0, user: 0 };
        let store = Store::open(&dir, limits).unwrap();
        let id = new_id();
        let mut secret = item(&id, Board::Public, now_ms() + 60_000);
        secret.once = true;
        secret.from_anon = Some("uploader".into());
        std::fs::write(store.part_path(&id), b"abc").unwrap();
        store.commit(secret, 0).await.unwrap();

        let own = store.copy_to(&id, Board::Anon("mine".into()), Owner::Anon, true).await.unwrap();
        assert!(store.get(&id).is_some());
        store.remove(&own.id).await.unwrap();

        let payer = Owner::User("reader".into());
        let to = Board::User("reader".into());
        let (a, b) = tokio::join!(store.copy_to(&id, to.clone(), payer.clone(), false),
                                  store.copy_to(&id, to.clone(), payer.clone(), false));
        let copy = match (a, b) {
            (Ok(copy), Err(StoreError::Gone)) | (Err(StoreError::Gone), Ok(copy)) => copy,
            other => panic!("expected one winner: {other:?}"),
        };
        assert!(copy.once);
        assert!(store.get_any(&id).is_none());
        assert_eq!(store.usage_of(&Owner::Anon), 0);
        assert_eq!(store.usage_of(&payer), 3);
        assert_eq!(store.usage(), 3);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        drop(store);
        let store = Store::open(&dir, limits).unwrap();
        assert!(store.get_any(&id).is_none());
        assert_eq!(store.list(&to)[0].id, copy.id);
        assert_eq!(std::fs::read(store.blob_path(&copy.id)).unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn quotas() {
        let dir = std::env::temp_dir().join(format!("hole-test-{}", new_id()));
        let store = Store::open(&dir, Limits { total: 0, anon: 10, user: 20 }).unwrap();
        let (max, ann) = (Owner::User("max".into()), Owner::User("ann".into()));
        assert!(store.reserve(&Owner::Anon, 10));
        assert!(!store.reserve(&Owner::Anon, 1), "anonymous share is full");
        assert!(store.reserve(&max, 20));
        assert!(!store.reserve(&max, 1), "max is full");
        assert!(store.reserve(&ann, 20), "ann has her own");
        store.release(&Owner::Anon, 10);
        assert!(store.reserve(&Owner::Anon, 5));
        assert_eq!(store.usage_of(&max), 20);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn lifecycle() {
        let dir = std::env::temp_dir().join(format!("hole-test-{}", new_id()));
        let limits = Limits { total: 100, anon: 0, user: 0 };
        let store = Store::open(&dir, limits).unwrap();
        store.set_grace(0); // no black hole wait here
        // a foreign file must survive
        std::fs::write(dir.join("keep.txt"), "x").unwrap();

        let id = new_id();
        assert!(store.reserve(&Owner::Anon, 3));
        std::fs::write(store.part_path(&id), "abc").unwrap();
        store.commit(item(&id, Board::Public, now_ms() + 60_000), 3).await.unwrap();
        assert_eq!(store.list(&Board::Public).len(), 1);
        assert_eq!(store.usage(), 3);

        store.move_to(&id, Board::User("max".into())).await.unwrap();
        assert!(store.list(&Board::Public).is_empty());
        assert_eq!(store.list(&Board::User("max".into())).len(), 1);

        // restart keeps live items
        drop(store);
        let store = Store::open(&dir, limits).unwrap();
        store.set_grace(0);
        assert_eq!(store.get(&id).unwrap().board, Board::User("max".into()));

        // expiry deletes files
        let id2 = new_id();
        assert!(store.reserve(&Owner::Anon, 3));
        std::fs::write(store.part_path(&id2), "abc").unwrap();
        store.commit(item(&id2, Board::Public, now_ms() + 50), 3).await.unwrap();
        tokio::time::sleep(Duration::from_millis(80)).await;
        store.sweep();
        assert!(store.get(&id2).is_none());
        assert!(!store.blob_path(&id2).exists());

        // order: put the older item above the newer one
        let id3 = new_id();
        assert!(store.reserve(&Owner::Anon, 3));
        std::fs::write(store.part_path(&id3), "abc").unwrap();
        let mut third = item(&id3, Board::User("max".into()), now_ms() + 60_000);
        third.created += 10;
        store.commit(third, 3).await.unwrap();
        let board = Board::User("max".into());
        assert_eq!(store.list(&board)[0].id, id3);
        store.place(&id, None, Some(&id3)).await.unwrap();
        assert_eq!(store.list(&board)[0].id, id);
        store.place(&id, Some(&id3), None).await.unwrap();
        assert_eq!(store.list(&board)[1].id, id);
        store.remove(&id3).await.unwrap();

        // copy and timer reset
        let copy = store.copy_to(&id, Board::Public, Owner::Anon, false).await.unwrap();
        assert_eq!(std::fs::read(store.blob_path(&copy.id)).unwrap(), b"abc");
        assert_eq!(store.usage(), 6);
        let before = store.get(&id).unwrap().expires;
        tokio::time::sleep(Duration::from_millis(5)).await;
        assert!(store.touch(&id).await.unwrap().unwrap().expires > before);
        store.remove(&copy.id).await.unwrap();

        assert!(!store.reserve(&Owner::Anon, 98), "quota");
        store.remove(&id).await.unwrap();
        assert_eq!(store.usage(), 0);
        assert!(dir.join("keep.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
