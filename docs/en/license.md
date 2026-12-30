# Startup authorization and integrity checks

[Docs](../README.md) › Startup authorization

Before binding any port, the public lite binary performs two checks in the background without printing authorization details to the console. If either fails, it exits without starting HTTP/WebSocket services.

## 1. Local integrity check (watchdog)

Besides `xy-sky-server.exe`, the release zip contains `license.dat` in the same directory:

```json
{
  "version": "0.2.0",
  "exe_sha256": "<SHA-256 of the exe>",
  "sig": "<base64 RSA-SHA256 signature>"
}
```

- On startup the program hashes its own executable and compares it with `exe_sha256` in `license.dat`.
- It verifies `sig` with the RSA public key embedded in the executable. The signed message is `xy-sky-lite-manifest-v1|<version>|<exe_sha256>`.
- Missing `license.dat`, bad JSON, hash mismatch or invalid signature → prints nothing, writes no log, and exits silently with code 3 (no Enter prompt).
- The check covers the final delivered `xy-sky-server.exe` itself; modifying the exe or `license.dat` fails.
- Modifying the exe changes its hash and is rejected locally.

Ship `license.dat` together with the exe. User edits to `config/config.json` or `data/` do not affect the exe hash.

## 2. Online authorization

After the local check, the program sends an HTTP POST to `license.server` from `config/config.json`:

```json
{
  "product": "xy-sky-lite",
  "version": "0.2.0",
  "platform": "windows-x64",
  "exe_sha256": "<current exe SHA-256>",
  "nonce": "<32 hex chars>"
}
```

When the hash is on the server's allowlist, it responds:

```json
{
  "ok": true,
  "token": "<base64 RSA-SHA256 signature>",
  "expires": 1798700000,
  "nonce": "<echo request nonce>",
  "message": "ok"
}
```

The signed message is:

```text
xy-sky-lite-auth-v1|<exe_sha256>|<version>|<nonce>|<expires>
```

The binary verifies the signature with the embedded public key, checks the nonce and expiry. Denied requests (HTTP 403), bad signatures, timeouts, unreachable servers and DNS failures all abort startup. A fresh request is made on every launch; nothing is cached. The check is completely silent: success prints no URL, hash or approval message and only shows the normal startup screen, while failure exits immediately with code 3 and no output.

Pointing `license.server` at a fake server does not help: without the matching RSA private key it cannot produce a `token` accepted by the embedded public key.

## Configuration

```json
{
  "license": {
    "server": "https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize",
    "timeout_ms": 6000
  }
}
```

| Field | Default | Description |
| --- | --- | --- |
| `license.server` | `https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize` | Full authorization URL; `http://` and `https://` supported |
| `license.timeout_ms` | `6000` | Connect/read/write timeout in ms (1000–30000) |

CLI overrides: `--license-server URL`, `--license-timeout-ms 6000`.

## Running the authorization service

The publisher runs the service and keeps the private key outside the public repo:

1. Generate an RSA key pair and embed the public key into the exe (the current build already uses the publisher key).
2. The service loads the private key and an allowlist of `version + exe_sha256`, implements `/authorize` and optionally `GET /health`.
3. Deploy it over HTTPS (or behind a reverse proxy) and set `license.server` to the public URL.
4. After each rebuild, regenerate `license.dat` from the new exe hash and add the hash to the allowlist; keep old hashes for old releases.

For local testing, run the publisher's license server script on `127.0.0.1:18080` and start the exe.

## Troubleshooting

On failure the binary prints no reason and exits silently with code 3. Check these causes when troubleshooting:

| Possible cause | Details |
| --- | --- |
| Missing `license.dat` | `license.dat` is not next to the exe or was not extracted |
| Exe hash mismatch | The exe was modified, or `license.dat` is from another release |
| Invalid manifest signature | `license.dat` was modified or not signed by the publisher |
| Authorization denied | The exe hash is not in the authorization allowlist |
| Authorization server unreachable | `license.server` is unreachable, DNS or firewall issue |
| Invalid token signature | The server key does not match the public key embedded in the exe |
| Authorization expired | Large clock skew or a replayed response |

Local and online checks raise the cost of patching the exe or bypassing authorization, but no local binary is uncrackable; do not treat this as the only security boundary.
