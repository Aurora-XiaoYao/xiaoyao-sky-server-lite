# Getting started

[Docs](../README.md) › Getting started

## Requirements

- Windows 10 or later x64, or Linux x64 (glibc 2.31+ on mainstream x86_64 distros; the release loader is static musl)
- Release binary only — no Rust or other runtime needed
- Optional: Nginx / Caddy for HTTPS reverse proxying
- Optional: companion UDP multiplayer server [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) (separate repository; see the [UDP pairing tutorial](udp-pairing.md))

## Layout

The executable must sit next to `config/`, `data/` and `responses/`:

```text
xy-sky-public/
├── xy-sky-server.exe       # Windows binary (xy-sky-server loader on Linux)
├── license.dat             # signed release manifest (ship with binary)
├── start.bat               # Windows launcher (use start.sh on Linux)
├── config/
│   ├── config.json
│   ├── versions.json
│   ├── activities.json
│   └── season_maps.json
├── data/
│   ├── <version>/          # 0.2.5 / 0.8.3 ~ 0.28.0 definition tables
│   ├── motd.json
│   ├── update.json
│   └── *.json
├── responses/
│   ├── overrides/
│   └── events_trimmed.json
├── docs/
├── LICENSE
└── EULA.txt
```

`state.json`, `data/sessions.json`, `data/auth_users.json`, `data/userdata_store.json`, `data/friend_active.json`, `data/feeds.json`, `data/geonotes.json`, `data/recordings.json` and `logs/` are runtime files created on first run.

## Download and placement

1. Clone the repo to get `config/`, `data/` and `responses/`.
2. Download the archive for your platform from Releases: `xy-sky-win-x64.zip` for Windows or `xy-sky-linux-x64.tar.gz` for Linux.
3. Extract into the repo root so the binary (`xy-sky-server.exe` or `xy-sky-server`), `license.dat` and `config/` sit together.

## Run

Startup first verifies `license.dat` and requests online authorization from `license.server` (see [Startup authorization](license.md)); without it the port is never opened.

Double-click `start.bat`, or run:

```bat
xy-sky-server.exe
```

On Linux:

```bash
chmod +x xy-sky-server start.sh
./xy-sky-server
# or ./start.sh
```

You can also pass config/root paths:

```bat
xy-sky-server.exe --root . --config config/config.json
```

```bash
./xy-sky-server --root . --config config/config.json
```

## Verify

It listens on `0.0.0.0:5557` by default:

```bash
curl http://localhost:5557/
```

Expected:

```json
{"result":"ok"}
```

The startup banner prints the listen address, config directory and data warm-up stats. Logs go to `logs/session.log` and `logs/requests.jsonl`.

## Defaults

| Item | Default |
| --- | --- |
| HTTP / WebSocket | `0.0.0.0:5557` |
| Player WebSocket | `ws://localhost:5557/account/ws` |
| Multiplayer address sent to clients | `game_uri` in `config/config.json` |
| State file | `state.json` |
| Logs | `logs/` |

The public lite build only listens on the HTTP/WebSocket port configured in `config.json` and starts no other services.

## Common edits

- Change port: `port` in `config/config.json`, or `--port 6000`.
- Change multiplayer address: `game_uri` in `config/config.json`, or per-version `game_uri` in `config/versions.json`.
- Change MOTD/shops/quests: edit the JSON under `data/`; changes are picked up by mtime.
- Bind loopback only: `"host": "127.0.0.1"` behind Nginx / Caddy.

See [Configuration](configuration/README.md) and [Public deployment](deployment.md).

## Troubleshooting

**Port already in use**

Change `port` or find the process using 5557 (`netstat -ano | findstr :5557` on Windows).

**Exits immediately**

Run from a terminal to see the error. Usually invalid `config/config.json`, a bad `host`/`port` or a busy port.

**Bad JSON in config**

The process prints `[config] invalid JSON ...` and continues with defaults; fix the JSON and restart.

**Corrupted data file**

Malformed JSON under `data/` is treated as an empty object rather than crashing; restore from backup.

**Client cannot connect**

Make sure the client points at the right host and port, and that the firewall allows the HTTP port. For multiplayer, start the companion xiaoyao-sky-udp as described in the [UDP pairing tutorial](udp-pairing.md) and open its UDP port.
