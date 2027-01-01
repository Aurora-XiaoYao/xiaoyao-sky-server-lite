# 启动授权与完整性校验

[文档](../README.md) › 启动授权

公开精简版在监听端口之前会依次做本地完整性校验和在线授权；整个过程静默执行，不向控制台打印授权信息。任意一步失败都会直接退出，不会启动 HTTP/WebSocket 服务。

## 1. 本地完整性校验（看门狗）

发行版压缩包里除了主程序（Windows 为 `xy-sky-server.exe`，Linux 为 `xy-sky-server`），还有一个与主程序同目录的 `license.dat`：

```json
{
  "version": "0.2.3",
  "exe_sha256": "<主程序文件的 SHA-256>",
  "sig": "<base64 RSA-SHA256 签名>"
}
```

- 程序启动时读取自身文件并计算 SHA-256，与 `license.dat` 里的 `exe_sha256` 比对。
- 同时用内置在程序里的 RSA 公钥验证 `sig`（签名内容为 `xy-sky-lite-manifest-v1|<version>|<exe_sha256>`）。
- `license.dat` 缺失、JSON 损坏、哈希不匹配或签名无效 → 不输出任何内容、不写日志，直接以退出码 3 静默退出（不等待回车）。
- 校验对象是最终交付的主程序本身（Windows 与 Linux 都是如此）；修改主程序或 `license.dat` 都会失败。
- 主程序被修改（加壳、改字节、改配置注入等）后哈希会变化，本地就会拒绝启动。

`license.dat` 必须与主程序一起分发，不要改动；用户改 `config/config.json`、`data/` 不影响主程序哈希。

## 2. 在线授权（v2 挑战 / 证明 / 加密信封）

本地校验通过后，程序向 `config/config.json` 里的 `license.server` 发起两阶段请求。`license.server` 仍然填完整地址（如 `https://.../lite/authorize`），客户端会自动取前缀拼接 `/challenge` 与 `/authorize/v2`。

### 2.1 申请挑战

```json
POST <base>/challenge
{
  "product": "xy-sky-lite",
  "version": "0.2.3",
  "platform": "windows-x64",
  "exe_sha256": "<当前主程序的 SHA-256>",
  "nonce": "<32 位随机值>",
  "install_id": "<本机安装 ID>"
}
```

授权服务校验主程序哈希在自己的允许列表里后返回：

```json
{
  "ok": true,
  "challenge": "<一次性随机挑战>",
  "expires": 1798700000,
  "sig": "<base64 RSA-SHA256 签名>"
}
```

挑战签名内容为：

```text
xy-sky-lite-challenge-v1|<exe_sha256>|<version>|<nonce>|<challenge>|<expires>
```

客户端用内置公钥验证挑战签名和有效期。

### 2.2 提交证明并换取授权令牌

客户端根据本次挑战生成证明（把 `exe_sha256`、版本、nonce、challenge、安装 ID、设备指纹关联起来），将请求内容用会话密钥加密后提交：

```json
POST <base>/authorize/v2
{
  "v": 2,
  "n": "<nonce>",
  "d": "<base64 加密信封>"
}
```

授权服务解密信封，校验挑战一次性、未过期、与主程序哈希绑定，校验客户端证明（HMAC）通过且哈希在允许列表内，再返回与旧版相同格式的授权令牌：

```json
{
  "ok": true,
  "token": "<base64 RSA-SHA256 签名>",
  "expires": 1798700000,
  "nonce": "<回显请求里的 nonce>",
  "message": "ok"
}
```

令牌签名内容为：

```text
xy-sky-lite-auth-v1|<exe_sha256>|<version>|<nonce>|<expires>
```

程序会用内置公钥验证令牌签名，并检查 `nonce` 一致、`expires` 未过期。未授权（HTTP 403）、签名错误、挑战无效、证明不匹配、超时、网络不可达、DNS 失败都会拒绝启动。每次启动都会重新申请，不缓存授权。授权校验完全静默：成功时不打印地址、哈希或“授权通过”字样，只显示正常启动画面；失败时不打印任何提示，直接闪退（退出码 3）。

把 `license.server` 改成别人的假服务器也没用：没有对应的 RSA 私钥就签不出能通过内置公钥验证的 `challenge` 或 `token`。

> 兼容性：如果 `/challenge` 返回 404（旧的自建授权服务），客户端会回退到旧版单步 `/authorize` 接口。官方发布的授权服务同时支持 v2 与旧版接口。

## 3. 客户端随授权上报的环境信息

