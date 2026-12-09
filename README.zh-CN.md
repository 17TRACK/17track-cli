<p align="right">
  <a href="./README.md">English</a> | <strong>简体中文</strong>
</p>

# 17TRACK 官方命令行工具 (`17track`)

[![CI](https://github.com/17TRACK/17track-cli/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/17TRACK/17track-cli/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-v2.4.0-FF6A00.svg)](https://github.com/17TRACK/17track-cli/releases)
[![API](https://img.shields.io/badge/17TRACK%20API-v2.4%20%2B%20AWB%20v2.0-blue.svg)](https://api.17track.net/zh-CN/doc)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](./LICENSE)

覆盖全球 **3,645+ 运输商**的官方 17TRACK API 命令行工具，提供标准化物流状态、9 阶段里程碑、Webhook 推送验签、同步实时查询以及 **IATA 航空货运提单（AWB 2.0）**全套接口。

- **官方文档**：https://api.17track.net/zh-CN/doc
- **当前分支**：`main` — 最新版（包裹追踪 API 2.4 + 航空货运 API 2.0）
- **默认地址**：`https://api.17track.net/track/v2.4`（航空货运接口自动路由至 `/awb/v2/*`）
- **身份认证**：请求头 `17token`（默认自动读取环境变量 `17TRACK_API_KEY`）

---

## 安装

### 方式 1：从 GitHub Releases 下载预编译二进制

前往 [Releases](../../releases) 下载对应平台的压缩包并放入 `PATH`：
- **Windows (x64)**：`17track-x86_64-pc-windows-msvc.zip`
- **macOS (Apple Silicon)**：`17track-aarch64-apple-darwin.tar.gz`
- **macOS (Intel)**：`17track-x86_64-apple-darwin.tar.gz`
- **Linux (x64)**：`17track-x86_64-unknown-linux-gnu.tar.gz`

### 方式 2：通过 Cargo 安装 / 源码编译

```bash
cargo install api17track-cli --version 2.4.0
# 或本地编译
cargo build --release
```

---

## 快速开始

```bash
export 17TRACK_API_KEY="your-api-key"

# 查看全部命令
17track --help

# 查询账户剩余额度
17track quota get

# 注册单号（支持内联 JSON、@文件、@- 标准输入管道）
17track tracking register --body '[{"number":"RR123456789CN","carrier":3011,"tag":"ORDER-2026-001"}]'
17track tracking register --body @shipments.json
cat shipments.json | 17track tracking register --body @-

# 实时查询（cacheLevel: 0=标准 3h 缓存, 1=即时抓取）
17track tracking get-realtime-info --body '[{"number":"RR123456789CN","carrier":3011,"cacheLevel":0}]'

# 航空货运 AWB 2.0
17track air-cargo register --body '[{"number":"172-56846414"}]'
17track air-cargo get-info --body '[{"number":"172-56846414"}]'
```

---

## 使用注意事项

- **`/getRealTimeTrackInfo` 的 `cacheLevel` 为整型**：`0` = 标准模式（默认，返回 3 小时内缓存，扣 1 额度），`1` = 即时模式（触发实时抓取，扣 10 额度）。
- **`/gettracklist` 时间筛选格式**：请传入**不带末尾 `Z`** 的 UTC 时间字符串（支持 `yyyy-MM-dd`、`yyyy/MM/dd`、`yyyy-MM-dd HH:mm:ss`、`yyyy-MM-dd'T'HH:mm:ss`）。
- **批量上限**：单次批量请求最多 **40 个单号**（实时查询接口每次仅限 **1 个单号**）。
- **自动重试**：遇到 `429` 或 `5xx` 瞬时故障时自动退避重试（可通过 `maxRetries` 调整，默认 `2` 次）。
- **Webhook 验签算法**：`sha256("{rawRequestBody}/{apiKey}")`（小写十六进制，与请求头 `sign` 做常量时间比对）。
- **自定义接口地址**：对接测试/沙箱环境时，可直接覆盖 `baseUrl` / `baseURL`（CLI 使用环境变量 `_17TRACK_BASE_URL`）。

---

## API 版本与分支对应关系

版本号遵循 **`API_MAJOR.API_MINOR.SDK_PATCH`** 规则——直接选择与你对接的 API 版本一致的主次版本号即可：

| API 版本 | 仓库分支 | SDK 版本 | 包名 / 模块路径 | 接口前缀 | 状态 |
| --- | --- | --- | --- | --- | --- |
| `v2.4` | `main` | `v2.4.0` | `api17track-cli` | `/track/v2.4` + `/awb/v2` | 最新版（包裹追踪 API 2.4 + 航空货运 API 2.0） |

---

## 仓库维护说明

本仓库由 17TRACK 官方 OpenAPI 规范自动生成，并在每次发版前经过全接口端到端校验。请勿直接手改生成代码，如遇 Bug 或建议请提交 [GitHub Issue](https://github.com/17TRACK/17track-cli/issues)。

更多信息请参阅 [CHANGELOG.md](./CHANGELOG.md)、[CONTRIBUTING.md](./CONTRIBUTING.md) 与 [LICENSE](./LICENSE)（MIT 开源协议）。
