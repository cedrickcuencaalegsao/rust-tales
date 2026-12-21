# Rust Tales — Development Roadmap

> **Proposed timeline:** 12 months  
> **Target:** Rust Tales 1.0  
> **Project type:** Full-stack Rust framework with a custom `.rsx` frontend language, WebAssembly output, and a stateless backend architecture.

This roadmap is a development plan, not a statement that the listed features already exist. A phase is complete only when its acceptance criteria are met by working code and tests.

## Project vision

Rust Tales aims to provide a Laravel-inspired developer experience for building high-performance full-stack applications in Rust.

- **Frontend:** Custom `.rsx` authoring language, Dioxus integration, and browser-side WebAssembly.
- **Backend:** Axum and Tokio, organized using Hexagonal Architecture (Ports and Adapters).
- **APIs:** REST, GraphQL, and gRPC.
- **Persistence:** PostgreSQL with SQLx.
- **Shared infrastructure:** Redis for cache, sessions, rate limits, and transient coordination.
- **Deployment:** Nginx, Docker, Docker Compose, Kubernetes, and K3s.
- **Configuration:** TOML-based configuration; no dotenv dependency.
- **Developer tooling:** `rust-tales` CLI, generators, testing utilities, and documentation.

PostgreSQL remains the durable source of truth. Redis is for shared short-lived state and coordination, not a replacement for durable business storage.

## Roadmap at a glance

| Phase | Target period | Main outcome |
|---|---|---|
| 1 | Month 1 | Workspace, core, configuration, CLI foundation |
| 2 | Month 2 | Axum backend runtime |
| 3 | Month 3 | PostgreSQL persistence |
| 4 | Month 4 | Authentication and security |
| 5 | Months 5–6 | `.rsx` language and compiler |
| 6 | Month 7 | Dioxus and WebAssembly frontend |
| 7 | Month 8 | GraphQL and gRPC |
| 8 | Month 9 | Redis and distributed infrastructure |
| 9 | Month 10 | Nginx and Docker deployment |
| 10 | Month 11 | Developer experience and ecosystem |
| 11 | Month 12 | Testing, optimization, and release candidate |
| 12 | Release milestone | Rust Tales 1.0 |

The schedule is an ambitious target for a solo developer. Adjust dates based on implementation complexity, test coverage, and available time.

---

## Phase 1 — Project foundation

**Target:** Month 1

Establish the workspace, coding conventions, shared types, and architectural boundaries before implementing application features.

### Tasks

- [x] Configure the Cargo workspace and crate manifests.
- [x] Establish crate naming and dependency conventions.
- [x] Implement `rust_tales_core`.
- [x] Define shared error and result types.
- [x] Implement the TOML configuration loader.
- [x] Add typed configuration validation and defaults.
- [x] Establish Hexagonal Architecture conventions.
- [x] Set up structured logging with `tracing`.
- [x] Create the CLI entry point using `clap`.
- [x] Configure formatting and linting.
- [ ] Set up GitHub Actions for formatting, linting, and tests.
- [x] Write initial architecture documentation.

### Deliverable

A valid Rust Tales workspace with a working CLI foundation, core crate, configuration loader, and automated CI checks.

### Acceptance criteria

- The workspace builds successfully.
- Configuration can be loaded from TOML and validated.
- Errors are returned consistently.
- CI runs formatting, linting, and tests.
- Crate dependency rules are documented and followed.

## Phase 2 — Backend runtime

**Target:** Month 2

Build the backend application runtime using Axum and Tokio.

### Tasks

- [ ] Initialize the Axum server.
- [ ] Implement application lifecycle management.
- [ ] Implement routing and route groups.
- [ ] Define request and response abstractions.
- [ ] Add REST API support.
- [ ] Build the middleware pipeline.
- [ ] Add request ID handling.
- [ ] Add request logging and tracing.
- [ ] Implement liveness and readiness endpoints.
- [ ] Implement graceful shutdown.
- [ ] Define the composition root for wiring adapters and application services.

### Deliverable

A functioning Rust Tales backend that can start, serve REST requests, report health, and shut down gracefully.

### Acceptance criteria

- A generated or example application can start the server.
- Routes can be registered and invoked.
- Middleware executes in a documented order.
- Readiness changes during shutdown.
- In-flight requests are drained or terminated according to a documented policy.

