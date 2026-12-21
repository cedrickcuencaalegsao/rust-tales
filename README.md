# Rust Tales

A Laravel-inspired, full-stack Rust framework for building modern, scalable, and high-performance applications.

Rust Tales combines a custom RSX frontend compiler, Dioxus, WebAssembly, and a Rust backend powered by Axum and Tokio. It aims to provide an approachable developer experience while retaining Rust's performance, type safety, and reliability.

## Table of Contents

- [Vision](#vision)
- [Core Technology](#core-technology)
- [Architecture Overview](#architecture-overview)
- [Frontend: RSX and WebAssembly](#frontend-rsx-and-webassembly)
- [Icons and Charts](#icons-and-charts)
- [Backend Architecture](#backend-architecture)
- [Stateless Backend and Distributed State](#stateless-backend-and-distributed-state)
- [API and Communication](#api-and-communication)
- [Database and ORM](#database-and-orm)
- [Authentication and Security](#authentication-and-security)
- [Middleware](#middleware)
- [Caching, Queues, and Storage](#caching-queues-and-storage)
- [Configuration](#configuration)
- [Nginx Integration](#nginx-integration)
- [Docker Deployment](#docker-deployment)
- [CLI](#cli)
- [Repository Structure](#repository-structure)
- [Git Ignore](#git-ignore)
- [Deployment Architecture](#deployment-architecture)
- [Testing and Observability](#testing-and-observability)
- [Development Roadmap](#development-roadmap)
- [License](#license)

---

## Vision

Rust Tales is designed to make full-stack Rust development more approachable without sacrificing control over the underlying system.

The framework takes inspiration from Laravel's developer experience, including:

- CLI commands and application scaffolding.
- Code generators.
- Built-in authentication and authorization.
- Database migrations and ORM abstractions.
- Middleware and routing.
- Queues, events, and notifications.
- Configuration management.
- Frontend components and reusable layouts.
- Integrated development and production tooling.

Unlike a conventional server-rendered web framework, Rust Tales uses a **WebAssembly frontend** as its default web application architecture.

The frontend is written using Rust Tales RSX, compiled into Rust code, and then built into WebAssembly through the Dioxus ecosystem.

The backend is a separate Rust application responsible for business logic, APIs, database operations, authentication, and application services.

## Core Technology

| Area | Technology |
|---|---|
| Main language | Rust |
| Frontend language | Rust Tales RSX (`.rsx`) |
| Frontend framework | Dioxus |
| Frontend output | WebAssembly |
| Backend framework | Axum |
| Async runtime | Tokio |
| Backend architecture | Hexagonal Architecture |
| REST API | Axum |
| GraphQL | async-graphql |
| gRPC | Tonic |
| Serialization | Serde |
| Database | PostgreSQL |
| Database toolkit | SQLx |
| Cache and shared state | Redis |
| Reverse proxy and load balancer | Nginx |
| Containerization | Docker |
| Container orchestration | Docker Compose, Kubernetes, K3s |
| Icons | Lucide through Dioxus-compatible components |
| Charts | Dioxus-compatible chart components |
| Configuration | TOML |
| Validation | garde |
| Logging | tracing |
| CLI | clap |
| API documentation | utoipa |
| Password hashing | Argon2 |
| Authentication | JWT |

Integrations should remain modular. API-only applications should not need frontend dependencies, and frontend-only tooling should not be required by backend crates.

---

## Architecture Overview

Rust Tales consists of two primary application targets:

1. **Frontend:** RSX source compiled into Rust and then WebAssembly.
2. **Backend:** Rust application running on Tokio and Axum.

The frontend and backend communicate through APIs.

```text
                    Browser
                       |
                       v
                WebAssembly App
                       |
                 Dioxus Runtime
                       |
                Rust Tales RSX
                       |
              REST / GraphQL / gRPC-Web
                       |
                       v
                     Nginx
                       |
                       v
                  Axum Backend
                       |
                Application Layer
                       |
                  Domain Layer
                       |
                Ports and Adapters
                   /    |    \
                  v     v     v
             PostgreSQL Redis Storage
```

The backend can run multiple identical instances. Each instance uses shared infrastructure instead of relying on its own local application state.

---

## Frontend: RSX and WebAssembly

Rust Tales introduces its own frontend source format:

```text
.rsx
```

The syntax is inspired by JSX and Dioxus RSX.

The purpose is to provide a readable component-authoring experience while preserving Rust's type system and compile-time guarantees.

### Compilation pipeline

```text
.rsx source
     |
     v
Lexer and Parser
     |
     v
Abstract Syntax Tree
     |
     v
Semantic Analysis
     |
     v
Rust Code Generation
     |
     v
Cargo + Dioxus
     |
     v
Optimized WebAssembly
     |
     v
Browser
```

The RSX compiler is a Rust Tales-owned tool. Dioxus provides the underlying component and rendering ecosystem.

### Example

An illustrative Dioxus-inspired component:

```rust
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    let mut count = use_signal(|| 0);

    rsx! {
        div {
            class: "home-page",
            h1 { "Welcome to Rust Tales" }
            button {
                onclick: move |_| count += 1,
                "Count: {count}"
            }
        }
    }
}
```

The final RSX language specification will define its syntax, component rules, type checking, diagnostics, and code-generation behavior. This example illustrates the intended component model; it does not claim the custom compiler is already implemented.

### Frontend capabilities

- Components and reusable UI elements.
- Component properties and typed parameters.
- Reactive state and hooks.
- Event handling.
- Conditional rendering.
- Iteration and list rendering.
- Fragments and composition.
- Routing and layouts.
- Forms and validation.
- API clients.
- WebSocket connections.
- Browser storage integrations.
- Asset management.
- Hot reload.
- Source maps and compiler diagnostics.
- Lazy loading and code splitting.

### WebAssembly optimization

The framework should optimize for:

- Release-mode compilation.
- Reduced WASM binary size.
- Efficient component rendering.
- Minimal unnecessary JavaScript interoperability.
- Lazy loading of application modules.
- Efficient state updates.
- Browser caching.
- Web Workers where appropriate.
- Async API communication.

WebAssembly does not automatically make every frontend operation faster than JavaScript. Startup time, rendering, memory consumption, bundle size, and responsiveness must be benchmarked.

---

## Icons and Charts

Rust Tales should provide a consistent frontend component API for icons and charts.

### Icon system: Lucide

**Default icon library: Lucide.**

Rust Tales will use Lucide icons through Dioxus-compatible Rust components.

Potential integrations include:

- `dioxus-icons`
- `lucide-dioxus`

The framework should evaluate compatibility with its supported Dioxus version before selecting its default dependency.

The icon system should support:

- Icon size.
- Stroke width.
- Inherited text color.
- CSS classes.
- Responsive styling.
- Selective imports where supported.
- Consistent icon rendering across components.

Rust Tales should expose a unified icon API so applications do not need to depend directly on the underlying icon package.

### Chart system

Rust Tales should provide a dedicated chart abstraction:

```text
rust_tales_charts
```

Supported chart categories should include:

| Chart | Purpose |
|---|---|
| Line | Trends over time |
| Area | Volume and cumulative trends |
| Bar | Category comparisons |
| Stacked Bar | Multiple data series |
| Pie | Proportional distribution |
| Donut | Proportional distribution |
| Gauge | Progress and performance |
| Radar | Multi-dimensional comparisons |
| Scatter | Correlation and distribution |
| Radial | Circular progress and metrics |

The chart API should support typed data inputs, multiple series, labels, legends, tooltips, axes, responsive sizing, themes, loading states, custom formatting, and interactive selection.

Potential Dioxus-compatible integrations include `chartoxus` and `dioxus-charts`. Their maintenance, compatibility, rendering performance, and feature coverage should be evaluated before choosing a default.

The Rust Tales chart API should remain independent of its rendering implementation so the underlying chart engine can be replaced or extended.

### Example chart API

Illustrative API:

```rust
use dioxus::prelude::*;
use rust_tales_charts::prelude::*;

#[component]
fn DashboardChart() -> Element {
    let data = vec![
        ChartPoint::new("January", 120),
        ChartPoint::new("February", 180),
        ChartPoint::new("March", 150),
        ChartPoint::new("April", 240),
    ];

    rsx! {
        LineChart {
            title: "Monthly Revenue",
            data: data,
            responsive: true
        }
    }
}
```

This is a proposed API, not an implemented component.

---

## Backend Architecture

Rust Tales uses **Hexagonal Architecture (Ports and Adapters)** as its default backend architecture.

The objective is to keep business rules independent of frameworks, databases, and external services.

### Architecture layers

```text
backend/src/
├── domain/
├── application/
├── ports/
├── adapters/
│   ├── inbound/
│   │   ├── rest/
│   │   ├── graphql/
│   │   ├── grpc/
│   │   └── cli/
│   └── outbound/
│       ├── postgres/
│       ├── redis/
│       ├── storage/
│       └── email/
└── infrastructure/
```

### Domain layer

Contains entities, value objects, aggregates, domain services, domain events, business invariants, and domain errors.

The domain layer must not depend on Axum, SQLx, Redis, Tonic, or other infrastructure frameworks.

### Application layer

Contains use cases, application services, commands and queries, DTOs, authorization orchestration, transaction boundaries, and application errors.

Application services coordinate business operations through ports.

### Ports

Ports define interfaces that the application needs:

```text
UserRepository
CacheRepository
FileStorage
EmailSender
TokenIssuer
Clock
EventPublisher
TransactionManager
```

### Adapters

Inbound adapters receive external requests:

- REST controllers.
- GraphQL resolvers.
- gRPC services.
- CLI commands.
- Queue consumers.
- Scheduled jobs.

Outbound adapters implement ports:

- PostgreSQL repositories.
- Redis clients.
- Filesystem or S3 storage.
- Email providers.
- External APIs.

### Shared use cases

All communication protocols should invoke the same application use cases.

```text
REST Controller ──────┐
GraphQL Resolver ─────┼──> RegisterUser Use Case
gRPC Service ─────────┘              |
                                     v
                              UserRepository
                                     |
                                     v
                             PostgreSQL Adapter
```

### Dependency rules

- Domain must not depend on infrastructure.
- Application must not depend on delivery frameworks.
- Adapters implement application ports.
- Composition root connects adapters to ports.
- Persistence models should be separated from domain entities where appropriate.
- Middleware must not become a substitute for application business logic.

---

## Stateless Backend and Distributed State

Rust Tales is designed around **stateless, replaceable backend instances**.

A backend instance should be safe to shut down, restart, or replace without losing application state.

Redis provides shared short-lived state, while PostgreSQL remains the durable source of truth.

### Architecture

```text
                  Nginx
                    |
          +---------+---------+
          |         |         |
          v         v         v
        API 1     API 2     API 3
          |         |         |
          +---------+---------+
                    |
          +---------+---------+
          |                   |
          v                   v
        Redis             PostgreSQL
     Shared State        Durable Data
```

### Redis responsibilities

Redis can hold:

- Shared sessions.
- Cache entries.
- Rate-limit counters.
- Temporary application state.
- Distributed locks.
- Transient coordination.
- Pub/Sub messages.
- Queue-related data where configured.

### PostgreSQL responsibilities

PostgreSQL stores durable business data:

- User accounts.
- CRM records.
- Transactions.
- Business documents and metadata.
- Persistent application records.
- Durable job records where required.
- Refresh-token records when configured for database persistence.

Redis must not become the only location for critical business data.

### Shared storage

Uploaded documents, images, and other persistent files must use shared persistent storage or an object-storage service such as S3 or MinIO.

An instance-local upload directory must not be treated as authoritative persistent storage.

### Instance independence

Backend instances must not rely on local memory for sessions, authoritative authentication records, distributed rate-limit counters, durable job state, business records, or persistent uploaded files.

In-memory caches are allowed only as optional, discardable optimizations.

JWT signing and validation must use consistently available keys. Refresh-token revocation must use shared storage.

### Graceful shutdown

Each backend instance should:

1. Mark itself as not ready.
2. Stop receiving new traffic.
3. Finish or safely terminate in-flight requests within a configured grace period.
4. Stop accepting new background jobs.
5. Finish or release active jobs safely.
6. Close database and Redis connections.
7. Flush logs and telemetry.
8. Release distributed locks.
9. Terminate cleanly.

Long-running requests, WebSockets, and streams require explicit drain, close, and reconnect behavior.

### Health and readiness

- `/health`: process liveness.
- `/ready`: whether the instance can accept traffic.
- `/metrics`: metrics endpoint, protected or restricted according to deployment configuration.

Readiness should consider the dependencies required for the instance to serve requests.

### Scaling

Rust Tales should integrate with deployment orchestrators instead of implementing uncontrolled process spawning.

Scaling signals can include CPU, memory, request rate, request latency, active connections, queue depth, and background job throughput.

---

## API and Communication

Rust Tales supports multiple API protocols.

| Protocol | Technology | Primary purpose |
|---|---|---|
| REST | Axum | Standard application APIs |
| GraphQL | async-graphql | Flexible dashboard queries |
| gRPC | Tonic | Service-to-service communication |

### REST

Default prefix:

```text
/api/v1
```

REST is suitable for CRUD operations, authentication, uploads, and integrations.

### GraphQL

Default endpoint:

```text
/graphql
```

GraphQL is intended for flexible frontend queries, especially dashboards that need related information in fewer requests.

### gRPC

Default listener:

```text
50051
```

gRPC uses Tonic and Protocol Buffers. It is suitable for internal service communication, report generation, streaming, and structured file-transfer workflows.

Browsers cannot directly use native gRPC transport in the same way as backend services. Browser-facing gRPC requires a compatible approach such as gRPC-Web and an appropriate proxy.

All protocols must use the same application services and business rules.

---

## Database and ORM

PostgreSQL is the default relational database.

SQLx provides the underlying database access and compile-time query checking where applicable.

The database subsystem should provide:

- Connection pooling.
- Typed query support.
- Query builder.
- Repository abstractions.
- Models and mapping.
- Migrations.
- Seeders.
- Factories.
- Transactions.
- Relationships.
- Pagination.
- Raw SQL support.
- Query logging.
- Connection health monitoring.

Rust Tales should prioritize Rust's type safety rather than attempting to reproduce every dynamic behavior of a PHP ORM.

PostgreSQL is the durable source of truth. Redis is used for caching and shared short-lived state.

---

## Authentication and Security

Rust Tales should provide a built-in authentication subsystem.

### JWT

Default signing algorithm:

```text
EdDSA / Ed25519
```

Optional algorithms may include RS256 and ES256.

Default token lifetimes:

| Token | Lifetime |
|---|---|
| Access token | 15 minutes |
| Refresh token | 7 days |

The authentication system should support token rotation, token revocation, key rotation using `kid`, issuer and audience validation, expiration and not-before validation, optional JWKS support, and shared refresh-token records.

### Browser authentication

Use secure, HttpOnly, SameSite cookies with CSRF protection where appropriate.

API clients may use Bearer tokens.

### Password security

Use Argon2 for password hashing.

### Authentication features

- Registration.
- Login and logout.
- Password reset.
- Email verification.
- Role-based access control.
- Permissions.
- API tokens.
- Session management.
- Multi-factor authentication.
- OAuth2 and OpenID Connect integrations.
- Authentication auditing.

Authentication behavior must remain consistent across backend instances and API protocols.

---

## Middleware

Middleware is built on Axum and Tower.

The framework should expose its own middleware configuration and extension points.

Built-in middleware should include request ID, structured request logging, CORS, distributed rate limiting, JWT authentication, authorization, CSRF protection, request validation, compression, security headers, request timeout, and audit logging.

Middleware can be registered globally, by protocol, by route group, or by individual route.

Example pipeline:

```text
Request
  |
Request ID
  |
Logging
  |
CORS
  |
Distributed Rate Limit
  |
Authentication
  |
Authorization
  |
Validation
  |
Controller / Resolver / Service
  |
Application Use Case
  |
Response
```

Distributed rate-limit counters must use shared infrastructure such as Redis.

---

## Caching, Queues, and Storage

### Redis

The cache subsystem should support shared cache, TTL, cache invalidation, sessions, distributed locks, Pub/Sub, rate limiting, and queue integration.

### Queues

The queue subsystem should support multiple workers, delayed jobs, retries, failed-job storage, job scheduling, job monitoring, and idempotent processing.

Durable jobs must use persistent queue storage or a reliable persistence strategy. Transient Pub/Sub alone is not a durable job queue.

### Storage

Supported storage backends should include local filesystem for development, S3-compatible storage, MinIO, and cloud object storage.

The storage abstraction should support uploads and downloads, streaming, file validation, file-size limits, temporary URLs, metadata, permissions, and shared persistent storage.

---

## Configuration

Rust Tales uses **TOML as its configuration format**.

The framework will not require `.env` files or dotenv as its configuration system.

Example:

```text
config/
├── config.toml
├── server.toml
├── database.toml
├── redis.toml
├── auth.toml
├── nginx.toml
├── middleware.toml
├── graphql.toml
├── grpc.toml
├── storage.toml
└── logging.toml
```

Configuration capabilities:

- Typed configuration.
- Validation.
- Defaults.
- Environment-specific TOML files.
- Versioned configuration.
- CLI overrides.
- Safe reload where supported.
- Protected secrets.

Secrets must never be committed to Git. Use protected files, an operating-system secret store, or a dedicated secret manager.

### Example configuration

```toml
[server]
host = "0.0.0.0"
port = 8080
workers = 4
request_timeout = 30
graceful_shutdown_timeout = 30

[database]
driver = "postgres"
host = "postgres"
port = 5432
max_connections = 20

[redis]
host = "redis"
port = 6379
pool_size = 20

[auth]
algorithm = "EdDSA"
access_token_expiration = 900
refresh_token_expiration = 604800

[api]
rest_prefix = "/api/v1"
graphql_endpoint = "/graphql"
grpc_port = 50051

[nginx]
load_balancing = "least_conn"

[logging]
level = "info"
format = "json"
```

This configuration is illustrative. The final configuration schema and defaults will be defined during implementation.

---

## Nginx Integration

Nginx is a separate reverse proxy and load-balancing service.

Rust Tales should include a dedicated integration crate:

```text
rust_tales_nginx
```

Nginx responsibilities:

- TLS termination.
- Reverse proxy.
- Load balancing.
- WebSocket proxying.
- gRPC proxying.
- Static WASM asset delivery.
- Request-size limits.
- Timeouts.
- Forwarded headers.
- Security configuration.

### Example topology

```text
Browser
   |
Cloudflare (optional)
   |
Nginx
   |
   +---- Backend 1
   |
   +---- Backend 2
   |
   +---- Backend 3
```

The Nginx integration should support:

```bash
rust-tales nginx:generate
rust-tales nginx:validate
rust-tales nginx:reload
rust-tales nginx:status
rust-tales nginx:upstreams
```

Nginx must remain an independent service. Rust Tales may generate and validate its configuration, but it should not directly manage production process creation and termination.

Health-check behavior must be compatible with the deployed Nginx edition and orchestrator.

---

## Docker Deployment

Docker is a first-class deployment target for Rust Tales.

The framework should make it possible to build, package, run, replace, and scale applications using Docker containers.

The default deployment architecture separates the frontend, backend, and infrastructure services.

### Container architecture

```text
                    Internet
                       |
                 Cloudflare (Optional)
                       |
                       v
                  Nginx Container
                       |
              +--------+--------+
              |                 |
              v                 v
       WASM Frontend       Backend Containers
       Static Assets       Axum + Tokio
                                 |
                       +---------+---------+
                       |                   |
                       v                   v
                 PostgreSQL             Redis
                       |
                       v
                 Persistent Data
```

### Container responsibilities

| Container | Responsibility |
|---|---|
| `rust-tales-nginx` | Reverse proxy, TLS, load balancing, static frontend delivery |
| `rust-tales-frontend` | Compiled WebAssembly frontend assets |
| `rust-tales-backend` | Axum application and API services |
| `rust-tales-postgres` | Durable relational database |
| `rust-tales-redis` | Shared cache, sessions, and transient state |

The frontend can be built into static assets and copied into the Nginx image. It does not need a separate runtime container in production if Nginx serves those assets directly.

### Multi-stage Docker builds

Rust Tales should use multi-stage Dockerfiles to separate build dependencies from production runtime dependencies.

The backend build should:

1. Start from a Rust build image.
2. Copy Cargo manifests and dependency metadata.
3. Resolve and compile dependencies.
4. Copy application source.
5. Build the optimized backend binary.
6. Copy only the final executable and required runtime assets into a minimal runtime image.

The frontend build should:

1. Start from a Rust and Dioxus-compatible build environment.
2. Install or access the required WebAssembly target and compiler tooling.
3. Compile `.rsx` source through the Rust Tales compiler.
4. Build the Dioxus frontend into optimized WebAssembly assets.
5. Copy the generated static assets into an Nginx image.

Build images should be separate from runtime images to avoid shipping unnecessary compilers and build tools to production.

### Docker repository files

```text
deploy/
└── docker/
    ├── Dockerfile.backend
    ├── Dockerfile.frontend
    ├── Dockerfile.nginx
    ├── docker-compose.yml
    ├── docker-compose.dev.yml
    ├── docker-compose.prod.yml
    ├── .dockerignore
    ├── entrypoint/
    │   ├── backend.sh
    │   └── frontend.sh
    ├── nginx/
    │   ├── nginx.conf
    │   ├── default.conf
    │   └── upstreams.conf
    └── scripts/
        ├── build.sh
        ├── start.sh
        ├── stop.sh
        ├── restart.sh
        └── logs.sh
```

### Docker Compose

Docker Compose should define the services and their shared networks, volumes, health checks, and startup dependencies.

Illustrative `docker-compose.yml`:

```yaml
services:
  nginx:
    build:
      context: .
      dockerfile: deploy/docker/Dockerfile.nginx
    ports:
      - "80:80"
      - "443:443"
    depends_on:
      - backend
    networks:
      - public
      - internal
    restart: unless-stopped

  backend:
    build:
      context: .
      dockerfile: deploy/docker/Dockerfile.backend
    expose:
      - "8080"
      - "50051"
    volumes:
      - ./config:/app/config:ro
    depends_on:
      postgres:
        condition: service_healthy
      redis:
        condition: service_healthy
    networks:
      - internal
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "/app/rust-tales", "healthcheck"]
      interval: 15s
      timeout: 5s
      retries: 3

  postgres:
    image: postgres:17
    environment:
      POSTGRES_DB: rust_tales
      POSTGRES_USER: rust_tales
      POSTGRES_PASSWORD_FILE: /run/secrets/postgres_password
    secrets:
      - postgres_password
    volumes:
      - postgres_data:/var/lib/postgresql/data
    networks:
      - internal
    restart: unless-stopped
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U rust_tales -d rust_tales"]
      interval: 10s
      timeout: 5s
      retries: 5

  redis:
    image: redis:7-alpine
    command: ["redis-server", "--appendonly", "yes"]
    volumes:
      - redis_data:/data
    networks:
      - internal
    restart: unless-stopped
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 5s
      retries: 5

networks:
  public:
  internal:
    internal: true

volumes:
  postgres_data:
  redis_data:

secrets:
  postgres_password:
    file: ./secrets/postgres_password.txt
```

This Compose example is a starting template. The final health-check command, secret handling, image tags, configuration paths, and service dependencies must match the implemented application.

Production deployments should pin image versions and preferably image digests. Do not use default passwords or commit secret files.

### Running the application

The CLI should eventually support commands such as:

```bash
rust-tales docker:build
rust-tales docker:up
rust-tales docker:down
rust-tales docker:restart
rust-tales docker:logs
rust-tales docker:ps
rust-tales docker:scale --instances 3
```

Equivalent Docker Compose commands should remain available:

```bash
docker compose build
docker compose up -d
docker compose ps
docker compose logs -f
docker compose down
```

To scale backend containers:

```bash
docker compose up -d --scale backend=3
```

The Nginx configuration must be compatible with dynamic backend replicas. A static upstream list does not automatically discover containers created by Compose scaling. Rust Tales should provide a documented discovery approach, such as Docker-aware service discovery, a compatible reverse-proxy integration, or a generated upstream configuration with a safe reload process.

Do not assign fixed host ports or fixed container names to every backend replica when using Compose scaling.

### Docker networking

The default network design separates public and internal traffic.

- Nginx is connected to the public network.
- Backend containers are reachable through the internal application network.
- PostgreSQL and Redis are not exposed publicly by default.
- Backend containers connect to PostgreSQL and Redis using Docker service names.
- Only explicitly required ports should be published to the host.

### Persistent volumes

Docker containers are replaceable. Persistent data must live outside their writable container layers.

Use named volumes or managed persistent storage for:

- PostgreSQL data.
- Redis persistence when required.
- Application files that need local persistence.
- Logs where local retention is required.

For multi-instance production deployments, user uploads should use shared storage or object storage such as S3 or MinIO. A Docker volume attached to one backend container is not automatically shared with other replicas.

### Docker health checks

Each service should expose or implement appropriate health checks.

- Nginx: process and proxy health.
- Frontend: static asset availability.
- Backend: liveness and readiness.
- PostgreSQL: database readiness.
- Redis: Redis availability.

A container being alive does not necessarily mean it is ready to receive application traffic.

### Graceful shutdown

Backend containers must handle Docker termination signals.

When a container receives a termination signal, it should:

1. Mark itself as not ready.
2. Stop accepting new requests.
3. Finish in-flight work within the configured grace period.
4. Stop accepting new background jobs.
5. Finish or release active jobs safely.
6. Close Redis and PostgreSQL connections.
7. Flush logs and telemetry.
8. Exit cleanly.

Docker Compose should configure a suitable `stop_grace_period` so the container has time to shut down gracefully.

### Development and production environments

Rust Tales should provide separate Compose configurations.

**Development:**

- Source-code mounts.
- RSX compiler development mode.
- Hot reload.
- Development database.
- Development Redis.
- Debug logging.
- Local configuration.

**Production:**

- Optimized release binaries.
- Compiled WebAssembly assets.
- Minimal runtime images.
- No development source mounts.
- No compiler toolchains in runtime images.
- Protected secrets.
- Persistent database volumes.
- Shared storage.
- Health checks.
- Graceful shutdown.
- Restart policies.
- Restricted network exposure.

### Docker and horizontal scaling

Docker Compose is suitable for local development, testing, and relatively simple deployments.

For larger deployments requiring automatic scaling and service orchestration, Rust Tales should support Kubernetes or K3s.

The framework should not independently spawn uncontrolled application processes. Scaling should be managed by Docker Compose commands or an orchestrator.

---

## CLI

The primary executable is:

```bash
rust-tales
```

### Application commands

```bash
rust-tales new my-app
rust-tales install
rust-tales dev
rust-tales serve
rust-tales build
rust-tales test
rust-tales doctor
rust-tales update
rust-tales clean
```

### Code generation

```bash
rust-tales make:component Button
rust-tales make:page Dashboard
rust-tales make:layout DashboardLayout
rust-tales make:hook useAuth

rust-tales make:controller UserController
rust-tales make:model User
rust-tales make:service UserService
rust-tales make:middleware AuthMiddleware
rust-tales make:migration create_users
rust-tales make:job SendEmail
```

### Database commands

```bash
rust-tales migrate
rust-tales migrate:rollback
rust-tales migrate:status
rust-tales db:seed
```

### Docker commands

```bash
rust-tales docker:build
rust-tales docker:up
rust-tales docker:down
rust-tales docker:restart
rust-tales docker:logs
rust-tales docker:ps
rust-tales docker:scale --instances 3
```

### Other commands

```bash
rust-tales route:list
rust-tales cache:clear

rust-tales queue:work
rust-tales queue:failed
rust-tales queue:retry

rust-tales nginx:generate
rust-tales nginx:validate
rust-tales nginx:reload

rust-tales deploy:status
rust-tales deploy:scale --instances 3
rust-tales deploy:drain
```

Generators and deployment commands are planned capabilities, not implemented features.

---

## Repository Structure

The framework repository should separate its core crates, frontend compiler, integrations, deployment assets, documentation, examples, and tests.

The complete proposed repository structure is maintained separately below this README.

---

## Git Ignore

The custom RSX compiler may generate Rust source, metadata, cache files, and local tooling dependencies.

These generated files should not be committed to the repository.

The `rust_modules/` directory follows the same general principle as `node_modules/`: it is generated or installed locally and can be recreated through the framework's installation process.

Example `.gitignore`:

```gitignore
/target/
/rust_modules/
/generated/
/frontend/generated/
/dist/
/build/
/frontend/dist/
/dx/

# Docker and local runtime data
/storage/
*.pid

# Local configuration and secrets
/config/local.toml
/config/secrets.toml
*.secret.toml
/secrets/

# Logs and temporary files
*.log
*.tmp
*.temp
*.swp
*.bak

# Operating system and editor files
.DS_Store
Thumbs.db
.idea/
.vscode/
*.iml
```

The root repository should also include a `.dockerignore` appropriate to its Docker build context. It should exclude `.git`, build outputs, local caches, secrets, local storage, and unnecessary development files without excluding required source code or manifests.

Commit:

- `.rsx` source files.
- Rust source files.
- Cargo manifests and lockfiles.
- Public configuration templates.
- Database migrations.
- Protocol Buffer definitions.
- Application assets.
- Dockerfiles and Compose templates.
- Nginx templates.
- Documentation and tests.

Do not commit generated compiler output, local caches, build artifacts, or secrets.

---

## Deployment Architecture

Rust Tales should support deployment to:

- Linux servers.
- Docker.
- Docker Compose.
- Kubernetes.
- K3s.
- Proxmox-hosted virtual machines.
- Cloud VPS providers.
- Office-hosted infrastructure.

### Production topology

```text
                    Internet
                       |
                 Cloudflare
                  (Optional)
                       |
                       v
                     Nginx
                       |
              +--------+--------+
              |                 |
              v                 v
          WASM Assets      Backend Replicas
                                |
                       +--------+--------+
                       |                 |
                       v                 v
                  PostgreSQL           Redis
                       |
                       v
                 Persistent Storage
```

The frontend WebAssembly assets can be served directly by Nginx or another static asset server.

Backend replicas remain stateless and connect to shared infrastructure.

Production deployments should include TLS, database connection pooling, Redis availability and recovery strategy, shared persistent file storage, graceful shutdown, readiness and liveness checks, centralized logs, metrics and distributed tracing, load balancing, and backup and recovery procedures.

Actual capacity must be established through deployment-specific load tests rather than assumed from the framework architecture.

---

## Testing and Observability

### Testing

Rust Tales should provide tools and conventions for:

- Unit tests.
- Integration tests.
- Frontend component tests.
- API tests.
- Database tests.
- Architecture tests.
- End-to-end tests.
- Load tests.
- Security tests.
- Performance benchmarks.
- Docker image and container tests.

Distributed-system tests should verify that sessions remain available across backend instances, replacing an instance does not lose durable data, rate limiting is consistent across instances, background jobs are not lost during worker replacement, Redis failures and recovery behave predictably, and graceful shutdown handles in-flight work correctly.

### Observability

The framework should support:

- Structured logging.
- Request IDs.
- Distributed tracing.
- OpenTelemetry.
- Error reporting.
- CPU and memory metrics.
- Request latency and throughput.
- Database connection metrics.
- Redis metrics.
- Queue metrics.
- Health and readiness endpoints.
- Container-aware metrics.

Metrics should identify the backend instance and deployment environment that produced them.

---

## Development Roadmap

The following is an aspirational development plan. The actual schedule should be adjusted based on implementation complexity and available development time.

| Version | Focus |
|---|---|
| 0.1 | Core, workspace, Hexagonal Architecture, configuration |
| 0.2 | Axum, Tokio, server lifecycle, Nginx integration |
| 0.3 | REST, routing, middleware, validation |
| 0.4 | PostgreSQL, repositories, ORM abstractions, migrations |
| 0.5 | Authentication, JWT, authorization, security |
| 0.6 | RSX language, lexer, parser, AST, code generation |
| 0.7 | Dioxus integration, WASM frontend, frontend tooling |
| 0.8 | GraphQL and gRPC |
| 0.9 | Redis, queues, events, storage, icons, charts, Docker, observability |
| 1.0 | Documentation, testing, benchmarks, stable release |

### Suggested implementation order

1. Create the Cargo workspace.
2. Define crate boundaries and dependency rules.
3. Implement `rust_tales_core`.
4. Establish Hexagonal Architecture conventions.
5. Implement TOML configuration.
6. Create the application template.
7. Implement backend bootstrap and composition root.
8. Integrate Tokio and Axum.
9. Define application ports and initial adapters.
10. Integrate PostgreSQL and migrations.
11. Integrate Redis shared cache and sessions.
12. Ensure authentication and application state work across multiple instances.
13. Implement graceful shutdown and readiness.
14. Test multi-instance behavior.
15. Design the RSX language specification.
16. Implement the lexer, parser, and AST.
17. Implement Rust code generation.
18. Integrate Dioxus.
19. Build optimized WebAssembly assets.
20. Implement `rust_modules/` installation and compiler caching.
21. Implement CLI development and build commands.
22. Integrate icons and the chart abstraction.
23. Implement GraphQL and gRPC.
24. Add queues, events, storage, and observability.
25. Implement backend, frontend, and Nginx Docker images.
26. Create development and production Compose configurations.
27. Test container health, persistent volumes, graceful shutdown, and backend replacement.
28. Complete documentation, security testing, and benchmarks.

---

## Version Strategy

| Version | Target |
|---|---|
| 0.1 | Core, architecture, configuration |
| 0.2 | Server, Axum, Tokio, Nginx |
| 0.3 | REST, routing, middleware |
| 0.4 | Database, ORM abstractions, migrations |
| 0.5 | Authentication and security |
| 0.6 | RSX compiler |
| 0.7 | Dioxus and WebAssembly frontend |
| 0.8 | GraphQL and gRPC |
| 0.9 | Redis, queues, storage, frontend integrations, Docker |
| 1.0 | Stable framework |
| 1.1 | Multitenancy |
| 1.2 | Advanced ORM capabilities |
| 1.3 | Extension ecosystem |
| 2.0 | Advanced distributed capabilities |

---

## License

Rust Tales uses a dual-license model:

**MIT OR Apache-2.0**

Developers may choose either license when using, modifying, and distributing Rust Tales.

- [MIT License](https://opensource.org/license/mit)
- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

The repository should include:

```text
LICENSE-MIT
LICENSE-APACHE
NOTICE
```

Third-party dependencies, icons, chart integrations, and other bundled assets retain their respective licenses. Their license obligations must be reviewed and documented separately.

The Rust Tales name and logo may also be governed by a separate trademark policy.

---

## Project Philosophy

Rust Tales aims to combine:

- The developer experience of Laravel.
- The component model of Dioxus.
- The portability of WebAssembly.
- The performance and safety of Rust.
- The flexibility of Hexagonal Architecture.
- The scalability of stateless backend services.
- The reliability of PostgreSQL and Redis-backed shared infrastructure.
- The portability of Docker-based deployment.

The framework should remain modular, explicit, testable, and production-oriented.

**Rust Tales — Write Rust. Build the Web. Tell Your Story.**
