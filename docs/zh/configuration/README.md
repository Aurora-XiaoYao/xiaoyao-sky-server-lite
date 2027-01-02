# 配置

[文档](../../README.md) › 配置

服务启动时读取以下文件：

| 文件 | 内容 | 说明 |
| --- | --- | --- |
| `config/config.json` | 监听地址、路径、日志、体积限制、启动授权地址 | [config.json](config.md) |
| `config/versions.json` | 多版本 UA 匹配与版本档案 | [config.json](config.md#多版本-versionjson) |
| `config/activities.json` | 季节 / 活动目录与开关 | [静态内容](../content.md) |
| `config/season_maps.json` | 各版本季节编号与名称 | [静态内容](../content.md) |

## 修改后如何生效

- `data/` 下的静态内容（商店、任务、公告、活动、Buff 等）按文件 mtime 热加载，保存后下一次请求即生效。
- `config/config.json`、`config/versions.json` 在启动时读取；`versions.json` 支持热加载（按 mtime 检查）。
- `host`、`port`、路径等启动参数修改后需要重启服务。

## 上线前检查

- `port` 不要和本机其他程序冲突；公网部署建议只监听 `127.0.0.1` 并挂 Nginx / Caddy。
- `game_uri` 不要留默认 `127.0.0.1:27110`，除非你只在本机折腾或已按 [UDP 联机搭配教程](../udp-pairing.md) 部署配套的 xiaoyao-sky-udp。
- 每次重新发布 exe 都要重新生成 `license.dat`（绑定 exe 哈希）并把新哈希加入授权服务允许列表；私钥和 `license.dat` 的签名私钥不要提交到公开仓库。
- 不要把 `data/update_signing_key.pem`、`config/xy_auth_secret.txt` 提交到公开仓库。
