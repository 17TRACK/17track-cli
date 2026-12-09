# Contributing to 17track-cli

Thank you for your interest in contributing to the official 17TRACK developer ecosystem!

> **Note:** Source files in this repository are generated from the official 17TRACK OpenAPI specification and synchronized automatically on each release. Direct pull requests modifying generated files may be overwritten on the next release cycle.

## How to Report Issues or Request Changes

1. Open a [GitHub Issue](../../issues/new) describing the bug, OpenAPI schema mismatch, or feature request.
2. Include your SDK version, language runtime version, API endpoint, and sanitized request/response payloads (never share your `17token` API key).
3. Maintainers apply fixes upstream in the specification/generator pipeline, validate across all 7 official SDKs, and publish a patch release (e.g. `2.4.x`).

## Release Branches

- `main` — Latest Tracking API v2.4 (+ Air Cargo API 2.0)
- `api/v2.2`, `api/v2.1`, `api/v2.0`, `api/v1.0` — Legacy maintenance branches

## Security

Please report security issues privately to `develop@17track.net` instead of opening a public issue.
