<h1 align="center">XiaoYao Sky Server · Rust Public Lite</h1>

<p align="center">
  A Rust game server for <em>Sky: Children of the Light</em>
  <br>
  <sub>The source is not public. This repo holds the config, static data, docs and release notes.</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.98-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/HTTP-Axum%200.8-6f42c1?style=flat-square" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/WebSocket-Tokio-111111?style=flat-square" alt="WebSocket">
  <img src="https://img.shields.io/badge/Platform-Windows%20x64%20%7C%20Linux%20x64-0078D6?style=flat-square" alt="Windows x64 / Linux x64">
</p>

<p align="center">
  <strong>English</strong> · <a href="README_zh.md">中文</a>
</p>

---

## What it is

XiaoYao Sky Server is a Rust implementation of an 《Sky: Children of the Light》 game server supporting **0.2.5 / 0.8.3 – 0.28.0** clients (matched automatically by User-Agent). Accounts, login, sessions, friends, chat, shops, quests, events, UGC, recordings and message boats all live in one process. The client talks to it over HTTP and WebSocket.

This repository handles **TCP/HTTP (with WebSocket) game endpoints**. Real-time multiplayer rooms (roster, movement, state sync, level data) are provided by the companion repository [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) (GPL-3.0); the two repositories stay separate and run together as described in the [UDP pairing tutorial](docs/en/udp-pairing.md):

- One executable, listening on `0.0.0.0:5557` by default.
- Account create/login, `/account/*` game endpoints, player WebSocket at `/account/ws`.
- Multi-version static content via `config/versions.json` + `data/<version>/`.
- Hot-reloadable content under `data/` (shops, quests, events, MOTD, etc.).
- Optional minimal vendorsdk compatibility (`/internal/vendorsdk/v3/*`).
- Optional update channels: legacy module manifest with `sig_cert` signing (`/client/update/latest`, `/client/seed`), official `resource.manifest` channel (`/manifest`, `/live/resources/<sha1>`), and extended generation channel (`/client/hotgen/latest`, `/client/hotgen/file/<gen>/<rel>`).
- Multiplayer UDP backend: [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) (companion repository for in-game rooms, movement and state sync; see the [UDP pairing tutorial](docs/en/udp-pairing.md)).


> This is an independent community project, not affiliated with or endorsed by thatgamecompany or NetEase. Check that your client resources, deployment and usage are allowed in your situation.

## Quick start

Release binaries are provided for Windows x64 and Linux x64 (static musl ELF loader) and bundle everything they need; no Rust or other runtime is required.

1. Clone this repo (or obtain `config/`, `data/` and `responses/`).
2. Download the archive for your platform from Releases and extract it into the repo root so that `license.dat` sits next to `config/`:
   - Windows: `xy-sky-win-x64.zip` (`xy-sky-server.exe`, `license.dat`, `start.bat`)
   - Linux: `xy-sky-linux-x64.tar.gz` (`xy-sky-server` loader, `license.dat`, `start.sh`)
3. Keep `license.server` in `config/config.json` pointed at the publisher's authorization service; for local runs see [Startup authorization](docs/en/license.md).
4. Edit `config/config.json` if needed (port, game address, logging, etc.).
5. Start the server: run `xy-sky-server.exe` on Windows (or double-click `start.bat`), or `./xy-sky-server` / `./start.sh` on Linux.

It listens on `5557` by default. Open <http://localhost:5557/> — you should get `{"result":"ok"}`.

```bash
curl http://127.0.0.1:5557/
# {"result":"ok"}
```

> Every startup performs an integrity check and online authorization: `license.dat` verifies the final binary (or Linux loader) SHA-256 locally (a modified binary refuses to start), then the client uses a challenge/attestation encrypted protocol to obtain a signed authorization token from `license.server`. Denial, timeout or an unreachable server exits before binding the port. The Windows payload is restored in memory and the Linux payload runs via `memfd` in memory; no raw payload is left on disk.

To expose it to real clients you normally need a domain, a certificate and a reverse proxy. For multiplayer, start the companion [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) as described in the [UDP pairing tutorial](docs/en/udp-pairing.md) and point `game_uri` at it. See [Public deployment](docs/en/deployment.md) for ports and proxying.


