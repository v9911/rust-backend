# Rust Backend

> A reusable, production-oriented foundation for building Rust HTTP APIs with clear boundaries and maintainable architecture.

![Rust](https://img.shields.io/badge/Rust-backend-000000?logo=rust&logoColor=white) ![Actix Web](https://img.shields.io/badge/Actix-Web-2D3436) ![PostgreSQL](https://img.shields.io/badge/PostgreSQL-database-4169E1?logo=postgresql&logoColor=white) ![Status](https://img.shields.io/badge/status-in%20development-orange)

Rust Backend aims to provide a clear starting point for API services without mixing HTTP handlers, business rules, database access, and infrastructure concerns into one layer.

The focus is **explicit boundaries, understandable modules, and a practical path from learning project to production-minded service.**

## 🎯 Goals

- Use Rust and Actix Web to build asynchronous HTTP APIs.
- Keep domain and application logic independent of transport and persistence.
- Organize code around Clean Architecture / Ports & Adapters.
- Make database access, validation, and error handling explicit.
- Provide documentation, tests, and a repeatable local environment.
- Favor a structure that can grow without becoming difficult to navigate.

## 🏛️ Architecture direction

| Layer | Responsibility |
| --- | --- |
| Domain | Core entities, rules, and domain-level errors |
| Application | Use cases, orchestration, and ports/interfaces |
| Infrastructure | PostgreSQL, SQLx, external services, concrete adapters |
| Presentation | Actix routes, request/response DTOs, HTTP mapping |
| Shared | Cross-cutting utilities only when genuinely reusable |

Dependencies should point inward: infrastructure and presentation implement or call application contracts; core business rules should not depend on Actix Web or SQLx.

## 🧩 Planned capabilities

- REST endpoints and versioned route organization
- PostgreSQL persistence with SQLx and migrations
- Request validation and consistent error responses
- Environment-based configuration
- Middleware for authentication/API keys and request concerns
- OpenAPI documentation and Swagger UI
- Unit, integration, and API tests
- Docker-based local development
- CI checks for formatting, linting, and tests

The list describes the intended foundation; features will be marked complete as they are implemented.

## 🗂️ Possible module layout

- src/main.rs — application bootstrap
- src/config/ — configuration
- src/domain/ — entities and rules
- src/application/ — use cases and ports
- src/infrastructure/ — database and external adapters
- src/presentation/ — HTTP routes and DTOs
- src/shared/ — genuinely shared utilities
- migrations/ — database migrations
- tests/ — integration tests

The final structure may evolve to keep the project idiomatic Rust and avoid unnecessary abstraction.

## 🗺️ Roadmap

- [ ] Establish application bootstrap and configuration
- [ ] Add health endpoint and error response conventions
- [ ] Connect PostgreSQL through SQLx
- [ ] Implement a sample CRUD use case
- [ ] Introduce validation and API documentation
- [ ] Add integration tests and Docker setup
- [ ] Configure CI for fmt, clippy, and test runs

## 🛠️ Stack

**Rust · Actix Web · PostgreSQL · SQLx · Clean Architecture · OpenAPI · Docker**

## 🚀 Getting started

Setup and run instructions will be documented after the initial working service and its environment configuration are in place. Never commit real secrets; use a documented example environment file instead.

## 🤝 Contributions

Contributions should preserve architectural boundaries, include tests where practical, and explain any new abstraction or dependency.

## 📄 License

License information will be added before the project is distributed for broader reuse.

---

*Build APIs with performance—and boundaries you can reason about.*
