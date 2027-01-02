# 公网部署

[文档](../README.md) › 公网部署

本机 `curl` 能通之后，要让外面的客户端连进来，通常需要域名、证书和反向代理。本包只提供 HTTP/WebSocket，HTTPS 由反向代理终结。

## 域名与证书

游戏客户端访问的账号/内容接口使用主域名，实时消息使用 WebSocket 域名。不同版本的客户端改法不同：PC 端可修改客户端配置/`AppInfo.tgc`，移动端一般使用社区启动器重定向或改包重签名；具体操作以对应工具文档为准。

建议至少准备一个域名（如果客户端分别访问 HTTP 和 WS 子域名，则准备两个），并用 Let's Encrypt 或商业证书。自签证书只能配合客户端信任设置使用。

## 让服务只监听本机

有反向代理时不要让 5557 直接暴露到公网：

```json
{
  "host": "127.0.0.1",
  "port": 5557
}
```

## Nginx 反向代理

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

WebSocket 靠 `Upgrade` 和 `Connection` 两个头转发。漏掉这两个，HTTP 接口正常，但 `/account/ws` 会连不上。

Caddy 配置更简单，会自动处理证书和 WebSocket：

```caddyfile
live.example.com {
    reverse_proxy 127.0.0.1:5557
}
```

## 验证

```bash
curl -I https://live.example.com/
curl https://live.example.com/
```

应返回 `{"result":"ok"}`。客户端登录、进图后再确认 `/account/ws` 连接正常（`logs/session.log` 会出现 `[WS] 已接受升级`）。

## 多版本与联机地址

- `config/versions.json` 按 UA 匹配版本，每个版本有独立的 `data_dir` 和 `game_uri`。
- `game_uri` 是下发给客户端的 ENet/UDP 联机地址。实时联机 UDP 后端由配套仓库 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 提供；模板里的 `127.0.0.1:27110` 只是占位。
- 部署方式、`game_uri` 配置、公网 UDP 端口和校验和选项见 [UDP 联机搭配教程](udp-pairing.md)；把 `game_uri` 改成实际 UDP 地址并放行对应 UDP 端口。

## 客户端接入注意

- 账号登录接口是明文的 `/account/create`、`/account/login`、`/account/auth/create`、`/account/auth/login`，请放在 HTTPS 后面。
- 修改客户端域名/证书属于客户端改造，请自行确认合规性。
- 不要在公网暴露 `config/xy_auth_secret.txt` 或 `data/update_signing_key.pem`。

## 常见问题

**登录能过，聊天发不出去**

聊天走 `/account/ws`。检查反向代理是否转发了 `Upgrade` / `Connection`，以及读取超时是否足够。

**客户端一直转圈**

确认客户端指向的是 HTTP 主域名，端口/协议（http/https）与反代一致，并查看 `logs/requests.jsonl` 是否有请求进来。

**客户端报 SSL 错误**

证书域名不匹配或证书不受信任。自签证书只适合本地调试。

**进图后联机失败**

本服务端只负责 TCP/HTTP；请按 [UDP 联机搭配教程](udp-pairing.md) 启动配套的 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp)，并把 `game_uri` 指向它。
