# hole

A LAN drop box. Open the page on any device, drop text or files in, grab them on another
device. Every item vanishes after at most a few minutes (1, 2 or 5 by default). No login needed
for the public board; with OIDC each account also gets its own board and can send items to
other accounts.

One Rust binary (axum), the page embedded, no database: items are plain files plus a small JSON
sidecar in a storage folder, and the index is rebuilt from them on start.

![hole on a wide screen: personal board left, public board right, the black hole at the bottom](docs/screenshot.png)

- Everyone has a personal board and sees the public one. Wide screens show both side by side
  (personal left, public right); narrow screens show one, with a switch at the top.
- Without login the personal board belongs to the browser (a long-lived cookie): it survives
  reloads and closing the tab, and comes back in the same browser. Clearing cookies or closing a
  private window loses it; its items just expire.
- With OIDC login the personal board belongs to the account, follows you to every device, and
  allows longer lifetimes (1 hour by default) and sending items to other accounts. Incognito (in
  the bar, or `a`) switches to this browser's own board without logging out.
- Type and press Enter (Shift+Enter for a new line): the item pops to the front between the two
  boards. ← (or Enter again) sends it to the personal board, → to the public one; 1-4 change the
  lifetime. Pasted files and the file picker work the same way; dragged files land on the half
  they are dropped on. On narrow screens Enter sends to the board on screen.
- "+" box at the top of each pane adds files there. Up to 1 GB per item (configurable), streamed
  to disk, with progress and cancel.
- Drag items to reorder them (the order is kept on the server), or to the other pane (a marker
  shows where they land), or use an item's arrow: your own items move, anyone else's are copied.
- Select several with Ctrl/Cmd-click, Shift-click, Shift+arrows or Ctrl+A: dragging, moving,
  copying, restarting, deleting and downloading then apply to all of them (a bar at the bottom
  has the buttons).
- Dragging an item out of the browser saves it as a file (Chrome and Edge, to Explorer, Finder or
  the desktop). Other browsers and phone home screens do not let a page do that.
- Secret mode (lock in the bar, or `h`): typing is hidden, an optional title says what the secret
  is, and new items are read-once: the first download, view or copy by someone else deletes them
  (the uploader may check their own as often as they like). Lists show only the title; previews
  and the link page keep it masked until tapped (or `h`). Deleted or expired secrets fall into the
  black hole like anything else (still masked); a secret that has been read is gone at once.
  A `HEAD` request checks the link without consuming it. For other readers, partial downloads
  (`Range`) are rejected without consuming the link. A full read consumes it before the response
  is sent, even if the transfer disconnects. MCP returning just a link is not a read.
- Custom lifetimes for accounts: double-click a lifetime (or press its number twice) for a dial;
  drag the ring, scroll, use the arrows or type minutes, Enter to use it, Esc to leave it.
- The black hole (bottom centre): deleted and expired items fall in and can be brought back for
  15 seconds (`HOLE_GRACE`, up to 60) before they are gone for good. You only ever see your own board's items there, public
  items that expired, and public items you deleted yourself. `↓ ↓` (or `↓` past the last item)
  jumps in; `←→` pick, `Space` preview, `⏎` bring back, `d d d` / `Del` (or the bin button) purges
  now. Quiet when empty, a glittering galaxy when something is falling, glowing while selected.
- Notifications (bell, or `n`; off by default): a chime and a system notification when something
  lands on your personal board while the tab is in the background.
- Phones: long-press selects (then taps add), swipe left deletes, swipe right sends the item to
  the other board.
- Installable (Chrome/Edge/Android "Install app", Safari "Add to Home Screen"). On Android the
  installed app is a share target: Share -> hole puts files and text on your personal board. On
  iPhone, a Shortcut with "Get contents of URL" (POST to `/?ttl=5m` for text, PUT to `/<name>` for
  a file) does the same for the public board.
- Footer: storage and MCP health (accent = fine, red = enabled but failing, muted = off) and the
  version; hover for details such as your quota and when your MCP token was last used.
- Countdown ring per item; click it to restart the timer. The lists update live on every open
  device (server-sent events).
- Click an item's icon (or Space) for a preview: text (also text files of any type), images,
  audio, video.
- QR code per item for phones. Text items open as a page with a copy button; files download.
- Keyboard first: `?` lists every shortcut, and every button shows what it does and its key when
  you hover over it.
- Range requests, so big downloads can resume.
- Light/dark (follows the system, toggle in the bar), Material 3 colours, glyphs instead of words.
- curl: `curl -T file.zip https://hole.example.com/` prints a link; `echo hi | curl --data-binary @- https://hole.example.com/`.

### Shortcuts

