# config.json

[Configuration](README.md) › config.json

Service, path and runtime settings live in `config/config.json`. Omitted keys use defaults; unknown keys are ignored.

## Full example

```json
{
  "host": "0.0.0.0",
  "port": 5557,
  "backlog": 4096,
  "game_uri": "127.0.0.1:27110",
  "state_file": "state.json",
  "sessions_file": "data/sessions.json",
  "auth_store": "data/auth_users.json",
  "data_dir": "data",
  "responses_dir": "responses",
  "config_dir": "config",
  "versions_file": "config/versions.json",
  "xy_secret_file": "config/xy_auth_secret.txt",
  "log_dir": "logs",
  "body_budget": 40000,
  "body_hard_max": 200000,
  "magic_max": 64,
  "events_max": 128,
  "emit_fake_ws_fields": false,
  "record_raw": false,
  "request_log": true,
  "license": {
    "server": "https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize",
    "timeout_ms": 6000
  }
}
```

## Fields

| Field | Default | Description |
| --- | --- | --- |
| `host` | `"0.0.0.0"` | HTTP / WebSocket bind address |
| `port` | `5557` | Listen port |
| `backlog` | `4096` | TCP listen backlog |
| `game_uri` | `"127.0.0.1:27110"` | Multiplayer address sent to clients when a profile has no `game_uri` |
| `state_file` | `"state.json"` | Accounts, players and chat state |
| `sessions_file` | `"data/sessions.json"` | Session table |
| `auth_store` | `"data/auth_users.json"` | Legacy account mapping |
| `data_dir` | `"data"` | Static content and per-version data directory |
| `responses_dir` | `"responses"` | overrides and events_trimmed.json directory |
| `config_dir` | `"config"` | Config directory |
| `versions_file` | `"config/versions.json"` | Multi-version registry (follows `config_dir` unless set) |
| `xy_secret_file` | `"config/xy_auth_secret.txt"` | Optional secret for XiaoYao launcher `/xy/auth/*` |
| `log_dir` | `"logs"` | Log output (`session.log`, `requests.jsonl`) |
| `body_budget` | `40000` | Soft response size budget; arrays are trimmed and logged when exceeded |
| `body_hard_max` | `200000` | Hard response cap; degrades to `{"result":"ok"}` above it |
| `magic_max` | `64` | Max consumable/magic definitions returned |
| `events_max` | `128` | Max event schedule entries |
| `emit_fake_ws_fields` | `false` | Add `websocket_url` / `websocket_auth` to auth responses for legacy clients |
| `record_raw` | `false` | Dump raw headers/bodies under `logs/raw/` (debug only) |
| `request_log` | `true` | Write `logs/requests.jsonl` |
| `license.server` | `"https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize"` | Authorization server URL (required; requested on every start) |
| `license.timeout_ms` | `6000` | Authorization request timeout in ms (1000–30000) |

Relative paths resolve against `--root` (current directory by default).

## Command line

CLI flags override the config file:

```text
--config FILE --root DIR --host --port --backlog --game-uri
--state-file --sessions-file --auth-store --data-dir --responses-dir
--config-dir --versions-file --xy-secret-file --log-dir
--body-budget --body-hard-max --magic-max --events-max
--emit-fake-ws-fields --record-raw --no-request-log
--license-server --license-timeout-ms
```

Example:

```bat
xy-sky-server.exe --port 6000 --host 127.0.0.1 --no-request-log
```

`--help` prints all flags.

## versions.json

`config/versions.json` maps client User-Agents to version profiles:

```json
{
  "default_version": "0.9.7",
  "versions": [
    {
      "id": "0.13.4",
      "build": 169938,
      "enabled": true,
      "ua_regex": "Sky[^/]*/0\\.13\\.4\\.(\\d+)",
      "resource_list": "default",
      "data_dir": "0.13.4",
      "iap_max_items": 42,
      "game_uri": "127.0.0.1:27110",
      "ugc_events": ["SocialMessageBoats"]
    }
  ]
}
```

| Field | Description |
| --- | --- |
| `id` | Version label |
| `build` | Build number sent to clients; a number captured from the UA overrides it |
| `enabled` | `false` skips the profile |
| `ua_regex` | Matches the client User-Agent; first capture group is used as build |
| `data_dir` | Per-version table directory under `data/` |
| `resource_list` | Resource list sent to clients; `"default"` uses the built-in 50-entry list |
| `body_budget` | Optional per-version soft budget |
| `iap_max_items` | Max IAP entries for this version |
| `game_uri` | Per-version multiplayer address; falls back to `config.json` |
| `ugc_events` | Feature flags such as `SocialMessageBoats` |

Bundled profiles: `0.2.5` (also matches iOS 0.3.x UA), `0.8.3`, `0.9.1`, `0.9.7`, `0.10.0`, `0.10.2`, `0.11.0`, `0.11.1`, `0.11.4`, `0.12.1`, `0.12.2`, `0.12.3`, `0.13.3`, `0.13.4`, `0.14.5`, `0.15.1`, `0.15.5`, `0.16.0`, `0.17.1`, `0.18.0`, `0.19.0`, `0.20.0`, `0.21.0`, `0.22.0`, `0.23.0`, `0.24.0`, `0.25.0`, `0.26.0`, `0.27.0`, `0.28.0`. The default is `0.9.7`.

Saving `versions.json` triggers a hot reload on the next matching request.
