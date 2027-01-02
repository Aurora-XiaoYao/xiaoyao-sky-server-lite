<h1 align="center">XiaoYao Sky Server · Rust 公开精简版</h1>

<p align="center">
  面向《Sky: Children of the Light》的 Rust 游戏服务端
  <br>
  <sub>源码暂不公开。这个仓库放配置、静态数据、文档和发行版说明。</sub>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.98-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/HTTP-Axum%200.8-6f42c1?style=flat-square" alt="Axum 0.8">
  <img src="https://img.shields.io/badge/WebSocket-Tokio-111111?style=flat-square" alt="WebSocket">
  <img src="https://img.shields.io/badge/平台-Windows%20x64%20%7C%20Linux%20x64-0078D6?style=flat-square" alt="Windows x64 / Linux x64">
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>中文</strong>
</p>

---

## 这是什么

XiaoYao Sky Server 是一个用 Rust 写的《光·遇》服务端，覆盖 **0.2.5 / 0.8.3 ~ 0.28.0** 多版本客户端（按 User-Agent 自动匹配版本档案）。账号、登录、会话、好友、聊天、商店、任务、活动、UGC、留影/留言都在一个进程里完成，客户端通过 HTTP 和 WebSocket 连接。

本仓库负责 **TCP/HTTP（含 WebSocket）游戏接口**；实时多人联机（房间、移动、状态同步、关卡数据）由配套的独立仓库 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 提供（GPL-3.0），两边分开维护，按 [UDP 联机搭配教程](docs/zh/udp-pairing.md) 搭配运行：

- 一个可执行文件，默认监听 `0.0.0.0:5557`。
- 账号创建/登录、`/account/*` 游戏接口、玩家 WebSocket `/account/ws`。
- 多版本资源与静态内容：`config/versions.json` + `data/<版本>/`。
- 内容热加载：商店、任务、活动、公告等直接改 `data/` 下的 JSON，无需重新编译。
- 可选的最小 vendorsdk 兼容响应（`/internal/vendorsdk/v3/*`）。
- 可选的热更能力：经典模块清单与 `sig_cert` 签名（`/client/update/latest`、`/client/seed`）、官方 `resource.manifest` 通道（`/manifest`、`/live/resources/<sha1>`）、扩展代热更通道（`/client/hotgen/latest`、`/client/hotgen/file/<gen>/<rel>`）。
- 联机 UDP 后端：[xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp)（配套仓库，负责进图后的房间/移动/状态同步，见 [UDP 联机搭配教程](docs/zh/udp-pairing.md)）。


> 这是独立社区项目，和 thatgamecompany、网易没有任何隶属或官方合作关系。客户端资源、部署方式和用途请自行确认是否符合当地法律与相关条款。

## 快速开始

发行版提供编译好的 Windows x64 与 Linux x64（静态 musl ELF 加载壳）程序，不需要安装 Rust 或其他运行时。

1. 克隆本仓库（或拿到本目录的 `config/`、`data/`、`responses/`）。
2. 从 Releases 下载对应平台的压缩包并解压到仓库根目录，`license.dat` 要和 `config/` 并排：
   - Windows：`xy-sky-win-x64.zip`（`xy-sky-server.exe`、`license.dat`、`start.bat`）
   - Linux：`xy-sky-linux-x64.tar.gz`（`xy-sky-server` 加载壳、`license.dat`、`start.sh`）
3. 保持 `config/config.json` 里的 `license.server` 指向发布者提供的授权服务地址；本机可先按 [启动授权说明](docs/zh/license.md) 启动授权服务。
4. 按需修改 `config/config.json`（端口、联机地址、日志等）。
5. 启动服务：Windows 运行 `xy-sky-server.exe`（或双击 `start.bat`）；Linux 运行 `./xy-sky-server`（或 `./start.sh`）。

默认监听 `5557`。访问 <http://localhost:5557/> 返回 `{"result":"ok"}` 就说明起来了。

```bash
curl http://127.0.0.1:5557/
# {"result":"ok"}
```

> 每次启动都会做完整性校验与在线授权：先用 `license.dat` 校验最终主程序（或 Linux 加载壳）的 SHA-256（被改过会直接拒绝启动），再通过挑战/证明加密协议向 `license.server` 申请签名授权；授权失败、超时或服务不可达都会在监听端口前退出。Windows 载荷在内存中还原，Linux 载荷通过 `memfd` 在内存中执行，磁盘上不释放原始载荷。

本机跑通之后，要让外网客户端连进来，通常需要域名、证书和反向代理；需要多人联机时，按 [UDP 联机搭配教程](docs/zh/udp-pairing.md) 启动配套的 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 并把 `game_uri` 指过去。公网端口和反代说明见 [公网部署](docs/zh/deployment.md)。


