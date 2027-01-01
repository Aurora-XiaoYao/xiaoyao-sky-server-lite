# Startup authorization and integrity checks

[Docs](../README.md) › Startup authorization

Before binding any port, the public lite binary performs a local integrity check and online authorization in the background without printing authorization details to the console. If either fails, it exits without starting HTTP/WebSocket services.

## 1. Local integrity check (watchdog)

Besides the main binary (`xy-sky-server.exe` on Windows, `xy-sky-server` on Linux), the release archive contains `license.dat` in the same directory:

```json
{
  "version": "0.2.3",
  "exe_sha256": "<SHA-256 of the main binary>",
  "sig": "<base64 RSA-SHA256 signature>"
}
```

- On startup the program hashes its own executable and compares it with `exe_sha256` in `license.dat`.
- It verifies `sig` with the RSA public key embedded in the program. The signed message is `xy-sky-lite-manifest-v1|<version>|<exe_sha256>`.
- Missing `license.dat`, bad JSON, hash mismatch or invalid signature → prints nothing, writes no log, and exits silently with code 3 (no Enter prompt).
- The check covers the final delivered binary itself on both Windows and Linux; modifying it or `license.dat` fails.
- Modifying the binary changes its hash and is rejected locally.

Ship `license.dat` together with the binary. User edits to `config/config.json` or `data/` do not affect the binary hash.

## 2. Online authorization (v2 challenge / attestation / encrypted envelope)

After the local check, the program makes two requests to the server configured in `license.server`. Keep `license.server` as the full URL (for example `https://.../lite/authorize`); the client strips the suffix and appends `/challenge` and `/authorize/v2`.

### 2.1 Request a challenge

```json
POST <base>/challenge
{
  "product": "xy-sky-lite",
  "version": "0.2.3",
  "platform": "windows-x64",
  "exe_sha256": "<current binary SHA-256>",
  "nonce": "<32-char random value>",
  "install_id": "<local install id>"
}
```

When the binary hash is on the server's allowlist, it responds:

```json
{
  "ok": true,
  "challenge": "<one-time random challenge>",
  "expires": 1798700000,
  "sig": "<base64 RSA-SHA256 signature>"
}
```

The challenge signature covers:

```text
xy-sky-lite-challenge-v1|<exe_sha256>|<version>|<nonce>|<challenge>|<expires>
```

The client verifies the challenge signature and expiry with the embedded public key.

### 2.2 Submit attestation and obtain the token

The client derives an attestation tying `exe_sha256`, version, nonce, challenge, install id and device fingerprint together, encrypts the request payload with a session key, and posts:

```json
POST <base>/authorize/v2
{
  "v": 2,
  "n": "<nonce>",
  "d": "<base64 encrypted envelope>"
}
```

The server decrypts the envelope, checks that the challenge is one-time, unexpired and bound to the binary hash, verifies the client HMAC attestation and the allowlist, then returns the same token format as before:

```json
{
  "ok": true,
  "token": "<base64 RSA-SHA256 signature>",
  "expires": 1798700000,
  "nonce": "<echo request nonce>",
  "message": "ok"
}
```

The token signature covers:

```text
xy-sky-lite-auth-v1|<exe_sha256>|<version>|<nonce>|<expires>
```

The binary verifies the signature with the embedded public key, checks the nonce and expiry. Denied requests (HTTP 403), bad signatures, invalid or expired challenges, attestation mismatch, timeouts, unreachable servers and DNS failures all abort startup. A fresh request is made on every launch; nothing is cached. The check is completely silent: success prints no URL, hash or approval message and only shows the normal startup screen, while failure exits immediately with code 3 and no output.

Pointing `license.server` at a fake server does not help: without the matching RSA private key it cannot produce a `challenge` or `token` accepted by the embedded public key.

> Compatibility: if `/challenge` returns 404 (an older self-hosted authorization server), the client falls back to the legacy single-step `/authorize` endpoint. The publisher's service supports both v2 and legacy endpoints.

## 3. Environment telemetry sent with authorization

Starting in v0.2.3, authorization requests include telemetry used for risk and compatibility checks (submitted inside the encrypted envelope):

| Field | Description |
| --- | --- |
| `install_id` | Install id generated on first launch and stored in `.lite_state.json` next to the program; changes if reinstalled or moved |
| `device_fp` | Device fingerprint hash derived from system identifiers, hostname, CPU/arch and binary hash; raw serial numbers are not sent |
| `platform_info` | OS, architecture, version/kernel information |
| `env_flags` | Debugger/tracer, VM, container, `LD_PRELOAD`, process count and similar flags |
| `process` | Parent process name, suspicious module/process names (debuggers, packet capture tools), tracer status |
| `history` | First-seen time, launch count, whether the binary hash changed |
| `loader` | Similar flags collected by the Linux ELF loader / Windows loader when applicable |

These fields are used by the authorization service for history and risk evaluation. **A VM or a single environment flag alone does not cause startup denial**; the public lite build does not automatically poison data, delete files or damage systems based on these flags alone.

## 4. Layered hardening

v0.2.3 ships both Windows and Linux builds:

- **Windows**: `xy-sky-win-x64.zip` contains the packed binary; payload pages are compressed and encrypted and restored in memory at runtime, with core license logic protected by a custom bytecode VM.
- **Linux**: `xy-sky-linux-x64.tar.gz` contains a static (musl) ELF loader with the payload compressed and encrypted inside it; at startup the payload is decrypted and executed in memory through `memfd`, with no raw payload extracted to disk.

Hardening raises the cost of static analysis, binary patching and naive repacking, but **no local binary is uncrackable**; do not treat it as the only security boundary. Authorization policy and core interface rules remain server-side.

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
| `license.server` | `https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize` | Full authorization URL; the client appends `/challenge` and `/authorize/v2`; `http://` and `https://` supported |
| `license.timeout_ms` | `6000` | Connect/read/write timeout in ms (1000–30000) |

CLI overrides: `--license-server URL`, `--license-timeout-ms 6000`.

## Running the authorization service

The publisher runs the service and keeps the private key, attestation key and scripts outside the public repo:

1. Generate an RSA key pair and embed the public key into the binary (the current build already uses the publisher key).
2. The service loads the private key, allowlist (`version + exe_sha256`) and attestation key, implements `/challenge`, `/authorize/v2` and legacy `/authorize`, and optionally `GET /health`.
3. Deploy it over HTTPS (or behind a reverse proxy) and set `license.server` to the public URL.
4. After each rebuild, regenerate `license.dat` from the new binary hash and add the hash to the allowlist; keep old hashes for old releases.

For local testing, run the publisher's license server script on `127.0.0.1:18080` and start the binary.

## Troubleshooting

On failure the binary prints no reason and exits silently with code 3. Check these causes when troubleshooting:

| Possible cause | Details |
| --- | --- |
| Missing `license.dat` | `license.dat` is not next to the binary or was not extracted |
| Binary hash mismatch | The binary was modified, or `license.dat` is from another release |
| Invalid manifest signature | `license.dat` was modified or not signed by the publisher |
| Authorization denied | The binary hash is not in the authorization allowlist |
| Invalid/expired challenge | Clock skew, challenge reuse or a replayed response |
| Attestation mismatch | Request payload was modified in transit, or client/server keys differ |
| Authorization server unreachable | `license.server` is unreachable, DNS or firewall issue |
| Invalid token signature | The server key does not match the public key embedded in the binary |
| Authorization expired | Large clock skew or a replayed response |

Local and online checks raise the cost of patching the binary or bypassing authorization, but no local binary is uncrackable; do not treat this as the only security boundary.