| Where | Keys |
|---|---|
| text box | `⏎` drop it · `⏎ ⏎` to personal · `⇧⏎` new line · `↓` on the last line: to the items · `Esc` leave |
| black hole | `↓ ↓` jump in · `←→` pick · `Space` preview · `⏎` bring back · `d d d` / `Del` purge now · `↑`/`Esc` back out |
| secret mode | `↓` (or `→` at the end of the title): to the secret · `↑` on its first line (or `←` at its start): back to the title |
| lifetime dial | number twice or double-click opens · `←→↑↓` / wheel / drag / digits · `⏎` use · `Esc` leave |
| dropping | `←` personal · `→` public · `1`-`4` lifetime · `/` edit the text (`Esc` or `⏎` end it, `⇧⏎` new line) · `Esc` back |
| selection | `Ctrl`/`Cmd`-click toggle · `⇧`-click range · `⇧↑↓` extend · `Ctrl A` whole pane · `Esc` clear · the item keys below act on all of it |
| items | `↑↓` pick · `←→` other pane · `⏎` copy text / download · `Space` preview on/off · `c` copy to the other pane · `m` move there (own items) · `d d` / `⌫` / `Del` delete (into the black hole) · `d d d` purge now · `r` restart timer · `q` QR · `l` copy link · `s` send to someone |
| anywhere | `/` type · `o` add files · `[` `]` add to personal / public · `1`-`4` lifetime · `t` theme · `a` incognito · `?` help |

## Run

```bash
docker build -t hole .
docker run -d --name hole -p 8080:8080 -v hole-data:/data -v hole-config:/config hole
```

Open http://localhost:8080 — the first visit asks for the storage folder (`/data` in the
container) and saves it to `/config/hole.toml`. Set `HOLE_STORAGE` to skip that page.

Without Docker: `cargo run --release`, then open http://localhost:8080. The config file lives in
the OS config folder (`%APPDATA%\hole\hole.toml`, `~/.config/hole/hole.toml`,
`~/Library/Application Support/hole/hole.toml`). `hole --help` lists every setting.

See [`deploy/compose.yml`](deploy/compose.yml) for a compose file with OIDC.

## Settings

Environment variables win over the config file (`hole.toml`, same names in lower case without
the `HOLE_` prefix, e.g. `storage = "/data"`).

| Variable | Default | |
|---|---|---|
| `HOLE_STORAGE` | (setup page) | Folder for the items. Local, a mounted NAS share, or `\\server\share\hole` on Windows. Only `hole-*` files in it are ever touched. |
| `HOLE_BIND` | `0.0.0.0:8080` | |
| `HOLE_PUBLIC_URL` | from request | External origin, e.g. `https://hole.example.com`. Used in QR codes, curl replies and the OIDC redirect. |
| `HOLE_NAME` | `hole` | Page title. |
| `HOLE_MAX_SIZE` | `1G` | Per item. |
| `HOLE_ANON_QUOTA` | `10G` | Shared by everything put in without login (anonymous boards and their public drops). |
| `HOLE_USER_QUOTA` | `10G` | Per account, wherever its items are. Items count against whoever put them in, copies included. |
| `HOLE_MAX_TOTAL` | `0` | Optional hard cap on everything (0 = none). |
| `HOLE_TTLS` | `1m,2m,5m` | Lifetimes to choose from without login; the last one is the maximum. |
| `HOLE_USER_TTLS` | `1m,2m,5m,1h` | Lifetimes for logged-in accounts. |
| `HOLE_GRACE` | `15s` | How long removed and expired items wait in the black hole before they are gone for good (at most `60s`). |
| `HOLE_PUBLIC` | `true` | `false` hides the no-login board (then everything needs a login). |
| `HOLE_DATA_DIR` | OS config dir | Config file, session key (`session.key`), known accounts (`users.json`). `/config` in the image. |
| `HOLE_OIDC_ISSUER` | | Turns on OIDC login, e.g. `https://auth.example.com`. |
| `HOLE_OIDC_CLIENT_ID` | `hole` | |
| `HOLE_OIDC_CLIENT_SECRET` / `_FILE` | | |
| `HOLE_OIDC_SCOPES` | `openid profile` | |
| `HOLE_OIDC_USER_CLAIM` | `preferred_username` | Or `email`, `name`, `sub`. Read from the ID token, then from userinfo, else `sub`. |
| `HOLE_AUTH_HEADER` | | Alternative to OIDC: trust this header as the user name (e.g. `Remote-User` from a forward-auth proxy). Only when nothing else can reach the app. |
| `HOLE_MCP` | `false` | Serve an MCP endpoint at `/mcp` (see below). |
| `HOLE_SECRET` | random | Seed for the cookie key; by default a random key is kept in `session.key`. |
| `HOLE_LOG` | `hole=info` | `tracing` filter. |

