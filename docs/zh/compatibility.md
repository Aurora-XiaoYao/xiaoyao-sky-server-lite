# 兼容范围

[文档](../README.md) › 兼容范围

## 支持的客户端版本

`config/versions.json` 内置以下档案，按 User-Agent 自动匹配：

- 早期测试版：`0.2.5`（含 iOS 0.3.x UA 兼容）
- 正式怀旧版本：`0.8.3`、`0.9.1`、`0.9.7`
- 后续版本：`0.10.0`、`0.10.2`、`0.11.0`、`0.11.1`、`0.11.4`、`0.12.1`、`0.12.2`、`0.12.3`、`0.13.3`、`0.13.4`、`0.14.5`、`0.15.1`、`0.15.5`、`0.16.0`
- 高版本：`0.17.1`、`0.18.0`、`0.19.0`、`0.20.0`、`0.21.0`、`0.22.0`、`0.23.0`、`0.24.0`、`0.25.0`、`0.26.0`、`0.27.0`、`0.28.0`

未匹配到 UA 时使用 `default_version`（`0.9.7`）。各版本有独立的资源判据表与联机地址；跨版本共用一个 `game_uri` 前请确认不会让不同版本客户端互相看到不兼容的玩家数据。

## 本包保留的接口

- 账号：`/account/create`、`/account/login`、`/account/auth/create`、`/account/auth/login`、`/account/recover_external`
- 会话校验：`/account/*` 中带 `user` / `session` 的请求会校验会话
- 玩家：货币、外观、收藏品、解锁、存档点、地图、光翼、锻造、消耗品、商店、任务、活动、成就、IAP、好友、聊天、社交动态、留言、留影、UGC
- 玩家 WebSocket：`/account/ws`
- 客户端更新：`/client/update/latest`、`/client/seed`、`/client/update/file/<name>`、`/manifest`、`/live/manifest`、`/live/resources/<sha1>`、`/client/hotgen/latest`、`/client/hotgen/file/<gen>/<rel>`
- 可选 XiaoYao 启动器登录：`/xy/auth/start|approve|poll`（需 `config/xy_auth_secret.txt`）
- 最小 vendorsdk 兼容：`/internal/vendorsdk/v3/verify|manifest|challenge|blob|module-report|push`
- 其余未知路径返回 `{"result":"ok"}`（`/health` 也走这里）

## 范围说明

本包只提供 TCP/HTTP（含 WebSocket）游戏接口；公开仓库不包含任何生产配置、玩家数据或私钥。

## 最小 vendorsdk 兼容说明

定制客户端启动时会调用 `/internal/vendorsdk/v3/*`，本包只返回最小的正常状态与签名响应。

所有 RSA 签名使用 `data/update_signing_key.pem`。没有该文件时 RSA 字段为空字符串，带 `HotSig` 验签的定制客户端会报 `GATE_SIGNATURE_MISMATCH`；普通客户端不受影响（不访问这些接口）。仓库不包含任何私钥，请自行生成或使用与你客户端公钥匹配的私钥，并放在 `data/` 下且不要提交。

