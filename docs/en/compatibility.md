# Compatibility

[Docs](../README.md) › Compatibility

## Supported client versions

Bundled in `config/versions.json`, matched by User-Agent:

- Early beta: `0.2.5` (also matches iOS 0.3.x UA)
- Classic versions: `0.8.3`, `0.9.1`, `0.9.7`
- Later versions: `0.10.0`, `0.10.2`, `0.11.0`, `0.11.1`, `0.11.4`, `0.12.1`, `0.12.2`, `0.12.3`, `0.13.3`, `0.13.4`, `0.14.5`, `0.15.1`, `0.15.5`, `0.16.0`
- High versions: `0.17.1`, `0.18.0`, `0.19.0`, `0.20.0`, `0.21.0`, `0.22.0`, `0.23.0`, `0.24.0`, `0.25.0`, `0.26.0`, `0.27.0`, `0.28.0`

Unmatched UAs use `default_version` (`0.9.7`). Each profile has its own definition tables and multiplayer address; do not point different client versions at the same UDP room unless you know they are compatible.

## Endpoints kept in this build

- Accounts: `/account/create`, `/account/login`, `/account/auth/create`, `/account/auth/login`, `/account/recover_external`
- Session checks for `/account/*` requests carrying `user` / `session`
- Players: currency, outfits, collectibles, unlocks, checkpoints, maps, wings, forge, consumables, shops, quests, events, achievements, IAP, friends, chat, social feed, geonotes, recordings, UGC
- Player WebSocket: `/account/ws`
- Client update: `/client/update/latest`, `/client/seed`, `/client/update/file/<name>`, `/manifest`, `/live/manifest`, `/live/resources/<sha1>`, `/client/hotgen/latest`, `/client/hotgen/file/<gen>/<rel>`
- Optional XiaoYao launcher login: `/xy/auth/start|approve|poll` (requires `config/xy_auth_secret.txt`)
- Minimal vendorsdk compatibility: `/internal/vendorsdk/v3/verify|manifest|challenge|blob|module-report|push`
- Other unknown paths return `{"result":"ok"}` (`/health` uses this fallback)

## Scope

This package provides TCP/HTTP (with WebSocket) game endpoints only. The public repository contains no production config, player data or private key.

## Minimal vendorsdk shim

Custom clients call `/internal/vendorsdk/v3/*` at startup. This package returns minimal active status and signature responses only.

All RSA fields are signed with `data/update_signing_key.pem`. Without that file RSA fields are empty strings and custom clients using `HotSig` will report `GATE_SIGNATURE_MISMATCH`; stock clients are unaffected (they never call these endpoints). No private key is shipped — generate your own or use the key matching your client's embedded public key, keep it under `data/` and do not commit it.

