# 静态内容

[文档](../README.md) › 静态内容

`data/`、`config/activities.json`、`config/season_maps.json` 和 `responses/` 都是静态数据，改完保存即可（按文件 mtime 热加载），不用重新编译。

## data/ 顶层文件

| 文件 | 作用 |
| --- | --- |
| `motd.json` | 登录时弹出的「今日消息」：标题、正文、时间戳模式、按钮 |
| `vars_base.json` | `/account/get_vars` 接口的基础变量配置 |
| `update.json` | 经典模块热更清单：`secret`、`manifest`（默认空清单） |
| `hotupdate.json` | `resource.manifest` 热更通道配置：`enabled`、`cdn_host`、`prefix`（默认关闭） |
| `lootbox.json` | 随机盒开盒奖励配置 |
| `shops.json` / `spirit_shops.json` / `generic_shops.json` | 商店与先祖商店数据 |
| `quest.json` / `daily_quests.json` | 任务定义与每日任务 |
| `buff_defs.json` / `buff_defs_merged.json` / `all_wing_buffs.json` | Buff、光翼相关定义 |
| `consumable.json` / `currency.json` / `forge_rates.json` | 魔法/消耗品、货币、锻造汇率 |
| `iap_catalog.json` / `iap_extras.json` / `iaplist.json` | IAP 商品目录与额外商品 |
| `full_unlocks_template.json` / `unlock.json` / `kaiquantu.json` | 解锁模板、解锁表、先祖兑换图 |
| `client_*.json` / `client_anims.dat` | 客户端资源定义（图标、外观、动画等） |
| `map.json` / `radiance_spawn.json` / `checkpoint_defs.json` | 地图、光翼刷新、存档点定义 |
| `relationship_abilities.json` / `feeds.json` / `geonotes.json` / `recordings.json` | 关系能力、社交动态、地图留言、留影存储 |
| `update_files/` | 经典模块热更文件目录（默认不存在；需要时新建） |
| `hotupdate/` | `resource.manifest` 清单与资源目录（默认不存在；需要时新建） |
| `hotgen/` | 扩展代热更目录（默认不存在；需要时新建） |

`data/<版本>/` 下是各版本专属的判据表（`client_collectibles.json`、`client_outfits.json`、`client_constellations.json`、`client_icons.json`、`client_images.json`、`client_anims.dat`、`constellation_shop_unlocks.json`、`client_daily_quests.json`、`client_iap_products.json` 等）。`versions.json` 的 `data_dir` 决定该版本读哪个目录；找不到时回退到 `data/` 顶层同名文件。

## config/activities.json 与 season_maps.json

- `activities.json`：季节目录、活动目录，以及 `settings.global` / `settings.versions.<版本>` 下的启停开关和起止时间。
- `season_maps.json`：每个版本可用的季节编号、名称和最大季节编号。

## responses/

| 目录/文件 | 作用 |
| --- | --- |
| `responses/overrides/` | 按路径覆盖响应；同样用 `__` 代替 `/`，优先级最高 |
| `responses/events_trimmed.json` | 活动调度基础表，服务启动时与 `activities.json` 合成最终事件列表 |

所有 `account/*`、状态与更新接口由 Rust 处理器按账号状态和请求内容动态生成；`overrides/` 仅用于按需覆盖个别路径，改文件前建议先备份。

## 热更新与签名（可选）

公开精简版默认不启用热更：`data/update.json` 的 `manifest.version` 为空、`files` 为空，`/client/update/latest` 返回空清单，客户端不会更新。

需要热更时：

1. 把文件放进 `data/update_files/`（只允许 `modules/<文件名>` 路径，最多 16 个文件）。
2. 编辑 `data/update.json`：

```json
{
  "secret": "自己设一个随机串（老客户端 HMAC 用）",
  "manifest": {
    "version": "0.16.1-public-1",
    "channel": "public",
    "min_version": "0.8.3",
    "published_at": "2026-12-31T00:00:00+08:00",
    "files": [
      {
        "path": "modules/hotmodule.dex",
        "sha256": "文件 sha256（小写）",
        "size": 12345,
        "url": "/client/update/file/hotmodule.dex"
      }
    ],
    "note": "optional"
  }
}
```

3. 如果需要 `sig_cert` / `seed_sig` / vendorsdk RSA 签名，把 PKCS#8 PEM 私钥放到 `data/update_signing_key.pem`：

```bash
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out data/update_signing_key.pem
```

`build_update_manifest` 会用该私钥对 `version\nsha256` 做 RSA-SHA256 签名并返回 `sig_cert`；私钥文件不存在时省略 `sig_cert`。**不要使用生产私钥，也不要把私钥提交进 Git。** 客户端内置的公钥必须与这把私钥匹配。

## 修改建议

- 改任何 JSON 前先备份。
- 保持 UTF-8 无 BOM；JSON 不支持注释。`"_说明"` 之类的字段是普通键，可保留但不影响逻辑。
- 商店/任务/活动改动后如果客户端看不到变化，检查是否该版本有专属 `data/<版本>/` 同名文件覆盖了顶层文件。


## resource.manifest 热更通道（可选）

面向使用官方 `resource.manifest` 热更的客户端（主要为 0.26–0.28 版本）。默认关闭，不影响普通启动。

1. 新建 `data/hotupdate/resources/`，把要下发的资源按文件名（服务端资源的 SHA-1，小写 40 位十六进制）放入。
2. 把对应版本的完整 `resource.manifest` 放到 `data/hotupdate/<版本>.manifest`（如 `data/hotupdate/0.28.0.manifest`）；也可用 `default.manifest` 作为兜底。清单是全集，不要发精简裁剪版。
3. 编辑 `data/hotupdate.json`：

```json
{
  "enabled": true,
  "cdn_host": "cdn.example.com",
  "prefix": ""
}
```

启用后，`/service/auth/api/v1/token` 返回的 `host` / `prefix` 会改写为这里配置的值；客户端随后请求的 `/manifest`、`/live/manifest` 与 `/live/resources/<sha1>` 由本服务端直接应答，未命中返回 404 JSON。关闭时（`enabled: false` 或未配置 `cdn_host`）保持原 token 响应与默认回退行为。

## 扩展代热更通道（可选）

面向带扩展热更加载器的定制客户端，服务端只做静态文件分发：

- `GET /client/hotgen/latest?ver=<版本>`：按查询 `ver` → UA 匹配版本 → `default` 顺序查找 `data/hotgen/<版本>/latest.json`，返回原样 JSON（由客户端验证清单签名）；没有时返回 404 JSON `{"error":"hotgen_not_found"}`。
- `GET /client/hotgen/file/<gen>/<rel>?ver=<版本>`：返回 `data/hotgen/<版本>/files/<gen>/<rel>` 的字节内容；`gen` 只允许数字，`rel` 禁止 `..`、反斜杠和绝对路径，未命中返回 404 JSON。

目录示例：

```text
data/hotgen/0.28.0/
├── latest.json          # 客户端校验的签名清单信封
└── files/1/
    ├── hotplugin.dex
    └── libhotfix.so
```

服务端不持有签名私钥，也不校验清单内容；请按你的客户端格式离线签名后再发布到 `data/hotgen/`。默认不存在该目录，客户端请求时得到 404 并跳过更新。
