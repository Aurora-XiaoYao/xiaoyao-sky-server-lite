# Pairing with the UDP server

[Docs](../README.md) › UDP pairing

This repository's Rust server handles **TCP/HTTP (including WebSocket)**: accounts, login, sessions, friends, chat, shops/quests, content hot-loading and the `game_uri` response telling clients where to connect for multiplayer.

Real-time room synchronization (roster, movement, player state, level data, in-room messages) lives in a separate repository:

- **[xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp)**: pure-Rust, ENet-compatible 8-player-room UDP multiplayer foundation (GPL-3.0, with protocol adapter hooks, local control plane, load test and template example).

The two repositories remain separate and keep their own licenses. They do not merge code; at runtime the HTTP server returns the UDP address and clients connect to the UDP server directly.

## Architecture

```text
client ──HTTP/WebSocket──> this server (Rust, default :5557)
   │                              │
   │                        returns game_uri
   │                              ▼
   └──────────UDP/ENet──────> xiaoyao-sky-udp (default UDP :5413 or public :27110)
```

- Login, profiles, friends, chat, shops and events use this repository's HTTP/WS endpoints.
- In-game rooms, movement, player state and level data use `xiaoyao-sky-udp`.
- No extra database or plugin is needed between them; just set `game_uri` correctly.

## Local setup

1. Start this repository's server (`xy-sky-server.exe` on Windows, `./xy-sky-server` on Linux) and confirm:

   ```bash
   curl http://127.0.0.1:5557/
   # {"result":"ok"}
   ```

2. Get and start the UDP server (either way):

   - Download the archive for your platform from [xiaoyao-sky-udp Releases](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp/releases) and run it;
   - Or build from source:

     ```bash
     git clone https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp.git
     cd xiaoyao-sky-udp
     cargo build --release
     ./target/release/xiaoyao-sky-udp --host 0.0.0.0 --port 5413
     ```

   Add `--auto-checksum` if the same port should accept both standard CRC32 peers and checksum-less peers. Default mode requires CRC32.

3. Point this server's multiplayer address at the UDP server:

   - `config/config.json`:

     ```json
     "game_uri": "127.0.0.1:5413"
     ```

   - `config/versions.json`: change each version's `"game_uri"` to `"127.0.0.1:5413"` (the template ships `127.0.0.1:27110` placeholders). Different client versions can point at different UDP instances if needed.

   `versions.json` is hot-reloaded by mtime; restart this server after changing `config/config.json`.

4. Connect a client: HTTP/WS talks to this server, and the game connects to the UDP server using `game_uri`.

5. Quick checks:

   - `curl http://127.0.0.1:5557/` returns `{"result":"ok"}`;
   - the UDP server's legacy control port defaults to UDP port + 1000 (5413 → 6413); sending `PING` should return `PONG`;
   - two clients in the same room should see each other, move and chat.

## Public deployment

Serve HTTP/WS behind HTTPS/reverse proxy as usual (443 or 5557). UDP does not go through the HTTP proxy; expose one public UDP port. Two common layouts:

### Option A: UDP server listens directly on the public port

```bash
./xiaoyao-sky-udp --host 0.0.0.0 --port 27110 --auto-checksum
```

Set `game_uri` to `your.domain.or.ip:27110` and allow UDP 27110 in the firewall/security group.

### Option B: use this server's optional UDP router

If your build supports `--udp-router`, let this server listen on public 27110 and forward to a local backend:

```text
--udp-router 0.0.0.0:27110 --udp-std 127.0.0.1:27108 --udp-025 127.0.0.1:27108
```

Run the UDP backend locally on 27108 with per-peer checksum detection:

```bash
./xiaoyao-sky-udp --host 0.0.0.0 --port 27108 --auto-checksum
```

Set `game_uri` to `your.domain.or.ip:27110`. Only the router port is public. If your build has no UDP router support, use Option A or forward public UDP to the backend with your firewall/port forwarder.

## Example ports

| Purpose | Protocol | Example | Notes |
| --- | --- | --- | --- |
| Game HTTP / WebSocket (accounts, chat, `game_uri`) | TCP | 5557 (or 443 behind proxy) | This repository |
| Public UDP entry | UDP | 27110 | Option A: UDP server listens here; Option B: this server's UDP router listens here |
| Local UDP backend | UDP | 5413 or 127.0.0.1:27108 | Option B can bind loopback only |
| UDP compatibility control port | TCP | UDP port + 1000 | Loopback by default; `PING` and local controls |

Ports are examples only; whatever you choose must match `game_uri` and your firewall rules.

## Client adapters and checksum

- `xiaoyao-sky-udp` registers only the generic adapter by default (standard legacy/token frame headers and a fingerprint-free generic join layout). If specific client versions need version fingerprints, roster ordering or state-sync rules, implement a `VersionAdapter` as described in the UDP repository's `docs/ADAPTERS.md` and ship it in your own adapter crate/binary. This repository's `versions.json` only controls HTTP/content/`game_uri` and does not adapt UDP framing.
- UDP requires ENet CRC32 checksums by default. Start it with `--auto-checksum` to accept both CRC32 and checksum-less peers on one listener, or `--no-checksum` to disable checksums for the whole listener.
- Peers with different adapter profile `family` values never share rooms, even on the same UDP port.

## Licenses

- This repository's content: MITNC-1.0 (see `LICENSE`); release binaries: see `EULA.txt`.
- `xiaoyao-sky-udp`: GPL-3.0 (see that repository's `LICENSE`).

The two repositories are independent; follow each project's license when using them.