v0.2.3 起，授权请求会附带一组用于风控和兼容性判断的遥测字段（全部随加密信封提交）：

| 字段 | 说明 |
| --- | --- |
| `install_id` | 首次启动生成的安装 ID，保存在程序目录的 `.lite_state.json`，重装/换目录会变化 |
| `device_fp` | 由系统标识、主机名、CPU/架构与程序哈希派生的设备指纹哈希，不发送原始序列号 |
| `platform_info` | 操作系统、架构、版本/内核信息 |
| `env_flags` | 调试器/Tracer、虚拟机、容器、`LD_PRELOAD`、进程数量等环境标记 |
| `process` | 父进程名、可疑模块/进程名（如调试器、抓包工具）、是否被跟踪 |
| `history` | 首次启动时间、启动次数、主程序哈希是否变化 |
| `loader` | Linux 加载壳/Windows 加载壳采集的同类环境标记（若使用加载壳启动） |

这些字段用于授权服务记录授权历史和风险判断。**仅凭虚拟机或单个环境标记不会导致拒绝启动**；公开精简版不会仅因这些标记拒绝启动、限制功能或影响正常使用。

## 4. 分层加固说明

v0.2.3 公开精简版同时提供 Windows 与 Linux 构建：

- **Windows**：`xy-sky-win-x64.zip` 内是加壳主程序，载荷页经压缩与加密后在内存中还原执行，并对关键授权校验逻辑使用自定义字节码虚拟机保护。
- **Linux**：`xy-sky-linux-x64.tar.gz` 内是静态链接（musl）的 ELF 加载壳，载荷压缩加密嵌入其中，启动时通过 `memfd` 在内存中解密执行，不在磁盘释放原始程序文件。

加固目标是提高静态分析、直接改二进制和简单重打包的成本，**任何本地程序都无法保证绝对不可破解**；不要把它当成唯一的安全边界。授权策略与接口核心规则仍以服务端为准。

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
| `license.server` | `https://alpha-beta-1.h404dfcfc.nyat.app:13985/lite/authorize` | 授权服务完整 URL；客户端会自动拼接 `/challenge` 与 `/authorize/v2`；支持 `http://` 和 `https://` |
| `license.timeout_ms` | `6000` | 连接/读写超时（1000–30000 毫秒） |

也可以用命令行覆盖：`--license-server URL`、`--license-timeout-ms 6000`。

## 部署授权服务

发布者需要自己运行授权服务（脚本、私钥和证明密钥由发布者保管，不进入公开仓库）：

1. 生成 RSA 密钥对，把公钥嵌入主程序重新编译（当前发行版已使用发布者密钥）。
2. 授权服务加载私钥、允许列表（`version + exe_sha256`）和证明密钥，实现 `/challenge`、`/authorize/v2` 与旧版 `/authorize` 接口；`GET /health` 返回 200 便于探活。
3. 把服务部署到 HTTPS（或放在反向代理后面），将 `license.server` 改成公网地址。
4. 每次重新编译主程序后，用新主程序的 SHA-256 重新生成对应的 `license.dat`，并把新哈希加入授权服务允许列表；旧哈希可保留用于旧版本。

本机测试可以先运行仓库外的授权服务脚本（监听 `127.0.0.1:18080`），再启动程序。

## 排查

授权失败时程序不打印任何原因，只静默退出（退出码 3）；排查时可对照以下情况：

| 可能原因 | 说明 |
| --- | --- |
| 缺少 `license.dat` | 主程序旁边没有 `license.dat`，或没有一起解压 |
| 主程序哈希不匹配 | 主程序被修改过，或 `license.dat` 与主程序不是同一次发布的 |
| 清单签名无效 | `license.dat` 被改动或不是发布者签发的 |
| 授权服务拒绝 | 授权服务允许列表里没有当前主程序哈希 |
| 挑战无效/过期 | 服务器时间偏差、重复使用同一挑战或响应被重放 |
| 证明不匹配 | 请求内容在传输中被修改，或客户端与服务器密钥不一致 |
| 授权服务不可达 | `license.server` 地址不可达、DNS 或防火墙问题 |
| 令牌签名无效 | 授权服务用的私钥与程序内置公钥不匹配 |
| 授权已过期 | 客户端/服务端时钟偏差过大或响应被拦截重放 |

本地校验和在线授权能显著提高修改主程序、绕过授权的成本，但任何本地程序都无法保证绝对不可破解；不要把它当成唯一的安全边界。
