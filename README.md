<!-- Rust Backend · Actix service starter -->
<div align="center">

<img src="https://capsule-render.vercel.app/api?type=rect&height=190&color=0:111827,55:1F2937,100:7C2D12&text=RUST%20BACKEND&fontSize=48&fontColor=F9FAFB&fontAlignY=42&desc=Small%20service.%20Clear%20boundaries.%20Reliable%20behavior.&descSize=14&descColor=FED7AA&descAlignY=68" width="100%" alt="Rust Backend — Small service. Clear boundaries. Reliable behavior." />

**A minimal Actix Web service foundation, growing toward a clean, testable API.**

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Actix Web](https://img.shields.io/badge/HTTP-Actix_Web-2D3436)
![Status](https://img.shields.io/badge/Status-Health_endpoint_live-f59e0b)
![License](https://img.shields.io/badge/License-MIT-22c55e)

</div>

## Current implementation

This repository now contains a small runnable HTTP service, not just an architecture sketch.

- Actix Web application bootstrap
- Configurable host and port (`APP_HOST`, `APP_PORT`)
- `GET /health` JSON liveness endpoint
- Route handler separated from server bootstrap
- Automated contract test for status/body
- Explicit Rust edition and minimum toolchain version

## Run locally

Requires Rust 1.85+ and Cargo.

```bash
cargo run
APP_HOST=0.0.0.0 APP_PORT=8080 cargo run
```

Check health:

```bash
curl -i http://127.0.0.1:8080/health
```

Expected JSON:

```json
{"status":"ok","service":"rust-backend"}
```

## Verify

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
```

## Structure

```text
src/
  main.rs       # server setup and route registration
  lib.rs        # public module surface for tests and reuse
  routes.rs     # HTTP presentation handlers
tests/
  health.rs     # endpoint contract test
```

The first slice intentionally avoids premature layers, database dependencies, and empty abstractions. As business use cases arrive, application and domain modules can be introduced around real behavior.

## Next milestones

- [x] Bootstrap Actix and a runnable binary
- [x] Add health endpoint and a focused test
- [ ] Validate configuration instead of silently falling back on malformed values
- [ ] Add consistent error responses
- [ ] Connect PostgreSQL through SQLx and migrations
- [ ] Implement a complete domain use case across boundaries
- [ ] Add OpenAPI, integration tests, and local container setup

## Security note

The health endpoint exposes only service identity and liveness. Configuration is limited to bind address and port; do not put credentials in these variables or log secrets.

## License

MIT — see [LICENSE](LICENSE).