## Phase 3 — Database and persistence

**Target:** Month 3

Build the PostgreSQL persistence layer using SQLx while keeping database details outside the domain layer.

### Tasks

- [ ] Implement database configuration.
- [ ] Add connection pooling.
- [ ] Define repository ports.
- [ ] Implement PostgreSQL repository adapters.
- [ ] Add migration management.
- [ ] Add seeders and test factories.
- [ ] Implement transaction support.
- [ ] Add query utilities and pagination.
- [ ] Support raw SQL where needed.
- [ ] Add database health monitoring.
- [ ] Document domain-to-persistence mapping.

### Deliverable

A backend that can reliably persist and retrieve application data through repository interfaces.

### Acceptance criteria

- Migrations can be applied and rolled back safely.
- Repository implementations satisfy their port contracts.
- Transactions behave correctly.
- Integration tests use a real PostgreSQL instance.
- Domain code does not depend directly on SQLx or PostgreSQL adapters.

## Phase 4 — Authentication and security

**Target:** Month 4

Establish reusable authentication, authorization, and application security foundations.

### Tasks

- [ ] Implement Argon2 password hashing.
- [ ] Implement JWT authentication with Ed25519 (EdDSA) as the default.
- [ ] Support access and refresh tokens.
- [ ] Implement refresh-token rotation and revocation.
- [ ] Validate token issuer, audience, expiry, and other required claims.
- [ ] Support signing-key rotation and key identifiers.
- [ ] Implement role-based access control.
- [ ] Implement permissions and authorization middleware.
- [ ] Add CSRF protection for cookie-based browser authentication.
- [ ] Configure CORS and security headers.
- [ ] Add authentication audit events.
- [ ] Document secure cookie and bearer-token usage.

### Deliverable

A reusable authentication and authorization system that works consistently across backend instances.

### Acceptance criteria

- Passwords are stored only as secure password hashes.
- Expired, invalid, and revoked tokens are rejected.
- Refresh-token rotation is enforced.
- Authorization is checked at the application boundary.
- Authentication works when requests are served by different backend instances.

## Phase 5 — RSX language and compiler

**Target:** Months 5–6

Build the custom `.rsx` language tooling. This is a major independent subsystem and should have its own grammar, tests, diagnostics, and compatibility strategy.

### Planned compilation pipeline

```text
.rsx source
    |
    v
Lexer
    |
    v
Parser
    |
    v
Abstract Syntax Tree (AST)
    |
    v
Semantic Analysis
    |
    v
Rust Code Generation
    |
    v
Cargo / Dioxus
    |
    v
Optimized WebAssembly
```

### Tasks

- [ ] Define the `.rsx` language goals and grammar.
- [ ] Define token types and source spans.
- [ ] Implement the lexer.
- [ ] Implement the parser.
- [ ] Design the Abstract Syntax Tree.
- [ ] Implement semantic analysis.
- [ ] Implement Rust code generation.
- [ ] Integrate generated Rust with Dioxus.
- [ ] Add compiler diagnostics and actionable error messages.
- [ ] Preserve source locations for diagnostics.
- [ ] Integrate compiler execution into the CLI.
- [ ] Add parser, semantic, and code-generation tests.
- [ ] Define generated-file and cache behavior.

### Illustrative syntax

The following is an example of the intended direction, not a finalized grammar:

```jsx
component Welcome(props) {
    <div class="welcome">
        <h1>Hello, {props.name}!</h1>
    </div>
}
```

### Deliverable

A compiler that can translate a supported `.rsx` component into valid Rust code that integrates with Dioxus.

### Acceptance criteria

- Valid source compiles into deterministic Rust output.
- Invalid source produces useful diagnostics.
- Compiler tests cover valid and invalid syntax.
- Generated output can be built by Cargo.
- Generated files and local compiler caches are excluded from version control.

## Phase 6 — Frontend and WebAssembly

**Target:** Month 7

Connect the RSX compiler to the frontend runtime and produce browser-ready WebAssembly assets.

### Tasks

