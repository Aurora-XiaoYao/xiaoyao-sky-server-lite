# UDP 联机搭配教程

[文档](../README.md) › UDP 联机搭配

本仓库的 Rust 服务端负责 **TCP/HTTP（含 WebSocket）**：账号、登录、会话、好友、聊天、商店/任务、内容热加载，以及向客户端下发联机地址 `game_uri`。

游戏内的实时房间同步（名单、移动、玩家状态、关卡数据、房内消息）由另一个独立仓库负责：

- **[xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp)**：纯 Rust、ENet 兼容的 8 人房 UDP 联机底座（GPL-3.0，带适配口子、控制口、压测和模板示例）。

两个仓库分开维护、各自遵循自己的许可证，不合并代码；运行时通过“HTTP 下发地址 + 客户端直连 UDP”配合。

## 架构

```text
客户端 ──HTTP/WebSocket──> 本服务端 (Rust, 默认 :5557)
   │                              │
   │                       返回 game_uri
   │                              ▼
   └──────────UDP/ENet──────> xiaoyao-sky-udp (默认 UDP :5413 或公网 :27110)
```

- 登录、资料、好友、聊天、活动/商店等走本仓库 HTTP/WS；
- 进图后的实时房间、移动、状态同步、关卡数据走 `xiaoyao-sky-udp`；
- 二者之间不需要额外数据库或插件，只需要把 `game_uri` 指对。

## 本机快速搭配

1. 启动本仓库服务端（Windows 运行 `xy-sky-server.exe`，Linux 运行 `./xy-sky-server`），确认：

   ```bash
   curl http://127.0.0.1:5557/
   # {"result":"ok"}
   ```

2. 获取并启动 UDP 服务端（两种方式任选）：

   - 从 [xiaoyao-sky-udp Releases](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp/releases) 下载对应平台压缩包解压运行；
   - 或从源码构建：

     ```bash
     git clone https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp.git
     cd xiaoyao-sky-udp
     cargo build --release
     ./target/release/xiaoyao-sky-udp --host 0.0.0.0 --port 5413
     ```

   如果同一端口要同时接待标准 CRC32 客户端和无校验和客户端，加 `--auto-checksum`。默认只校验 CRC32 连接。

3. 把本服务端的联机地址改成 UDP 服务端：

   - `config/config.json`：

     ```json
     "game_uri": "127.0.0.1:5413"
     ```

   - `config/versions.json`：每个版本条目里的 `"game_uri"` 都改成 `"127.0.0.1:5413"`（模板默认是 `127.0.0.1:27110` 占位）。如果不同客户端版本要连不同 UDP 实例，可以分别填写不同地址。

   `versions.json` 支持按文件修改时间热加载；`config/config.json` 修改后需要重启本服务端。

4. 客户端登录并进图：HTTP/WS 部分连接本服务端，游戏按 `game_uri` 连接 UDP 服务端。

5. 本机自查：

   - `curl http://127.0.0.1:5557/` 返回 `{"result":"ok"}`；
   - UDP 服务端的兼容控制口默认是 UDP 端口 + 1000（5413 → 6413），发送一行 `PING` 应返回 `PONG`；
   - 进图后两台客户端应能互相看到、移动和聊天。

## 公网部署

HTTP/WS 照常走 HTTPS 反向代理（443 或 5557）。UDP 不经过 HTTP 反代，需要单独放行一个公网 UDP 端口，常见做法有两种：

### 方案 A：UDP 服务端直接监听公网端口

```bash
./xiaoyao-sky-udp --host 0.0.0.0 --port 27110 --auto-checksum
```

把本服务端 `game_uri` 设为 `你的域名或公网IP:27110`，防火墙/安全组放行 UDP 27110。

### 方案 B：用本服务端可选的 UDP 路由转发

如果使用的发行版支持 `--udp-router` 参数，可以让本服务端在公网 27110 接收，再转给本机后端：

```text
--udp-router 0.0.0.0:27110 --udp-std 127.0.0.1:27108 --udp-025 127.0.0.1:27108
```

UDP 后端只在本地 27108 监听，并开启每连接校验和识别：

```bash
./xiaoyao-sky-udp --host 0.0.0.0 --port 27108 --auto-checksum
```

然后把 `game_uri` 设为 `你的域名或公网IP:27110`。这样公网只暴露 27110 一个 UDP 口，由本服务端路由到本地 UDP 后端。若你的旧构建不支持 UDP 路由，直接用方案 A，或用系统防火墙/端口转发把公网 UDP 转给后端端口。

## 端口说明（示例）

| 用途 | 协议 | 示例端口 | 说明 |
| --- | --- | --- | --- |
| 游戏 HTTP / WebSocket（账号、聊天、game_uri） | TCP | 5557（或 443 反代） | 本仓库 |
| 公网 UDP 入口 | UDP | 27110 | 方案 A 直接由 UDP 服务监听；方案 B 由本服务端 UDP 路由监听 |
| UDP 后端本地端口 | UDP | 5413 或 127.0.0.1:27108 | 仅方案 B 时可只绑本机 |
| UDP 兼容控制口 | TCP | UDP 端口 + 1000 | 默认仅 127.0.0.1，用于 `PING` 等本地控制 |

所有端口都只是示例，实际以你的配置和 `game_uri` 为准。

## 客户端适配与校验和

- `xiaoyao-sky-udp` 默认只注册通用适配器（标准 legacy/token 帧头和无指纹的通用加入格式）。如果某些客户端版本需要专门的版本指纹、名单顺序或状态同步规则，需要在 UDP 仓库按其 `docs/ADAPTERS.md` 实现 `VersionAdapter`，放到你自己的适配 crate/二进制里；本仓库的 `versions.json` 只管 HTTP/内容/`game_uri`，不会自动改变 UDP 协议适配。
- UDP 默认要求 ENet CRC32 校验和；客户端使用无校验和 ENet 时，给 UDP 启动参数加 `--auto-checksum`（单端口同时接待两种），或 `--no-checksum`（整个监听都关闭校验和）。
- 不同协议族（由适配器 profile 的 `family` 决定）即使在同一 UDP 端口也不会互相串房。

## 许可证

- 本仓库内容：MITNC-1.0（见根目录 `LICENSE`），发行版二进制见 `EULA.txt`。
- `xiaoyao-sky-udp`：GPL-3.0（见该仓库 `LICENSE`）。

两个仓库相互独立，使用时请分别遵守各自许可证。
