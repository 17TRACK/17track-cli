# Changelog

All notable changes to **17track-cli** (`main` — Latest (Tracking API 2.4 + Air Cargo API 2.0)) are documented in this file.

Versioning follows `API_MAJOR.API_MINOR.SDK_PATCH`:
- `MAJOR.MINOR` matches the 17TRACK API version (`v2.4`).
- `PATCH` increments for backwards-compatible SDK bug fixes, serialization improvements, and documentation updates.

## [v2.4.0] - 2026-12-09

- Official release for **Latest (Tracking API 2.4 + Air Cargo API 2.0)** (`/track/v2.4`).
- Includes **Air Cargo API 2.0** (`/awb/v2/*`) mounted alongside Tracking API v2.4 (18 total operations).
- Includes strongly typed request/response models, automatic retries for transient `429`/`5xx` errors, typed API exceptions, and constant-time SHA-256 webhook signature verification.
- Aligned `cacheLevel` on `/getRealTimeTrackInfo` to integer (`0` = Standard, `1` = Instant) matching the live 17TRACK backend.
- Verified with bilingual README documentation (`README.md` & `README.zh-CN.md`) and automated GitHub Actions CI/publish workflows.