## 配置

最小配置只需要知道三个字段（`config/config.json`）：

```json
{
  "host": "0.0.0.0",
  "port": 5557,
  "game_uri": "127.0.0.1:27110"
}
```

- `host` / `port`：HTTP 与 WebSocket 监听地址，默认 `0.0.0.0:5557`。
- `game_uri`：下发给客户端的联机地址（ENet/UDP）。UDP 联机由配套仓库 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 提供；启动后把它改成 UDP 地址（本机例如 `127.0.0.1:5413`，公网例如 `你的域名:27110`），步骤见 [UDP 联机搭配教程](docs/zh/udp-pairing.md)。
- `data_dir`、`responses_dir`、`versions_file` 等路径都可以改；相对路径以程序目录为基准。
- 其余字段见 [配置说明](docs/zh/configuration/README.md)。

`config/versions.json` 里每个版本都有独立 `ua_regex`、`build`、`data_dir` 和 `game_uri`；公开仓库默认填的是 `127.0.0.1:27110` 占位，请改成你部署的 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 实际地址（不同版本可以指不同 UDP 端口）。

## 客户端与签名（可选）

- **普通客户端**：直接用即可，不需要配置签名密钥。公开精简版默认 `data/update.json` 为空清单，`sig_cert` / `seed_sig` 为空，客户端会跳过热更。
- **自带校验的定制客户端**：如果你使用带 `HotSig`（内置 RSA 公钥）或 vendorsdk 验签的客户端，需要把**与服务端公钥匹配的私钥**放到 `data/update_signing_key.pem`（PKCS#8 PEM）。公开仓库**不包含**任何私钥；生产私钥永远不要提交进仓库。
- `/internal/vendorsdk/v3/*` 仅保留最小兼容响应。
- 需要热更新模块时，把清单写进 `data/update.json`，把文件放到 `data/update_files/`；`sig_cert` 会用 `data/update_signing_key.pem` 现算，文件不存在时省略 `sig_cert`。

## 文档

| 文档 | 内容 |
| --- | --- |
| [部署与启动](docs/zh/getting-started.md) | 环境要求、目录结构、第一次启动、排查 |
| [公网部署](docs/zh/deployment.md) | 域名、反向代理、HTTPS、WebSocket、UDP 说明 |
| [UDP 联机搭配](docs/zh/udp-pairing.md) | 搭配 xiaoyao-sky-udp 启动、`game_uri` 配置、公网端口与校验和说明 |
| [配置](docs/zh/configuration/README.md) | `config.json` 字段、命令行参数、多版本配置 |
| [静态内容](docs/zh/content.md) | `data/` 与 `responses/` 改什么、怎么改 |
| [启动授权](docs/zh/license.md) | `license.dat` 完整性校验、在线授权协议与授权服务 |
| [兼容范围](docs/zh/compatibility.md) | 支持的客户端版本、保留/移除的接口、最小 vendorsdk 兼容 |

English docs: [docs/en/getting-started.md](docs/en/getting-started.md)

## 技术栈

| 用途 | 用的东西 |
| --- | --- |
| 语言 | Rust 1.98（edition 2021） |
| HTTP | Axum 0.8 |
| WebSocket | Axum WebSocket / Tokio |
| 存储 | 内存常驻 + JSON 原子落盘（`state.json` + `data/`） |
| 配置 | JSON |
| 编译 | Rust release 构建 |

## 当前状态

本仓库提供 TCP/HTTP（含 WebSocket）游戏接口，负责登录、资料、好友、聊天、商店/任务、内容热加载和联机地址下发；实时联机房间由配套仓库 [xiaoyao-sky-udp](https://github.com/Aurora-XiaoYao/xiaoyao-sky-udp) 提供。

## 社区

感谢 [That Sky Project](https://github.com/that-sky-project) 社区在引擎研究与协议整理方面的工作。本项目不是该组织的官方项目，使用前请阅读对方仓库的说明。

## 免责声明

本项目及相关项目均为独立社区项目，不是 thatgamecompany 或《Sky: Children of the Light》的官方产品。使用客户端、游戏资源、协议和本项目的风险由使用者自行承担。

## 许可证

- 仓库内容（配置、静态数据模板、文档）：[MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)（source-available 半开源协议，非 OSI 开源；任何人/公司可自由使用和商用，Anthropic/Claude 及其关联方被排除，不得用于训练或评测）
- 发行版二进制：见 [EULA.txt](EULA.txt)
- 协议文本来自 [the-shop/mitnc](https://github.com/the-shop/mitnc) 的 MITNC-1.0。

---

<p align="center">
  <sub>Made with ❤️ for the Sky server community</sub>
</p>
