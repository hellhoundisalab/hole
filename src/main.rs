//! hole: a LAN drop box for text and files that vanish after a few minutes.

#[cfg(test)]
mod api_tests;
mod auth;
mod config;
mod mcp;
mod store;
mod web;

use tracing_subscriber::EnvFilter;

const HELP: &str = "\
hole — LAN drop box for text and files that vanish after a few minutes

usage: hole [--config FILE]

Settings come from HOLE_* environment variables, else from the config file
(default: <data dir>/hole.toml, keys in lower case without the HOLE_ prefix).

  HOLE_STORAGE          folder for the items (local, mounted NAS share, \\\\server\\share on Windows);
                        when unset the first visit shows a setup page that saves it to the config file
  HOLE_BIND             listen address                          [0.0.0.0:8080]
  HOLE_DATA_DIR         config file, session key, known users   [OS config dir]/hole
  HOLE_CONFIG           config file path                        [<data dir>/hole.toml]
  HOLE_PUBLIC_URL       external origin for QR codes and OIDC, e.g. https://hole.example.com
  HOLE_NAME             page title                              [hole]
  HOLE_MAX_SIZE         max item size                           [1G]
  HOLE_ANON_QUOTA       shared by everything put in without login [10G]
  HOLE_USER_QUOTA       per account                             [10G]
  HOLE_MAX_TOTAL        hard cap on everything, 0 = none        [0]
  HOLE_TTLS             lifetimes without login, last is the max [1m,2m,5m]
  HOLE_USER_TTLS        lifetimes for logged-in accounts       [1m,2m,5m,1h]
  HOLE_PUBLIC           keep the no-login public board          [true]
  HOLE_OIDC_ISSUER      enable OIDC login (per-user boards), e.g. https://auth.example.com
  HOLE_OIDC_CLIENT_ID                                           [hole]
  HOLE_OIDC_CLIENT_SECRET / HOLE_OIDC_CLIENT_SECRET_FILE
  HOLE_OIDC_SCOPES                                              [openid profile]
  HOLE_OIDC_USER_CLAIM  preferred_username | email | name | sub [preferred_username]
  HOLE_AUTH_HEADER      trust this header as the user name (e.g. Remote-User), only behind a proxy
  HOLE_GRACE            how long removed items wait in the black hole, max 60s [15s]
  HOLE_MCP              serve an MCP endpoint at /mcp (public board; accounts' tokens add theirs) [false]
  HOLE_SECRET           cookie key seed (default: random, kept in <data dir>/session.key)
  HOLE_LOG              log filter                              [hole=info]
";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{HELP}");
        return Ok(());
    }
    if args.iter().any(|a| a == "-V" || a == "--version") {
        println!("hole {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--healthcheck") {
        let ok = healthcheck().await.unwrap_or(false);
        std::process::exit(if ok { 0 } else { 1 });
    }
    tracing_subscriber::fmt()
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stdout()))
        .with_env_filter(
            EnvFilter::try_from_env("HOLE_LOG").unwrap_or_else(|_| EnvFilter::new("hole=info,tower_http=warn")),
        )
        .init();

    loop {
        let cfg = config::Config::load()?;
        match cfg.storage.clone() {
            Some(dir) => return web::serve(cfg, dir).await,
            None => web::serve_setup(cfg).await?,
        }
    }
}

/// `hole --healthcheck`: for container health checks in images without curl.
async fn healthcheck() -> anyhow::Result<bool> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut addr = config::Config::load()?.bind;
    if addr.ip().is_unspecified() {
        addr.set_ip(if addr.is_ipv4() { [127, 0, 0, 1].into() } else { std::net::Ipv6Addr::LOCALHOST.into() });
    }
    let fut = async {
        let mut s = tokio::net::TcpStream::connect(addr).await?;
        s.write_all(b"GET /healthz HTTP/1.0\r\nHost: localhost\r\n\r\n").await?;
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).await?;
        anyhow::Ok(buf.starts_with(b"HTTP/1.0 200") || buf.starts_with(b"HTTP/1.1 200"))
    };
    Ok(tokio::time::timeout(std::time::Duration::from_secs(4), fut).await??)
}
