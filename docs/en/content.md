# Static content

[Docs](../README.md) › Static content

Everything under `data/`, plus `config/activities.json`, `config/season_maps.json` and `responses/`, is static data. Changes are picked up by file mtime — no recompilation needed.

## Top-level data/ files

| File | Purpose |
| --- | --- |
| `motd.json` | Login message: title, body, timestamp mode, buttons |
| `vars_base.json` | Base variables for `/account/get_vars` |
| `update.json` | Legacy module hot-update manifest (`secret`, `manifest`) |
| `hotupdate.json` | `resource.manifest` channel config (`enabled`, `cdn_host`, `prefix`), off by default |
| `lootbox.json` | Lootbox reward settings |
| `shops.json` / `spirit_shops.json` / `generic_shops.json` | Shop and spirit shop data |
| `quest.json` / `daily_quests.json` | Quest definitions |
| `buff_defs.json` / `buff_defs_merged.json` / `all_wing_buffs.json` | Buff and wing definitions |
| `consumable.json` / `currency.json` / `forge_rates.json` | Consumables, currency, forge rates |
| `iap_catalog.json` / `iap_extras.json` / `iaplist.json` | IAP catalog and extra products |
| `full_unlocks_template.json` / `unlock.json` / `kaiquantu.json` | Unlock templates and constellation tree |
| `client_*.json` / `client_anims.dat` | Client resource definitions |
| `map.json` / `radiance_spawn.json` / `checkpoint_defs.json` | Maps, wing spawns, checkpoints |
| `relationship_abilities.json` / `feeds.json` / `geonotes.json` / `recordings.json` | Relationships, social feed, geonotes, recordings |
| `update_files/` | Legacy module hot-update files (create when needed) |
| `hotupdate/` | `resource.manifest` manifests and resources (create when needed) |
| `hotgen/` | Extended generation hot-update files (create when needed) |

`data/<version>/` holds per-version tables (`client_collectibles.json`, `client_outfits.json`, `client_constellations.json`, `client_icons.json`, `client_images.json`, `client_anims.dat`, `constellation_shop_unlocks.json`, `client_daily_quests.json`, `client_iap_products.json`, etc.). `versions.json` selects the directory via `data_dir`; missing files fall back to the top-level `data/`.

## activities.json and season_maps.json

- `activities.json`: season/event catalog and per-scope switches (`settings.global`, `settings.versions.<ver>`).
- `season_maps.json`: available seasons and max season number per client version.

## responses/

| Path | Purpose |
| --- | --- |
| `responses/overrides/` | Per-path overrides, highest priority, same `__` naming |
| `responses/events_trimmed.json` | Base event schedule merged with `activities.json` |

All account, status and update endpoints are generated dynamically by Rust handlers from account state and request data; `overrides/` is only for optional per-path overrides. Back up before editing.

## Hot updates and signing (optional)

By default no hot update is configured: `data/update.json` has an empty version/files list, and `/client/update/latest` returns an empty manifest, so clients skip updating.

To host a module:

1. Put the file in `data/update_files/` (only `modules/<name>` paths, up to 16 files).
2. Edit `data/update.json`:

```json
{
  "secret": "random string for legacy HMAC clients",
  "manifest": {
    "version": "0.16.1-public-1",
    "channel": "public",
    "min_version": "0.8.3",
    "published_at": "2026-12-31T00:00:00+08:00",
    "files": [
      {
        "path": "modules/hotmodule.dex",
        "sha256": "lowercase sha256",
        "size": 12345,
        "url": "/client/update/file/hotmodule.dex"
      }
    ],
    "note": "optional"
  }
}
```

3. For `sig_cert` / `seed_sig` / vendorsdk RSA signatures, place a PKCS#8 PEM private key at `data/update_signing_key.pem`:

```bash
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out data/update_signing_key.pem
```

`build_update_manifest` signs `version\nsha256` with RSA-SHA256 and returns `sig_cert`; when the key file is missing `sig_cert` is omitted. **Never use a production key or commit a private key to Git.** The public key embedded in your client must match this private key.

## Tips

- Back up JSON files before editing.
- Keep files UTF-8 without BOM; JSON has no comments.
- If a change to shops/quests does not show up, check whether `data/<version>/` has a same-named override.


## resource.manifest hot-update channel (optional)

For clients that use the official `resource.manifest` mechanism (mainly 0.26–0.28). Disabled by default and does not affect normal startup.

1. Create `data/hotupdate/resources/` and place each resource under its SHA-1 filename (40 lowercase hex chars).
2. Put the full `resource.manifest` for a version at `data/hotupdate/<version>.manifest` (e.g. `data/hotupdate/0.28.0.manifest`); `default.manifest` works as a fallback. Ship the complete manifest, not a trimmed subset.
3. Edit `data/hotupdate.json`:

```json
{
  "enabled": true,
  "cdn_host": "cdn.example.com",
  "prefix": ""
}
```

When enabled, `/service/auth/api/v1/token` rewrites `host` / `prefix` to these values; subsequent `/manifest`, `/live/manifest` and `/live/resources/<sha1>` requests are served locally, with 404 JSON for missing entries. When disabled (`enabled: false` or empty `cdn_host`) the original token response and default fallback behavior remain unchanged.

## Extended generation hot-update channel (optional)

Static file serving for custom clients with an extended hot-update loader:

- `GET /client/hotgen/latest?ver=<version>`: looks up `data/hotgen/<version>/latest.json` by query `ver` → UA profile → `default` and returns the JSON unchanged (the client verifies the signed envelope); returns 404 JSON `{"error":"hotgen_not_found"}` when absent.
- `GET /client/hotgen/file/<gen>/<rel>?ver=<version>`: returns bytes of `data/hotgen/<version>/files/<gen>/<rel>`; `gen` must be numeric and `rel` rejects `..`, backslashes and absolute paths; missing files return 404 JSON.

Example layout:

```text
data/hotgen/0.28.0/
├── latest.json          # signed manifest envelope checked by the client
└── files/1/
    ├── hotplugin.dex
    └── libhotfix.so
```

The server holds no signing key and does not validate manifest contents; sign offline according to your client format before placing files under `data/hotgen/`. The directory is absent by default, so clients get 404 and skip updating.
