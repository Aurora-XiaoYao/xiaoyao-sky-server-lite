# config.json

[配置](README.md) › config.json

服务、路径和运行参数都在 `config/config.json`。没写的键使用默认值，多写的未知键会被忽略。

## 完整示例

```json
{
  "host": "0.0.0.0",
  "port": 5557,
  "backlog": 4096,
  "game_uri": "127.0.0.1:27110",
  "state_file": "state.json",
  "sessions_file": "data/sessions.json",
  "auth_store": "data/auth_users.json",
  "data_dir": "data",
  "responses_dir": "responses",
  "config_dir": "config",
  "versions_file": "config/versions.json",
  "xy_secret_file": "config/xy_auth_secret.txt",
  "log_dir": "logs",
  "body_budget": 40000,
  "body_hard_max": 200000,
  "magic_max": 64,
  "events_max": 128,
  "emit_fake_ws_fields": false,
  "record_raw": false,
  "request_log": true,
  "license": {
    "server": "https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize",
    "timeout_ms": 6000
  }
}
```

## 字段说明

| 字段 | 默认值 | 说明 |
| --- | --- | --- |
| `host` | `"0.0.0.0"` | HTTP / WebSocket 监听地址；只给本机用写 `"127.0.0.1"` |
| `port` | `5557` | 监听端口 |
| `backlog` | `4096` | TCP listen backlog |
| `game_uri` | `"127.0.0.1:27110"` | 下发给客户端的联机地址（版本档案没写 `game_uri` 时用它） |
| `state_file` | `"state.json"` | 账号、玩家、聊天等主状态文件 |
| `sessions_file` | `"data/sessions.json"` | 会话表 |
| `auth_store` | `"data/auth_users.json"` | 老版本账号映射 |
| `data_dir` | `"data"` | 静态内容与版本数据目录 |
| `responses_dir` | `"responses"` | overrides 覆盖响应与 events_trimmed.json 所在目录 |
| `config_dir` | `"config"` | 配置目录 |
| `versions_file` | `"config/versions.json"` | 多版本注册表（未显式配置时跟随 `config_dir`） |
| `xy_secret_file` | `"config/xy_auth_secret.txt"` | 可选的 XiaoYao 启动器授权签名密钥；文件不存在时相关授权接口会报未配置 |
| `log_dir` | `"logs"` | 日志目录（`session.log`、`requests.jsonl`） |
| `body_budget` | `40000` | 普通 JSON 响应的软体积预算；超出会裁剪响应里的数组并写入日志 |
| `body_hard_max` | `200000` | 响应硬上限；仍超出时降级为 `{"result":"ok"}` |
| `magic_max` | `64` | 魔法/消耗品定义下发的最大条目数 |
| `events_max` | `128` | 活动调度下发的最大事件条数 |
| `emit_fake_ws_fields` | `false` | 为老客户端在登录响应里附带 `websocket_url` / `websocket_auth` |
| `record_raw` | `false` | 是否把原始请求头和请求体写入 `logs/raw/`（调试用，占磁盘） |
| `request_log` | `true` | 是否写 `logs/requests.jsonl` |
| `license.server` | `"https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize"` | 启动授权服务 URL（必填；每次启动都会 POST 申请授权） |
| `license.timeout_ms` | `6000` | 授权请求连接/读写超时（1000–30000 毫秒） |

相对路径以 `--root`（默认当前目录）为基准。

## 命令行参数

命令行参数优先级高于配置文件：

```text
--config FILE --root DIR --host --port --backlog --game-uri
--state-file --sessions-file --auth-store --data-dir --responses-dir
--config-dir --versions-file --xy-secret-file --log-dir
--body-budget --body-hard-max --magic-max --events-max
--emit-fake-ws-fields --record-raw --no-request-log
--license-server --license-timeout-ms
```

示例：

```bat
xy-sky-server.exe --port 6000 --host 127.0.0.1 --no-request-log
```

`--help` 打印全部参数。

## 多版本 versions.json

`config/versions.json` 决定客户端 UA 匹配到哪个版本档案：

```json
{
  "default_version": "0.9.7",
  "versions": [
    {
      "id": "0.13.4",
      "build": 169938,
      "enabled": true,
      "ua_regex": "Sky[^/]*/0\\.13\\.4\\.(\\d+)",
      "resource_list": "default",
      "data_dir": "0.13.4",
      "iap_max_items": 42,
      "game_uri": "127.0.0.1:27110",
      "ugc_events": ["SocialMessageBoats"]
    }
  ]
}
```

常用字段：

| 字段 | 说明 |
| --- | --- |
| `id` | 版本号（给日志显示） |
| `build` | 下发给客户端的 build 号；UA 里带了 build 时优先用 UA 的 |
| `enabled` | `false` 时跳过该档案 |
| `ua_regex` | 匹配客户端 User-Agent；第一个捕获组会自动当作 build |
| `data_dir` | 版本专属判据表目录，位于 `data/<data_dir>/` |
| `resource_list` | 下发给客户端的资源列表；`"default"` 用内置 50 项列表 |
| `body_budget` | 该版本单独的响应体积预算（可选） |
| `iap_max_items` | 该版本 IAP 列表上限 |
| `game_uri` | 该版本下发的联机地址；不写则用 `config.json` 的 `game_uri` |
| `ugc_events` | 该版本启用的 UGC 事件（如 `SocialMessageBoats`） |

仓库内置档案覆盖：`0.2.5`（含 iOS 0.3.x UA 兼容）、`0.8.3`、`0.9.1`、`0.9.7`、`0.10.0`、`0.10.2`、`0.11.0`、`0.11.1`、`0.11.4`、`0.12.1`、`0.12.2`、`0.12.3`、`0.13.3`、`0.13.4`、`0.14.5`、`0.15.1`、`0.15.5`、`0.16.0`、`0.17.1`、`0.18.0`、`0.19.0`、`0.20.0`、`0.21.0`、`0.22.0`、`0.23.0`、`0.24.0`、`0.25.0`、`0.26.0`、`0.27.0`、`0.28.0`。默认档案是 `0.9.7`。

修改 `versions.json` 后保存即可被检测（mtime 变化后热加载），不需要重启进程。
