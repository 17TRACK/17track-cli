<p align="right">
  <strong>English</strong> | <a href="./README.zh-CN.md">简体中文</a>
</p>

# 17TRACK Official CLI (`17track`)

[![CI](https://github.com/17TRACK/17track-cli/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/17TRACK/17track-cli/actions/workflows/ci.yml)
[![Version](https://img.shields.io/badge/version-v2.4.0-FF6A00.svg)](https://github.com/17TRACK/17track-cli/releases)
[![API](https://img.shields.io/badge/17TRACK%20API-v2.4%20%2B%20AWB%20v2.0-blue.svg)](https://api.17track.net/en/doc)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](./LICENSE)

Official 17TRACK command-line interface (Windows, macOS, Linux binaries + @file / stdin piping)

Track global shipments across **3,645+ carriers** worldwide with standardized statuses, milestone timelines, webhooks, real-time queries, and **IATA Air Cargo (AWB) tracking**.

- **API Documentation:** https://api.17track.net/en/doc
- **Current Branch:** `main` — Latest (Tracking API 2.4 + Air Cargo API 2.0)
- **Default Endpoint:** `https://api.17track.net/track/v2.4` (Air Cargo automatically routes to `/awb/v2/*`)
- **Authentication:** Header `17token` (automatically reads `17TRACK_API_KEY` environment variable)

---

## Installation

### Option 1: Prebuilt Binaries (GitHub Releases)

Download the archive for your OS/architecture from [Releases](../../releases) and place `17track` on your `PATH`:
- **Windows (x64):** `17track-x86_64-pc-windows-msvc.zip`
- **macOS (Apple Silicon):** `17track-aarch64-apple-darwin.tar.gz`
- **macOS (Intel):** `17track-x86_64-apple-darwin.tar.gz`
- **Linux (x64):** `17track-x86_64-unknown-linux-gnu.tar.gz`

### Option 2: Install via Cargo / Build from Source

```bash
cargo install api17track-cli --version 2.4.0
# or build from source
cargo build --release
```

---

## Quick Start

```bash
export 17TRACK_API_KEY="your-api-key"

# Show all commands
17track --help

# Check remaining account quota
17track quota get

# Register shipments (inline JSON, @file, or @- stdin pipe)
17track tracking register --body '[{"number":"RR123456789CN","carrier":3011,"tag":"ORDER-2026-001"}]'
17track tracking register --body @shipments.json
cat shipments.json | 17track tracking register --body @-

# Real-time lookup (cacheLevel: 0=Standard 3h cache, 1=Instant fetch)
17track tracking get-realtime-info --body '[{"number":"RR123456789CN","carrier":3011,"cacheLevel":0}]'

# Air Cargo AWB 2.0
17track air-cargo register --body '[{"number":"172-56846414"}]'
17track air-cargo get-info --body '[{"number":"172-56846414"}]'
```

---

## Important API Notes

- **`cacheLevel` is an integer** on `/getRealTimeTrackInfo`: `0` = Standard (3h cache, default, 1 quota), `1` = Instant (live carrier fetch, 10 quotas).
- **Date filter format on `/gettracklist`**: pass UTC timestamps **without** trailing `Z` (accepted formats: `yyyy-MM-dd`, `yyyy/MM/dd`, `yyyy-MM-dd HH:mm:ss`, `yyyy-MM-dd'T'HH:mm:ss`).
- **Batch limits**: up to **40 tracking numbers** per batch request (and **1** per real-time lookup).
- **Automatic retries**: transient `429` and `5xx` responses retry automatically with backoff (configurable via `maxRetries`, default `2`).
- **Webhook signature formula**: `sha256("{rawRequestBody}/{apiKey}")` (lowercase hex compared against the `sign` header in constant time).
- **Custom base URL**: pass a custom `baseUrl` / `baseURL` (or `_17TRACK_BASE_URL` for CLI) when targeting staging/sandbox endpoints.

---

## API Versions & Branch Matrix

Versioning follows **`API_MAJOR.API_MINOR.SDK_PATCH`** — pick the major.minor matching your 17TRACK API version:

| API Version | Branch | SDK Version | Package / Module | Endpoint Prefix | Status |
| --- | --- | --- | --- | --- | --- |
| `v2.4` | `main` | `v2.4.0` | `api17track-cli` | `/track/v2.4` + `/awb/v2` | Latest (Tracking API 2.4 + Air Cargo API 2.0) |

---

## Generated Repository Notice

This repository is published automatically from the official 17TRACK OpenAPI specifications and verified end-to-end before every release. Please open an [Issue](https://github.com/17TRACK/17track-cli/issues) for bug reports or questions rather than editing generated code directly.

See [CHANGELOG.md](./CHANGELOG.md), [CONTRIBUTING.md](./CONTRIBUTING.md), and [LICENSE](./LICENSE) (MIT).
