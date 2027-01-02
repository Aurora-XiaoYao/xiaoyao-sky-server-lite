# Configuration

[Docs](../../README.md) › Configuration

The server reads these files at startup:

| File | Contents | Reference |
| --- | --- | --- |
| `config/config.json` | listen address, paths, logging, body limits, startup authorization | [config.json](config.md) |
| `config/versions.json` | multi-version UA profiles | [config.json](config.md#versions-json) |
| `config/activities.json` | season/event catalog and switches | [Static content](../content.md) |
| `config/season_maps.json` | per-version season mapping | [Static content](../content.md) |

## How changes take effect

- Static content under `data/` (shops, quests, MOTD, mail, activities, buffs, etc.) is hot-reloaded by mtime; saving the file applies on the next request.
- `config/config.json` and `config/versions.json` are read at startup; `versions.json` is also hot-reloaded when its mtime changes.
- Changing `host`, `port` or path settings requires a restart.

## Before going public

- Make sure `port` does not conflict; bind `127.0.0.1` behind Nginx / Caddy.
- Replace the placeholder `game_uri` (`127.0.0.1:27110`) with your real UDP backend (companion [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp), see the [UDP pairing tutorial](../udp-pairing.md)).
- Regenerate `license.dat` for every exe release and add the new hash to the authorization allowlist; keep the signing private key out of the public repo.
- Never commit `data/update_signing_key.pem` or `config/xy_auth_secret.txt`.
