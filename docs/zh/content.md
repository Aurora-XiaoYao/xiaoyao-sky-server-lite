# 静态内容

[文档](../README.md) › 静态内容

`data/`、`config/activities.json`、`config/season_maps.json` 和 `responses/` 都是静态数据，改完保存即可（按文件 mtime 热加载），不用重新编译。

## data/ 顶层文件

| 文件 | 作用 |
| --- | --- |
| `motd.json` | 登录时弹出的「今日消息」：标题、正文、时间戳模式、按钮 |
| `mail.json` | 邮件模板：`links`、`starter_mail`（新号首次登录邮件与 `!help` 内容） |
| `starter.json` | 白板与聊天命令：`enabled`、`magic_alias`（`!magic 蜡烛` 之类别名）、`legacy_users`（不启用白板的旧账号列表） |
| `update.json` | 热更清单：`secret`、`manifest`（默认空清单） |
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
| `update_files/` | 热更文件目录（默认不存在；需要时新建） |

`data/<版本>/` 下是各版本专属的判据表（`client_collectibles.json`、`client_outfits.json`、`client_constellations.json`、`client_icons.json`、`client_images.json`、`client_anims.dat`、`constellation_shop_unlocks.json`、`client_daily_quests.json`、`client_iap_products.json` 等）。`versions.json` 的 `data_dir` 决定该版本读哪个目录；找不到时回退到 `data/` 顶层同名文件。

## config/activities.json 与 season_maps.json

- `activities.json`：季节目录、活动目录，以及 `settings.global` / `settings.versions.<版本>` 下的启停开关和起止时间。
- `season_maps.json`：每个版本可用的季节编号、名称和最大季节编号。

## responses/

| 目录/文件 | 作用 |
| --- | --- |
| `responses/corpus/` | 通用接口静态响应模板；请求路径按 `/` → `__` 映射到文件名（例如 `/account/get_motd` → `account__get_motd.json`） |
| `responses/overrides/` | 按路径覆盖响应；同样用 `__` 代替 `/`，优先级最高 |
| `responses/events_trimmed.json` | 活动调度基础表，服务启动时与 `activities.json` 合成最终事件列表 |

大多数 `/account/*` 接口由 Rust 处理器实时生成；corpus 只用于没有专门处理器的路径。改模板前建议先备份。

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

## 白板与聊天命令

`starter.json` 的 `enabled` 为 true 时，新账号进入游戏后可以在聊天框输入 `!` 开头的命令：

- `!all` 解锁全部物品
- `!money [数量]` 设置货币（默认 9999）
- `!magic [名称] [数量]` 设置魔法/消耗品
- `!wing` 点亮全部光翼
- `!map` 解锁全部地图进度
- `!help` 再推一遍命令表邮件
- `!clear [money|magic|wing|map|items|all]` 清空

命令表文案来自 `mail.json` 的 `starter_mail`，数量上限与别名见 `starter.json`。不需要这个功能时把 `starter.json` 的 `enabled` 改成 `false`。

## 修改建议

- 改任何 JSON 前先备份。
- 保持 UTF-8 无 BOM；JSON 不支持注释。`"_说明"` 之类的字段是普通键，可保留但不影响逻辑。
- 商店/任务/活动改动后如果客户端看不到变化，检查是否该版本有专属 `data/<版本>/` 同名文件覆盖了顶层文件。