- [ ] Integrate Dioxus.
- [ ] Implement the WASM compilation pipeline.
- [ ] Define component and props behavior.
- [ ] Implement state and reactive updates.
- [ ] Add hooks and event handling.
- [ ] Add conditional and list rendering.
- [ ] Implement frontend routing.
- [ ] Add forms and validation integration.
- [ ] Implement a typed API client.
- [ ] Add static asset management.
- [ ] Add loading and error boundaries where appropriate.
- [ ] Measure startup time, bundle size, memory, and rendering performance.

### Deliverable

A browser-side frontend authored in `.rsx` and compiled to WebAssembly.

### Acceptance criteria

- A sample application renders in a supported browser.
- Component state and events work.
- Frontend routing works.
- The frontend can communicate with the backend.
- Optimized WASM assets can be served as static files.
- Performance claims are supported by measurements rather than assumptions.

## Phase 7 — API ecosystem

**Target:** Month 8

Add GraphQL and gRPC while ensuring all transports use the same application use cases.

### Tasks

- [ ] Integrate async-graphql.
- [ ] Implement GraphQL queries and mutations.
- [ ] Add authorization and validation to GraphQL operations.
- [ ] Add subscriptions where justified.
- [ ] Integrate Tonic for gRPC.
- [ ] Define Protocol Buffer contracts.
- [ ] Add gRPC service registration.
- [ ] Add gRPC-Web support for browser clients where required.
- [ ] Share application services across REST, GraphQL, and gRPC.
- [ ] Document API versioning and compatibility.

### Deliverable

One backend application exposing REST, GraphQL, and gRPC interfaces over shared application logic.

### Acceptance criteria

- Each protocol can invoke the same use cases.
- Authorization and validation rules are consistent.
- Protocol-specific transport types do not leak into the domain layer.
- Browser gRPC access uses a compatible gRPC-Web path or gateway.

## Phase 8 — Distributed infrastructure

**Target:** Month 9

Implement shared infrastructure so backend replicas can be added or removed without losing authoritative application state.

### Tasks

- [ ] Implement Redis connection management.
- [ ] Add shared caching and expiration.
- [ ] Add shared session storage.
- [ ] Implement distributed rate limiting.
- [ ] Add distributed locks where necessary.
- [ ] Implement background jobs and workers.
- [ ] Add retries, delayed jobs, and failed-job handling.
- [ ] Implement idempotency for retried work.
- [ ] Add application events and listeners.
- [ ] Add durable event delivery through a persistent queue or outbox pattern where required.
- [ ] Implement shared file storage.
- [ ] Add S3 and MinIO adapters.
- [ ] Define Redis failure and recovery behavior.

### Deliverable

A backend that can run across multiple instances without depending on instance-local authoritative state.

### Acceptance criteria

- Sessions and rate limits are shared across instances.
- Shutting down one backend does not lose durable business data.
- Persistent uploads are stored in shared storage.
- Durable jobs survive worker replacement.
- Redis is not treated as the sole store for critical business records.
- Multi-instance and failure-recovery tests pass.

## Phase 9 — Nginx and Docker deployment

**Target:** Month 10

Make deployment a first-class part of the framework.

### Tasks

- [ ] Implement Nginx configuration generation.
- [ ] Configure REST and GraphQL reverse proxying.
- [ ] Configure gRPC proxying.
- [ ] Add WebSocket proxy support.
- [ ] Add TLS, headers, request limits, and timeouts.
- [ ] Create a multi-stage backend Dockerfile.
- [ ] Create a frontend WASM build stage.
- [ ] Create an Nginx image for static frontend assets and proxying.
- [ ] Create Docker Compose development configuration.
- [ ] Create Docker Compose production configuration.
- [ ] Add health checks and startup dependencies.
- [ ] Configure graceful container shutdown.
- [ ] Define backend replica discovery and Nginx upstream updates.
- [ ] Add persistent volumes for PostgreSQL and required services.
- [ ] Keep production secrets outside source control.
- [ ] Document Kubernetes and K3s deployment paths.

### Deliverable

A complete Docker-based deployment environment for a Rust Tales application.

### Acceptance criteria

- A sample application can be built using multi-stage Docker builds.
- Docker Compose starts the application and its dependencies.
- PostgreSQL and Redis are not publicly exposed by default.
- Backend replicas do not require fixed host ports.
- Nginx can route to active backend replicas using a verified discovery or configuration-reload mechanism.
- Persistent data survives container replacement.
- Health checks and graceful shutdown work.