### NAS storage

Point `HOLE_STORAGE` at a mounted share. With Docker, mount it as a volume:

```yaml
volumes:
  nas-hole:
    driver: local
    driver_opts:
      type: cifs
      device: //nas/share/hole
      o: "username=hole,password=...,uid=10001,gid=10001,vers=3.0"
```

The container runs as uid 10001; named volumes get the right owner automatically, bind mounts
need `chown 10001:10001`.

## OIDC with Authelia

Client in Authelia's `configuration.yml`:

```yaml
- client_id: 'hole'
  client_name: 'hole'
  client_secret: '$pbkdf2-sha512$...'      # digest of the secret given to hole
  public: false
  authorization_policy: 'one_factor'
  consent_mode: 'implicit'
  require_pkce: true
  pkce_challenge_method: 'S256'
  redirect_uris:
    - 'https://hole.example.com/auth/callback'
  scopes: ['openid', 'profile']
  response_types: ['code']
  grant_types: ['authorization_code']
  access_token_signed_response_alg: 'none'
  userinfo_signed_response_alg: 'none'
  token_endpoint_auth_method: 'client_secret_basic'
```

Authelia 4.39+ keeps `preferred_username` out of the ID token; hole reads it from userinfo.
Do not put the page behind `forward_auth`: the public board must stay reachable without login.

An account appears in other people's "send to" list after its first login.

## MCP

With `HOLE_MCP=true`, `/mcp` is an MCP server (Streamable HTTP, JSON replies), so agents can
drop and pick up items too. Tools: `hole_list`, `hole_read` (text as text, images as images,
anything else as its link), `hole_put_text`, `hole_put_file` (base64), `hole_send` (move/copy),
`hole_restart`, `hole_delete`.

- Without a token it reaches the public board only:
  `claude mcp add --transport http hole https://hole.example.com/mcp`
- With an account's token it also reaches that account's personal board, but only the items the
  owner made visible to MCP (the MCP button on each personal item, or `v`); what the client puts
  there itself stays visible to it. It can also send to other accounts. Log in, open the console (`>_`) and create the token there; it is shown once,
  only its hash is stored, and a new one replaces the old. Then:
  `claude mcp add --transport http hole https://hole.example.com/mcp --header "Authorization: Bearer <token>"`
- MCP's own OAuth flow would need dynamic client registration, which Authelia does not offer;
  per-account tokens are the simple, revocable alternative.
- Requests with a browser `Origin` from another site are refused (DNS-rebinding guard).

## Security model

Made for a home LAN:

- The public board is open to everyone who can reach the page: anyone can add and download there;
  only whoever put an item in can delete or move it (others can copy it).
- Item links (`/i/<id>`, 80 random bits) work without login, also for items on a personal board.
  A personal board hides the listing; anyone holding a link can fetch the item until it expires.
- A browser's own board is keyed by a random 160-bit value in an encrypted cookie; other people
  only ever see a hash of it (to tell own items from others').
  That is what makes QR codes work on a phone that is not logged in.
- Downloads are served as attachments with `nosniff` and a sandbox CSP, so an uploaded HTML or
  SVG file cannot run script on the page's origin. Images, audio, video and plain text may
  display inline.
- The first-run setup page is open to anyone until a storage folder is chosen. Set
  `HOLE_STORAGE` when the machine is reachable by others.

## Development

```bash
cargo test
HOLE_STORAGE=./tmp-data cargo run
```

`src/store.rs` (files, index, expiry), `src/web.rs` (routes, uploads, downloads, setup page),
`src/auth.rs` (OIDC, sessions), `src/config.rs`, `web/` (page, script, styles; embedded at build
time).

`src/api_tests.rs` drives the real router end to end (uploads, boards, rights, quotas, read-once,
MCP, share target); GitHub Actions runs the tests on pushes and pull requests.

To try everything with logins in Docker (mock identity provider, MCP on), no setup:

```bash
docker compose -f deploy/compose.test.yml up --build
```

Then open http://localhost:8099 and log in with any name. Or without Docker, run a mock provider
and log in with any user name:

```bash
docker run -d -p 127.0.0.1:8098:8080 ghcr.io/navikt/mock-oauth2-server:2.1.10
HOLE_STORAGE=./tmp-data HOLE_OIDC_ISSUER=http://127.0.0.1:8098/default HOLE_OIDC_CLIENT_SECRET=x cargo run
```

(The mock form takes `{"preferred_username": "alice"}` as claims.)

## License

Hole is distributed under the [MIT License](LICENSE).

*I built Hole for my homelab. I wanted local sharing between devices with different OS to be a bit easier, some kind of a short-lived multi-device clipboard. It’s vibe-coded, but I make the decisions, check the results myself, and use it at home.*
