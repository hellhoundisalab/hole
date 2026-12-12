//! Settings: defaults, overlaid by the config file, overlaid by `HOLE_*` environment variables.

use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use toml::Table;

#[derive(Clone, Debug)]
pub struct OidcConfig {
    pub issuer: String,
    pub client_id: String,
    pub client_secret: Option<String>,
    pub scopes: Vec<String>,
    /// Claim that names the user (falls back to the userinfo endpoint, then `sub`).
    pub user_claim: String,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    /// Folder that holds the blobs. `None` until set by env, file or the setup page.
    pub storage: Option<PathBuf>,
    /// Folder for the config file, session key and known users.
    pub data_dir: PathBuf,
    pub config_file: PathBuf,
    /// Origin used in QR codes and the OIDC redirect, e.g. `https://hole.example.com`.
    /// When unset it is derived from the request (`X-Forwarded-*` / `Host`).
    pub public_url: Option<String>,
    pub name: String,
    pub max_size: u64,
    /// Hard cap on everything stored (0 = none).
    pub max_total: u64,
    /// Shared by everything put in without login (0 = none).
    pub anon_quota: u64,
    /// Per account (0 = none).
    pub user_quota: u64,
    /// Allowed lifetimes in seconds, ascending; the last one is the maximum.
    pub ttls: Vec<u64>,
    /// Lifetimes for logged-in accounts (same form).
    pub user_ttls: Vec<u64>,
    pub public_board: bool,
    pub oidc: Option<OidcConfig>,
    /// Trust this header as the user name (only behind a proxy that sets it, e.g. `Remote-User`).
    pub auth_header: Option<String>,
    pub secret: Option<String>,
    /// Serve the MCP endpoint at /mcp.
    pub mcp: bool,
    /// Seconds a removed or expired item stays in the black hole (at most 60).
    pub grace: u64,
}

impl Config {
    pub fn max_ttl(&self) -> u64 {
        *self.ttls.last().unwrap_or(&300)
    }

    pub fn ttls_for(&self, logged_in: bool) -> &[u64] {
        if logged_in { &self.user_ttls } else { &self.ttls }
    }

    pub fn auth_enabled(&self) -> bool {
        self.oidc.is_some() || self.auth_header.is_some()
    }

    pub fn load() -> Result<Config> {
        let data_dir = env("DATA_DIR").map(PathBuf::from).unwrap_or_else(default_data_dir);
        let config_file = arg_config()
            .or_else(|| env("CONFIG").map(PathBuf::from))
            .unwrap_or_else(|| data_dir.join("hole.toml"));

        let file = read_table(&config_file)?;
        let get = |key: &str| -> Option<String> {
            env(&key.to_uppercase()).or_else(|| {
                file.get(key).map(|v| match v {
                    toml::Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
            })
        };

        let bind = get("bind").unwrap_or_else(|| "0.0.0.0:8080".into());
        let bind = bind.parse().with_context(|| format!("bad bind address {bind:?}"))?;

        let max_size = parse_size(&get("max_size").unwrap_or_else(|| "1G".into()))?;
        let max_total = parse_size(&get("max_total").unwrap_or_else(|| "0".into()))?;
        let anon_quota = parse_size(&get("anon_quota").unwrap_or_else(|| "10G".into()))?;
        let user_quota = parse_size(&get("user_quota").unwrap_or_else(|| "10G".into()))?;

        let ttls = parse_ttls(&get("ttls").unwrap_or_else(|| "1m,2m,5m".into()))?;
        let user_ttls = parse_ttls(&get("user_ttls").unwrap_or_else(|| "1m,2m,5m,1h".into()))?;

        let oidc = match get("oidc_issuer") {
            Some(issuer) => Some(OidcConfig {
                issuer: issuer.trim_end_matches('/').to_string(),
                client_id: get("oidc_client_id").unwrap_or_else(|| "hole".into()),
                client_secret: match env("OIDC_CLIENT_SECRET_FILE") {
                    Some(path) => Some(
                        std::fs::read_to_string(&path)
                            .with_context(|| format!("reading {path}"))?
                            .trim()
                            .to_string(),
                    ),
                    None => get("oidc_client_secret"),
                },
                scopes: get("oidc_scopes")
                    .unwrap_or_else(|| "openid profile".into())
                    .split([' ', ','])
                    .filter(|s| !s.is_empty() && *s != "openid")
                    .map(String::from)
                    .collect(),
                user_claim: get("oidc_user_claim").unwrap_or_else(|| "preferred_username".into()),
            }),
            None => None,
        };

        Ok(Config {
            bind,
            storage: get("storage").filter(|s| !s.is_empty()).map(PathBuf::from),
            data_dir,
            config_file,
            public_url: get("public_url").map(|s| s.trim_end_matches('/').to_string()),
            name: get("name").unwrap_or_else(|| "hole".into()),
            max_size,
            max_total,
            anon_quota,
            user_quota,
            ttls,
            user_ttls,
            public_board: get("public").map(|v| parse_bool(&v)).unwrap_or(true),
            oidc,
            auth_header: get("auth_header").filter(|s| !s.is_empty()),
            secret: get("secret").filter(|s| !s.is_empty()),
            mcp: get("mcp").map(|v| parse_bool(&v)).unwrap_or(false),
            grace: parse_duration(&get("grace").unwrap_or_else(|| "15s".into()))?.min(60),
        })
    }

    /// Writes `storage` into the config file, keeping whatever else is there.
    pub fn save_storage(&self, storage: &Path) -> Result<()> {
        let mut table = read_table(&self.config_file)?;
        table.insert("storage".into(), storage.to_string_lossy().into_owned().into());
        if let Some(dir) = self.config_file.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        std::fs::write(&self.config_file, toml::to_string(&table)?)
            .with_context(|| format!("writing {}", self.config_file.display()))
    }
}

fn parse_ttls(list: &str) -> Result<Vec<u64>> {
    let mut ttls = list.split(',').map(|s| parse_duration(s.trim())).collect::<Result<Vec<_>>>()?;
    ttls.sort_unstable();
    ttls.dedup();
    if ttls.is_empty() || ttls[0] == 0 {
        bail!("lifetimes must be positive durations: {list:?}");
    }
    Ok(ttls)
}

fn env(key: &str) -> Option<String> {
    std::env::var(format!("HOLE_{key}")).ok().filter(|v| !v.is_empty())
}

fn arg_config() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--config" || a == "-c" {
            return args.next().map(PathBuf::from);
        }
        if let Some(v) = a.strip_prefix("--config=") {
            return Some(PathBuf::from(v));
        }
    }
    None
}

