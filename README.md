<!-- Rust Backend · API service architecture -->
<div align="center">

<img src="https://capsule-render.vercel.app/api?type=rect&height=190&color=0:111827,55:1F2937,100:7C2D12&text=RUST%20BACKEND&fontSize=48&fontColor=F9FAFB&fontAlignY=42&desc=Fast%20APIs.%20Clear%20boundaries.%20Code%20you%20can%20reason%20about.&descSize=14&descColor=FED7AA&descAlignY=68" width="100%" alt="Rust Backend — Fast APIs. Clear boundaries. Code you can reason about." />

**A Rust service foundation built around Clean Architecture and Ports & Adapters.**

![Rust](https://img.shields.io/badge/Language-Rust-000000?logo=rust&logoColor=white)
![Actix Web](https://img.shields.io/badge/HTTP-Actix_Web-2D3436)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL-4169E1?logo=postgresql&logoColor=white)
![SQLx](https://img.shields.io/badge/Data-SQLx-5B4638)
![Status](https://img.shields.io/badge/Status-Blueprint-orange)

</div>

---

## The problem this project addresses

A backend service becomes difficult to maintain when HTTP handlers, business rules, SQL queries, configuration, and external integrations all live in the same modules.

Rust Backend is intended to provide a **readable, modular starting point for HTTP APIs**: explicit application use cases, domain rules that do not depend on the web framework, and infrastructure adapters that can be changed without rewriting the core.

> **Current state:** this repository is an architecture and implementation blueprint. The stack and capabilities below describe the intended service, not an already-running API.

## Architecture

```mermaid
flowchart TB
    HTTP[Actix Web / HTTP] --> APP[Application use cases]
    APP --> DOMAIN[Domain rules and types]
    APP --> PORTS[Ports / interfaces]
    DB[PostgreSQL adapter · SQLx] -. implements .-> PORTS
    EXT[External service adapters] -. implement .-> PORTS
    HTTP --> DTO[Request / response DTOs]
    DTO --> APP
```

| Area | Owns | Should not own |
| --- | --- | --- |
| Domain | Entities, invariants, domain errors | HTTP, SQLx, framework configuration |
| Application | Use cases, orchestration, ports | Concrete database or transport details |
| Infrastructure | Database, external services, adapter implementations | Business policy |
| Presentation | Routes, DTOs, HTTP status/error mapping | Persistence logic or domain decisions |
| Shared | Truly cross-cutting types and utilities | Arbitrary dumping ground for unrelated code |

Dependencies should point toward the core. Framework and database code implement the boundaries required by application logic.

## Intended capabilities

- Versioned REST routes and consistent request/response contracts
- PostgreSQL persistence through SQLx and migrations
- Input validation and centralized error mapping
- Environment-driven configuration with safe secret handling
- Middleware for API-key or other authentication needs
- OpenAPI documentation when the API surface is implemented
- Unit and integration tests around use cases and adapters
- Docker-based local development and CI checks

Features will be documented as implemented only after the code and setup are available.

## Planned project layout

```text
src/
├── main.rs              # application bootstrap
├── domain/               # core rules, entities, domain errors
├── application/          # use cases and ports
├── infrastructure/       # database and external adapters
├── presentation/          # Actix routes and transport DTOs
├── config/               # environment and application settings
└── shared/                # genuinely shared utilities
migrations/                # versioned database changes
tests/                     # integration and API tests
```

The final structure should remain idiomatic Rust; layers are boundaries, not a reason to create abstractions for every function.

## Development roadmap

- [ ] Bootstrap the Actix application and validated configuration
- [ ] Add health endpoint and consistent error response format
- [ ] Connect PostgreSQL with SQLx and migrations
- [ ] Implement one complete CRUD use case across the layers
- [ ] Add validation and generated API documentation
- [ ] Add focused unit and integration tests
- [ ] Provide Docker setup and local development guide
- [ ] Configure formatting, Clippy, tests, and CI

## Stack direction

**Rust · Actix Web · PostgreSQL · SQLx · Clean Architecture · OpenAPI · Docker**

Exact dependency versions, environment variables, endpoints, and runnable commands will be documented after they exist in the repository.

## Security and production considerations

A clean architecture is not a security guarantee. Before deployment, a service still needs authentication and authorization appropriate to its use case, input and resource limits, secret management, database access controls, observability, dependency review, and operational testing.

## Contributing

Keep changes aligned with the dependency direction. Explain why a new abstraction is needed, place behavior in the layer that owns it, and include tests or runnable examples for new functionality.

## License

No license has been selected yet. Until a root `LICENSE` file is added, reuse and redistribution terms are not defined.

<div align="center">

*Build APIs with performance—and boundaries you can reason about.*

</div>