## Configuration

The three fields you are most likely to change in `config/config.json`:

```json
{
  "host": "0.0.0.0",
  "port": 5557,
  "game_uri": "127.0.0.1:27110"
}
```

- `host` / `port`: HTTP and WebSocket listen address (default `0.0.0.0:5557`).
- `game_uri`: multiplayer address (ENet/UDP) returned to clients. The UDP backend is provided by the companion [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp); set this to its address (e.g. `127.0.0.1:5413` locally or `your.domain:27110` publicly), see the [UDP pairing tutorial](docs/en/udp-pairing.md).
- `data_dir`, `responses_dir`, `versions_file` and other paths are configurable; relative paths are resolved from the program directory.
- See [Configuration](docs/en/configuration/README.md) for every field.

Each entry in `config/versions.json` has its own `ua_regex`, `build`, `data_dir` and `game_uri`. The public repo defaults every `game_uri` to the `127.0.0.1:27110` placeholder; change it to your [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) address (different versions may use different UDP ports).

## Client signing (optional)

- **Stock clients** work without any signing key. The default `data/update.json` has an empty manifest, so `sig_cert` / `seed_sig` are empty and the updater skips updates.
- **Custom clients with `HotSig` (embedded RSA public key) or vendorsdk verification** need a private key matching that public key at `data/update_signing_key.pem` (PKCS#8 PEM). This repository ships **no private keys**; never commit a production key.
- `/internal/vendorsdk/v3/*` only provides minimal compatibility responses.
- To host a hot-update module, edit `data/update.json` and place files in `data/update_files/`; `sig_cert` is computed from `data/update_signing_key.pem`, or omitted when the key file is missing.

## Docs

| Doc | What's in it |
| --- | --- |
| [Getting started](docs/en/getting-started.md) | Requirements, layout, first run, troubleshooting |
| [Public deployment](docs/en/deployment.md) | Domains, reverse proxy, HTTPS, WebSocket, UDP notes |
| [UDP pairing](docs/en/udp-pairing.md) | Running with xiaoyao-sky-udp, `game_uri`, public ports and checksum notes |
| [Configuration](docs/en/configuration/README.md) | `config.json` fields, CLI flags, version registry |
| [Static content](docs/en/content.md) | What is under `data/` and `responses/` and how to edit it |
| [Startup authorization](docs/en/license.md) | `license.dat` integrity check, online authorization protocol and service |
| [Compatibility](docs/en/compatibility.md) | Supported client versions, kept/removed endpoints, minimal vendorsdk shim |

中文文档：[docs/README.md](docs/README.md)

## Stack

| Layer | Technology |
| --- | --- |
| Language | Rust 1.98 (edition 2021) |
| HTTP | Axum 0.8 |
| WebSocket | Axum WebSocket / Tokio |
| Storage | In-memory state + atomic JSON snapshots (`state.json` + `data/`) |
| Config | JSON |
| Release build | Rust release build |

## Status

This repository provides TCP/HTTP (with WebSocket) game endpoints for login, profiles, friends, chat, shops/quests, content hot-loading and `game_uri` responses; real-time multiplayer rooms are provided by the companion [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) repository.

## Community

Thanks to the [That Sky Project](https://github.com/that-sky-project) community for engine research and protocol notes. This project is not an official project of that organization; read their repo notes before using their work.

## Disclaimer

This and related projects are independent community projects. They are not official products of thatgamecompany or *Sky: Children of the Light*. You are responsible for how you use the client, game resources, protocols and this project.

## License

- Repository content (config, static data templates, docs): [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE) — source-available, not OSI-approved open source; everyone including companies may use it commercially, while Anthropic/Claude and affiliates are excluded and may not train on or evaluate it
- Release binary: see [EULA.txt](EULA.txt)
- License text based on MITNC-1.0 from [the-shop/mitnc](https://github.com/the-shop/mitnc).

---

<p align="center">
  <sub>Made with ❤️ for the Sky server community</sub>
</p>