fn default_data_dir() -> PathBuf {
    dirs::config_dir().map(|d| d.join("hole")).unwrap_or_else(|| PathBuf::from("hole-data"))
}

fn read_table(path: &Path) -> Result<Table> {
    match std::fs::read_to_string(path) {
        Ok(s) => s.parse::<Table>().with_context(|| format!("parsing {}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Table::new()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

fn parse_bool(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on")
}

/// `1G`, `512M`, `100k`, `1048576`, `1.5GB`, `1GiB` (binary units).
pub fn parse_size(s: &str) -> Result<u64> {
    let s = s.trim().to_ascii_lowercase();
    let s = s.trim_end_matches("ib").trim_end_matches('b');
    let (num, mul) = match s.chars().last() {
        Some('k') => (&s[..s.len() - 1], 1u64 << 10),
        Some('m') => (&s[..s.len() - 1], 1 << 20),
        Some('g') => (&s[..s.len() - 1], 1 << 30),
        Some('t') => (&s[..s.len() - 1], 1 << 40),
        _ => (s, 1),
    };
    let n: f64 = num.trim().parse().with_context(|| format!("bad size {s:?}"))?;
    Ok((n * mul as f64) as u64)
}

/// `90`, `90s`, `5m`, `1h` → seconds.
pub fn parse_duration(s: &str) -> Result<u64> {
    let s = s.trim().to_ascii_lowercase();
    let (num, mul) = match s.chars().last() {
        Some('s') => (&s[..s.len() - 1], 1),
        Some('m') => (&s[..s.len() - 1], 60),
        Some('h') => (&s[..s.len() - 1], 3600),
        _ => (s.as_str(), 1),
    };
    let n: u64 = num.trim().parse().with_context(|| format!("bad duration {s:?}"))?;
    Ok(n * mul)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("1G").unwrap(), 1 << 30);
        assert_eq!(parse_size("1GiB").unwrap(), 1 << 30);
        assert_eq!(parse_size("512mb").unwrap(), 512 << 20);
        assert_eq!(parse_size("100").unwrap(), 100);
        assert_eq!(parse_size("1.5k").unwrap(), 1536);
    }

    #[test]
    fn durations() {
        assert_eq!(parse_duration("5m").unwrap(), 300);
        assert_eq!(parse_duration("90").unwrap(), 90);
        assert_eq!(parse_duration("30s").unwrap(), 30);
    }
}
