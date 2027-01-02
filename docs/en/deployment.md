# Public deployment

[Docs](../README.md) › Public deployment

Once local `curl` works, exposing the server to real clients normally takes a domain, a certificate and a reverse proxy. This package only speaks HTTP/WebSocket; HTTPS is terminated by the proxy.

## Domain and certificate

Clients use the main domain for account/content endpoints and a WebSocket domain for realtime messages. The client-side change depends on the version and platform: PC builds may edit a config file / `AppInfo.tgc`; mobile builds typically use a community launcher or a repacked client. Follow the docs of the tool you use.

Use a real certificate (Let's Encrypt or commercial). Self-signed certificates only work in local debugging setups.

## Bind loopback only

When a reverse proxy is in front, do not expose 5557 directly:

```json
{
  "host": "127.0.0.1",
  "port": 5557
}
```

## Nginx

```nginx
map $http_upgrade $connection_upgrade {
    default upgrade;
    ''      close;
}

server {
    listen 80;
    server_name live.example.com;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl;
    http2 on;
    server_name live.example.com;

    ssl_certificate     /etc/letsencrypt/live/live.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/live.example.com/privkey.pem;

    location / {
        proxy_pass http://127.0.0.1:5557;
        proxy_http_version 1.1;
        proxy_set_header Host              $host;
        proxy_set_header X-Real-IP         $remote_addr;
        proxy_set_header X-Forwarded-For   $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;

        proxy_set_header Upgrade    $http_upgrade;
        proxy_set_header Connection $connection_upgrade;

        proxy_read_timeout 600s;
    }
}
```

WebSocket needs the `Upgrade` and `Connection` headers. Without them HTTP works but `/account/ws` will not connect.

Caddy handles certificates and WebSocket automatically:

```caddyfile
live.example.com {
    reverse_proxy 127.0.0.1:5557
}
```

## Verify

```bash
curl -I https://live.example.com/
curl https://live.example.com/
```

It should return `{"result":"ok"}`. After the client logs in, check `logs/session.log` for `[WS] 已接受升级` (WebSocket accepted).

## Versions and multiplayer address

- `config/versions.json` matches clients by User-Agent; each entry has its own `data_dir` and `game_uri`.
- `game_uri` is the ENet/UDP address sent to the client. The real-time UDP backend is provided by the companion repository [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp); `127.0.0.1:27110` in the template is only a placeholder.
- See the [UDP pairing tutorial](udp-pairing.md) for setup, `game_uri`, public UDP ports and checksum options; point `game_uri` at your UDP address and open the UDP port.

## Client notes

- Login endpoints (`/account/create`, `/account/login`, `/account/auth/create`, `/account/auth/login`) are plain HTTP; terminate HTTPS in front.
- Never expose `config/xy_auth_secret.txt` or `data/update_signing_key.pem`.

## Troubleshooting

**Login works, chat does not**

Chat uses `/account/ws`. Check the proxy forwards `Upgrade` / `Connection` and has a long enough read timeout.

**Client spins forever**

Confirm the client points at the HTTP domain and the right scheme/port, and check whether `logs/requests.jsonl` receives requests.

**SSL errors**

Certificate does not cover the domain or is untrusted. Self-signed certificates are for local debugging only.

**In-game multiplayer fails**

This server only handles TCP/HTTP; start the companion [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) as described in the [UDP pairing tutorial](udp-pairing.md) and point `game_uri` at it.
