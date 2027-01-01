# 启动授权与完整性校验

[文档](../README.md) › 启动授权

公开精简版在监听端口之前会依次做两步校验，整个过程静默执行，不向控制台打印授权信息；任意一步失败都会直接退出，不会启动 HTTP/WebSocket 服务。

## 1. 本地完整性校验（看门狗）

发行版压缩包里除了 `xy-sky-server.exe`，还有一个与 exe 同目录的 `license.dat`：

```json
{
  "version": "0.2.1",
  "exe_sha256": "<exe 文件的 SHA-256>",
  "sig": "<base64 RSA-SHA256 签名>"
}
```

- 程序启动时读取自身文件并计算 SHA-256，与 `license.dat` 里的 `exe_sha256` 比对。
- 同时用内置在 exe 里的 RSA 公钥验证 `sig`（签名内容为 `xy-sky-lite-manifest-v1|<version>|<exe_sha256>`）。
- `license.dat` 缺失、JSON 损坏、哈希不匹配或签名无效 → 不输出任何内容、不写日志，直接以退出码 3 静默退出（不等待回车）。
- 校验对象是最终交付的 `xy-sky-server.exe` 本身；修改 exe 或 `license.dat` 都会失败。
- exe 被修改（加壳、改字节、改配置注入等）后哈希会变化，本地就会拒绝启动。

`license.dat` 必须与 exe 一起分发，不要改动；用户改 `config/config.json`、`data/` 不影响 exe 哈希。

## 2. 在线授权

本地校验通过后，程序向 `config/config.json` 里的 `license.server` 发起 HTTP POST：

```json
{
  "product": "xy-sky-lite",
  "version": "0.2.1",
  "platform": "windows-x64",
  "exe_sha256": "<当前 exe 的 SHA-256>",
  "nonce": "<32 位随机十六进制>"
}
```

授权服务校验 `exe_sha256` 在自己的允许列表里后返回：

```json
{
  "ok": true,
  "token": "<base64 RSA-SHA256 签名>",
  "expires": 1798700000,
  "nonce": "<回显请求里的 nonce>",
  "message": "ok"
}
```

签名内容为：

```text
xy-sky-lite-auth-v1|<exe_sha256>|<version>|<nonce>|<expires>
```

程序会用内置公钥验证签名，并检查 `nonce` 一致、`expires` 未过期。未授权（HTTP 403）、签名错误、超时、网络不可达、DNS 失败都会拒绝启动。每次启动都会重新申请，不缓存授权。授权校验完全静默：成功时不打印地址、哈希或“授权通过”字样，只显示正常启动画面；失败时不打印任何提示，直接闪退（退出码 3）。

把 `license.server` 改成别人的假服务器也没用：没有对应的 RSA 私钥就签不出能通过内置公钥验证的 `token`。

## 配置

```json
{
  "license": {
    "server": "https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize",
    "timeout_ms": 6000
  }
}
```

| 字段 | 默认值 | 说明 |
| --- | --- | --- |
| `license.server` | `https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize` | 授权服务完整 URL；支持 `http://` 和 `https://` |
| `license.timeout_ms` | `6000` | 连接/读写超时（1000–30000 毫秒） |

也可以用命令行覆盖：`--license-server URL`、`--license-timeout-ms 6000`。

## 部署授权服务

发布者需要自己运行授权服务（脚本和私钥由发布者保管，不进入公开仓库）：

1. 生成 RSA 密钥对，把公钥嵌入 exe 重新编译（当前发行版已使用发布者密钥）。
2. 授权服务加载私钥和允许列表（`version + exe_sha256`），实现 `/authorize` 接口；`GET /health` 返回 200 便于探活。
3. 把服务部署到 HTTPS（或放在反向代理后面），将 `license.server` 改成公网地址。
4. 每次重新编译 exe 后，用新 exe 的 SHA-256 重新生成 `license.dat`，并把新哈希加入授权服务允许列表；旧哈希可保留用于旧版本。

本机测试可以先运行仓库外的授权服务脚本（监听 `127.0.0.1:18080`），再启动 exe。

## 排查

授权失败时程序不打印任何原因，只静默退出（退出码 3）；排查时可对照以下情况：

| 可能原因 | 说明 |
| --- | --- |
| 缺少 `license.dat` | exe 旁边没有 `license.dat`，或没有一起解压 |
| exe 哈希不匹配 | exe 被修改过，或 `license.dat` 与 exe 不是同一次发布的 |
| 清单签名无效 | `license.dat` 被改动或不是发布者签发的 |
| 授权服务拒绝 | 授权服务允许列表里没有当前 exe 哈希 |
| 授权服务不可达 | `license.server` 地址不可达、DNS 或防火墙问题 |
| 令牌签名无效 | 授权服务用的私钥与 exe 内置公钥不匹配 |
| 授权已过期 | 客户端/服务端时钟偏差过大或响应被拦截重放 |

本地校验和在线授权能显著提高修改 exe、绕过授权的成本，但任何本地程序都无法保证绝对不可破解；不要把它当成唯一的安全边界。