> **Important:** A static Nginx upstream list does not automatically discover newly scaled Docker Compose containers. Implement service discovery, a compatible proxy integration, or safe configuration generation and reload. Do not assume Nginx Open Source provides every active health-check feature.

## Phase 10 — Developer experience and ecosystem

**Target:** Month 11

Improve the framework's day-to-day developer experience and add reusable UI and development tools.

### Tasks

- [ ] Complete CLI project generation.
- [ ] Add component, page, and layout generators.
- [ ] Add controller and service generators.
- [ ] Add model and migration generators.
- [ ] Add middleware and job generators.
- [ ] Implement development hot reload.
- [ ] Integrate Lucide icons behind a Rust Tales API.
- [ ] Build the `rust_tales_charts` abstraction.
- [ ] Add testing utilities.
- [ ] Generate API documentation.
- [ ] Complete starter templates.
- [ ] Write practical examples and guides.

### Deliverable

A developer-friendly framework with reusable tooling, templates, and UI integrations.

### Acceptance criteria

- CLI generators produce valid, buildable code.
- Hot reload works in the supported development workflow.
- Icon and chart APIs are documented.
- Starter templates can be built and run.
- Examples demonstrate recommended architecture.

## Phase 11 — Testing and optimization

**Target:** Month 12

Prioritize stability, compatibility, security, and measured performance over adding major new features.

### Tasks

- [ ] Complete unit and integration tests.
- [ ] Add architecture boundary tests.
- [ ] Complete RSX compiler test coverage.
- [ ] Add frontend browser tests.
- [ ] Test multi-instance session continuity.
- [ ] Test graceful shutdown and instance draining.
- [ ] Test Redis failure and recovery.
- [ ] Test Docker deployment and replacement.
- [ ] Run load and stress tests.
- [ ] Optimize WASM bundle size.
- [ ] Measure backend latency and throughput.
- [ ] Review memory use and connection pools.
- [ ] Perform dependency and security audits.
- [ ] Review documentation and migration instructions.
- [ ] Record known limitations.

### Deliverable

A tested release candidate with documented performance results and known limitations.

### Acceptance criteria

- Critical application flows have automated tests.
- Multi-instance and shutdown tests pass.
- No known critical security issue remains unresolved.
- Benchmarks are reproducible and documented.
- Installation and deployment instructions are verified.

## Phase 12 — Rust Tales 1.0

**Target:** Stable release milestone

### Tasks

- [ ] Freeze and review public APIs.
- [ ] Finalize crate versions and compatibility.
- [ ] Publish eligible crates to crates.io.
- [ ] Publish CLI binaries for supported platforms.
- [ ] Publish framework documentation.
- [ ] Publish starter templates and examples.
- [ ] Establish semantic versioning.
- [ ] Establish maintenance and security policies.
- [ ] Publish release notes and migration guidance.
- [ ] Tag the 1.0 release.

### Deliverable

A stable Rust Tales 1.0 release with documented supported features and compatibility guarantees.

---

## Crate development order

Build crates in dependency layers. Avoid implementing every crate in parallel before the foundational interfaces are stable.

| Order | Crates | Priority |
|---|---|---|
| 1 | `rust_tales_core`, `rust_tales_config`, `rust_tales_logging` | Critical |
| 2 | `rust_tales_server`, `rust_tales_axum`, `rust_tales_routing` | Critical |
| 3 | `rust_tales_middleware`, `rust_tales_rest` | Critical |
| 4 | `rust_tales_database`, `rust_tales_postgres`, `rust_tales_orm`, `rust_tales_migrations` | Critical |
| 5 | `rust_tales_auth`, `rust_tales_jwt`, `rust_tales_security`, `rust_tales_validation` | Critical |
| 6 | `rust_tales_rsx`, `rust_tales_frontend` | Critical |
| 7 | `rust_tales_graphql`, `rust_tales_grpc` | High |
| 8 | `rust_tales_cache`, `rust_tales_queue`, `rust_tales_storage`, `rust_tales_events` | High |
| 9 | `rust_tales_nginx` and Docker deployment assets | High |
| 10 | `rust_tales_icons`, `rust_tales_charts`, `rust_tales_hot_reload` | Medium |
| 11 | `rust_tales_monitoring`, `rust_tales_testing`, `rust_tales_macros` | High |

