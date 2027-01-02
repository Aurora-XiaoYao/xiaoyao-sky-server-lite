# 部署与启动

[文档](../README.md) › 部署与启动

## 需要什么

- Windows 10 以上 x64，或 Linux x64（glibc 2.31+ / 主流 x86_64 发行版；发行版加载壳为静态 musl）
- 用发行版程序，不需要安装 Rust 或其他运行时
- 可选：Nginx / Caddy 做 HTTPS 反向代理
- 可选：配套 UDP 联机服务端 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp)（独立仓库，见 [UDP 联机搭配教程](udp-pairing.md)）

## 目录结构

程序需要和 `config/`、`data/`、`responses/` 放在同一层：

```text
xy-sky-public/
├── xy-sky-server.exe       # Windows 可执行文件（或 Linux 下为 xy-sky-server 加载壳）
├── license.dat             # 发布签名清单（与主程序一起分发）
├── start.bat               # Windows 启动脚本（Linux 用 start.sh）
├── config/
│   ├── config.json
│   ├── versions.json
│   ├── activities.json
│   └── season_maps.json
├── data/
│   ├── <版本>/             # 0.2.5 / 0.8.3 ~ 0.28.0 的版本判据表
│   ├── motd.json
│   ├── update.json
│   └── *.json
├── responses/
│   ├── overrides/
│   └── events_trimmed.json
├── docs/
├── LICENSE
└── EULA.txt
```

`state.json`、`data/sessions.json`、`data/auth_users.json`、`data/userdata_store.json`、`data/friend_active.json`、`data/feeds.json`、`data/geonotes.json`、`data/recordings.json` 和 `logs/` 是运行期文件，第一次启动后自动生成。

## 下载和放置

1. 克隆仓库，拿到 `config/`、`data/`、`responses/`。
2. 到 Releases 下载对应平台压缩包：Windows 用 `xy-sky-win-x64.zip`，Linux 用 `xy-sky-linux-x64.tar.gz`。
3. 解压到仓库根目录。最后应该是 `xy-sky-server.exe`（Linux 为 `xy-sky-server`）、`license.dat` 和 `config/` 并排，而不是套一层文件夹。

## 启动

启动前会先校验 `license.dat` 并向 `license.server` 申请在线授权，详见 [启动授权](license.md)；授权不通过不会监听端口。

Windows 双击 `start.bat`，或命令行：

```bat
xy-sky-server.exe
```

Linux 运行：

```bash
chmod +x xy-sky-server start.sh
./xy-sky-server
# 或 ./start.sh
```

也可以指定配置或根目录：

```bat
xy-sky-server.exe --root . --config config/config.json
```

```bash
./xy-sky-server --root . --config config/config.json
```

## 确认起来了

默认监听 `0.0.0.0:5557`：

```bash
curl http://localhost:5557/
```

返回：

```json
{"result":"ok"}
```

启动日志里会打印监听地址、配置文件目录、数据预热文件数与耗时。日志同时写入 `logs/session.log` 和 `logs/requests.jsonl`。

## 默认端口和地址

| 项目 | 默认值 |
| --- | --- |
| HTTP / WebSocket | `0.0.0.0:5557` |
| 玩家 WebSocket | `ws://localhost:5557/account/ws` |
| 下发给客户端的联机地址 | `config/config.json` 的 `game_uri` |
| 状态文件 | `state.json` |
| 日志 | `logs/` |

公开精简版只监听 `config.json` 配置的 HTTP/WebSocket 端口，不启动其他服务。

## 常用改动

- 改端口：`config/config.json` 的 `port`，或用 `--port 6000`。
- 改联机地址：`config/config.json` 的 `game_uri`，或 `config/versions.json` 里每个版本的 `game_uri`。
- 改公告/商店/任务：直接改 `data/` 下对应 JSON，保存即生效（按文件 mtime 缓存）。
- 只监听本机：`"host": "127.0.0.1"`，前面挂 Nginx / Caddy。

字段细节见 [配置](configuration/README.md)，公网部署见 [公网部署](deployment.md)。

## 常见问题

**端口被占用**

改 `config/config.json` 的 `port`，或找出占用 5557 的程序。Windows 可以用 `netstat -ano | findstr :5557`。

**启动后立刻退出**

在命令行里运行看报错。常见原因是 `config/config.json` JSON 格式错误、`host:port` 写错或端口被占用。

**配置写错了怎么办**

`config/config.json` 解析失败时会在控制台打印 `[config] invalid JSON ...` 并使用默认值继续启动；改回合法 JSON 后重启即可。

**数据文件被改坏**

`data/` 下 JSON 解析失败时服务端会当作空对象处理，不会崩溃；恢复备份即可。

**客户端连不上**

确认客户端指向的地址和端口与服务端一致。公网部署还要确认防火墙放行了 HTTP 端口；需要联机时按 [UDP 联机搭配教程](udp-pairing.md) 启动配套的 xiaoyao-sky-udp 并放行 UDP 端口。