The CLI should be developed incrementally alongside these crates rather than postponed until the end.

## Milestone acceptance checklist

A milestone is complete only when the behavior works in a runnable example and has appropriate tests.

| Milestone | Required proof |
|---|---|
| M1 | CLI creates and validates a project |
| M2 | Backend starts and serves REST requests |
| M3 | Backend reads and writes PostgreSQL |
| M4 | Authentication works across backend instances |
| M5 | `.rsx` compiles into valid Rust |
| M6 | Browser runs the compiled WASM frontend |
| M7 | REST, GraphQL, and gRPC share application logic |
| M8 | Multiple instances share state correctly |
| M9 | Docker Compose deploys the application |
| M10 | CLI generators and developer tooling work |
| M11 | Tests and benchmarks meet documented targets |
| M12 | Rust Tales 1.0 is released |

## First reference application

Build a small application called `rust-tales-demo` and use it to validate framework integration continuously.

### Planned features

- [ ] Login and registration.
- [ ] Dashboard with charts.
- [ ] User management.
- [ ] CRUD operations.
- [ ] PostgreSQL persistence.
- [ ] Redis sessions and cache.
- [ ] REST and GraphQL APIs.
- [ ] At least one gRPC service.
- [ ] `.rsx` frontend components.
- [ ] WebAssembly frontend.
- [ ] Docker Compose deployment.

The reference application should remain small enough to understand, but broad enough to exercise the framework's main capabilities.

## First 30 days

Start with the foundation and a working backend. Do not begin by implementing every planned subsystem.

### Week 1 — Workspace and architecture

- [ ] Initialize the Cargo workspace.
- [ ] Configure crate manifests.
- [ ] Establish dependency rules.
- [ ] Create the core error-handling system.

### Week 2 — Configuration and CLI

- [ ] Implement TOML configuration.
- [ ] Implement tracing and logging.
- [ ] Create the CLI entry point.
- [ ] Implement `rust-tales new`.

### Week 3 — Backend runtime

- [ ] Implement the Axum server.
- [ ] Add REST routing.
- [ ] Add request ID middleware.
- [ ] Add health and readiness endpoints.

### Week 4 — Lifecycle and verification

- [ ] Add graceful shutdown.
- [ ] Create a working example application.
- [ ] Add CI and automated tests.
- [ ] Document the initial architecture.

## Release stages

### Stage A — MVP

**Target:** Months 1–7

Build the core backend, database, authentication, RSX compiler, and WebAssembly frontend.

**Goal:** Developers can create and run a complete Rust Tales application.

### Stage B — Production-ready infrastructure

**Target:** Months 8–10

Add GraphQL, gRPC, Redis, distributed infrastructure, Nginx, and Docker.

**Goal:** Applications can be deployed and scaled reliably.

### Stage C — Ecosystem and 1.0

**Target:** Months 11–12

Complete tooling, testing, optimization, documentation, and release preparation.

**Goal:** Publish a stable framework with verified capabilities and clear compatibility guarantees.

## Architectural rules to preserve throughout development

1. **Keep the RSX compiler independently testable.** Treat grammar, lexer, parser, AST, semantic analysis, code generation, and diagnostics as distinct compiler stages.
2. **Enforce Hexagonal Architecture.** Domain code must not depend on Axum, SQLx, Redis, or Tonic.
3. **Make statelessness testable.** Run multiple replicas and verify that replacing an instance does not lose sessions, durable data, or queued work.
4. **Keep PostgreSQL authoritative.** Redis should hold shared short-lived state and coordination data, not the only copy of critical business records.
5. **Use shared storage for persistent uploads.** Instance-local filesystems must not be the source of truth when multiple replicas serve requests.
6. **Measure performance.** Do not promise that WebAssembly or a particular deployment topology is faster without benchmarks.
7. **Separate planned features from implemented features.** Update documentation and release notes as capabilities become real.
8. **Prefer a small working release over many empty crates.** A vertical slice that builds, runs, and is tested is more valuable than a large scaffold with no implementation.

## Immediate next objective

The first major objective is a working `rust-tales new` command that generates an application capable of starting an Axum server.

That vertical slice establishes the project creation workflow and gives later features a stable foundation.
