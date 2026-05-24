# Phase 0 — Research & Decisions

**Spec**: [spec.md](spec.md)  
**Date**: 2026-05-23  
**Status**: All technical unknowns resolved.

This document records the technology decisions, alternatives weighed,
and constraints that shape the implementation plan. Constitution
references are by section name.

---

## D1. Storage engine — PostgreSQL (not SQLite)

**Decision**: PostgreSQL 16 via `sqlx` with the `postgres` driver.

**Rationale**:
- Target deployment (`ansible-k` on `kubs0`) already runs PostgreSQL
  on the `kubsdb` data host. kcard replaces Vikunja (also Postgres-
  backed on kubsdb), so Postgres is the established convention.
- A single backend (Postgres) keeps SQL, type mapping, full-text
  search, and migration semantics consistent between local dev and
  prod. Dual SQLite/Postgres support would violate
  *Simplicity & Intentional Design*.
- Postgres gives `to_tsvector` / `tsquery` for free, which makes the
  case-insensitive substring search in FR-011 a trivial extension
  point if we later need ranked full-text.

**Alternatives considered**:
- *SQLite + sqlx*: matches the planning doc and simplifies local dev
  (no extra container), but creates two deploy code paths and forces
  schema/feature divergence from the production target.
- *Postgres + diesel*: typed query builder is nice, but the sync API
  and codegen step add ceremony for a CRUD service. Async sqlx with
  compile-time-checked queries (`sqlx::query!`) hits a better
  sweet spot.

**Spec impact**: The planning doc mentioned SQLite; the spec's
deployment requirements (FR-025) were widened to allow either bundled
Postgres (local) or external Postgres (prod). Storage engine itself
is now Postgres in all paths.

---

## D2. Web framework — `axum` (Rust)

**Decision**: `axum` 0.7+ on `tokio` 1.x, with `tower` middleware
(`tower-http` for CORS, tracing, static-file serving, compression).

**Rationale**:
- Modern, async, tower-based — composable middleware reuses across
  REST and (where applicable) MCP transports.
- Largest active ecosystem in Rust web in 2026; aligns with what most
  Rust-shaped library/example code targets.
- First-class `serde` integration → trivial JSON in/out for REST and
  MCP.
- Built-in static-file serving (`tower-http::services::ServeDir`)
  lets the same binary serve the SvelteKit build at `/` and the API
  at `/api/*`.

**Alternatives considered**:
- *actix-web*: actor-based, slightly faster in micro-benchmarks,
  more mature. No advantage at this scale; ecosystem traction has
  shifted to axum.
- *poem*, *salvo*, *rocket*: smaller communities; no specific feature
  win for this app.

---

## D3. Database access — `sqlx` with compile-time-checked queries

**Decision**: `sqlx` 0.8+ with `postgres`, `runtime-tokio`, `tls-rustls`,
and `macros` features. Use the `sqlx::query!` / `sqlx::query_as!`
macros for compile-time validation against a live database during
development, with `sqlx prepare` generating an offline cache
(`.sqlx/`) committed to the repo so CI and the Docker build do not
need a live DB.

**Rationale**:
- Native async, native Postgres, simple migrations via
  `sqlx::migrate!()` reading a `migrations/` directory.
- Compile-time SQL validation catches schema drift at `cargo check`,
  which directly supports the Code Standards Gate.

**Alternatives considered**:
- *sea-orm*: nicer for relations across many entities; overkill for
  two tables.
- *diesel*: see D2.
- *tokio-postgres* (raw): forces us to hand-roll the bits sqlx gives
  for free (param binding, row mapping, migrations).

---

## D4. Migrations — `sqlx migrate`

**Decision**: Versioned SQL files in `crates/kcard-core/migrations/`,
applied at server startup with `sqlx::migrate!().run(&pool).await?`.
Forward-only; no automatic downgrades.

**Rationale**: Single-user system; downgrade ceremony is wasted code.
Forward-only with a clear changelog suffices.

---

## D5. CLI — `clap` v4 + `reqwest`

**Decision**:
- Argument parsing: `clap` v4 with the `derive` feature.
- HTTP client: `reqwest` (blocking client to keep CLI synchronous and
  startup fast; the `rustls-tls` feature avoids the OpenSSL toolchain
  dependency).
- Output: `serde_json` for `--json`; plain text default. Honor
  `NO_COLOR` and TTY detection via `is-terminal`.

**Rationale**:
- `clap` derive is idiomatic, ergonomic, and self-documenting.
- A blocking reqwest client keeps the CLI binary small and removes
  the need for a tokio runtime in the CLI process.

**Alternatives considered**:
- *async CLI with tokio*: unjustified complexity for sequential CLI
  calls.
- *ureq / minreq*: smaller deps, but reqwest's API ergonomics and
  rustls integration pay back the size.

---

## D6. MCP — `rmcp` (official Rust SDK)

**Decision**: Use the `rmcp` crate to expose the MCP surface defined
in spec FR-022 / FR-023.

**Rationale**: Official SDK; tracks the spec; minimizes hand-rolled
JSON-RPC plumbing.

**Transport**: stdio (the default for locally registered MCP servers
launched by an agent). HTTP/SSE transport can be added later without
changing the tool definitions.

**Internal architecture**: The MCP server depends on the same
`kcard-core` crate the REST server uses, so business logic and
validation live in exactly one place. MCP tools are thin wrappers
that translate JSON arg structs into core operations and translate
core results / errors into MCP responses.

---

## D7. Web UI — SvelteKit 2 / Svelte 5 + TypeScript + Tailwind

**Decision**:
- Framework: SvelteKit 2 with Svelte 5 (runes), TypeScript strict
  mode, built via Vite.
- Styling: TailwindCSS v4 (CSS-first config). Dark theme is the
  default and only theme in v1 (FR-017 only mandates a dark
  default).
- DnD: `svelte-dnd-action` for both inter-column status changes and
  intra-column rank reordering.
- Markdown rendering: `marked` for parsing + `DOMPurify` for
  sanitization (FR-016 + edge case on embedded scripts).
- Build target: SvelteKit `adapter-static` produces a static SPA;
  the Rust backend serves the build directory and falls back to
  `index.html` for client routes.

**Rationale**:
- Smaller bundles, simpler reactivity model than React, fewer
  ceremonial files for a single-user solo tool.
- First-class TypeScript and DnD library ecosystem suit the Kanban
  drag-and-drop story.
- Static-output build means the Rust binary can serve everything
  without a separate web container.

**Alternatives considered**:
- *React + Vite*: works, but more deps and ceremony with no offsetting
  feature win.
- *Server-rendered SvelteKit (node adapter)*: would force a separate
  node runtime in the image. Not worth it for this app.

---

## D8. Container layout — single image, two compose topologies

**Decision**: Build one published image
`ghcr.io/<org>/kcard:vX.Y.Z` containing the Rust binary and the
SvelteKit static build (`/app/web/`). The image is runnable in two
documented topologies (per FR-025):

1. **Local / standalone** (`deploy/compose.yml`):
   - `kcard` service (image or local build) + `postgres:16` service
   - kcard reads `DATABASE_URL=postgres://kcard:kcard@db:5432/kcard`
   - Postgres data on a named volume.

2. **ansible-k handoff** (`deploy/ansible-k/` reference templates):
   - `kcard` service only, joined to `kubsdb-net`
   - `DATABASE_URL` points at kubsdb's Postgres (managed externally)
   - Vault keys `vault_kcard_db_password`, `vault_kcard_admin_token`
     wired by ansible-k role; `no_log: true` on templating tasks
   - No host port published; ingress story owned by ansible-k.

**Rationale**:
- Mirrors the established ansible-k pattern (Vikunja, unpoller)
  exactly: pinned ghcr image, compose templated at
  `/datastore/<svc>/`, attached to `kubsdb-net`.
- Local compose remains a one-command developer experience that
  does not depend on kubsdb.

**Image hygiene**:
- Multi-stage Dockerfile: Rust build stage (cargo-chef for layer
  caching), Node build stage for the web, distroless or
  `gcr.io/distroless/cc-debian12` runtime stage.
- Pinned base image digests; semver tags only — never `latest` (per
  the ansible-k convention).

---

## D9. Cargo workspace layout

**Decision**: Multi-crate workspace at the repo root.

| Crate | Purpose |
|-------|---------|
| `kcard-core` | Domain model, validation, repository traits, sqlx queries, migrations. Single source of truth for business logic. |
| `kcard-api` | axum HTTP server: REST handlers, OpenAPI doc, CORS, static-asset serving, startup wiring. Depends on `kcard-core`. |
| `kcard-cli` | clap-based CLI binary using `reqwest` against a configured base URL. |
| `kcard-mcp` | rmcp server exposing tools that call into `kcard-core` directly (no HTTP hop). |

The web app lives in `web/` as a sibling SvelteKit project (not a
Cargo crate).

**Rationale**:
- Keeps interfaces (REST, CLI, MCP) thin and substitutable around a
  single domain core (*Architecture First*).
- CLI talks to the REST API (real network) to validate the API
  contract during use; MCP talks to the core directly to avoid an
  unnecessary HTTP hop on the local box.

---

## D10. Testing strategy

**Decision (per *TDD* + *Code Standards Gate*)**:

| Layer | Tooling | Scope |
|-------|---------|-------|
| Rust unit | `cargo test` per crate | Pure functions in `kcard-core` (validation, status transitions, rank computation). |
| Rust integration | `cargo test` in `kcard-api/tests/` and `kcard-core/tests/` against an ephemeral Postgres (`sqlx::test` or testcontainers-rs) | Repository queries, HTTP handler contracts, MCP tool round-trips. |
| Web unit | `vitest` | Component logic, store reducers, markdown sanitization. |
| Web E2E | `playwright` | Happy-path flows: create → drag → search → comment → archive. Run only on demand / pre-release, not every commit. |

`sqlx::test` (preferred) creates an isolated database per test,
applies migrations, and tears down. Falls back to testcontainers if
needed for full PG features.

---

## D11. Auto-rank within column — fractional `rank` (NUMERIC)

**Decision**: `rank` column is `NUMERIC` (Postgres arbitrary precision).
"Top of column" = `(min(rank) for that status) - 1.0`. Manual reorder
between two cards picks `(prev.rank + next.rank) / 2`. Periodic
rebalance only if precision becomes a measured problem (it won't at
single-user scale).

**Rationale**: Avoids index-shuffling writes on every reorder; one
write per drag. Standard pattern (Trello / Linear / Jira all use this
or a string-based variant).

**Alternatives considered**:
- *Integer with full reshuffle*: O(n) writes per reorder.
- *LexoRank (string-based)*: more complex; fractional NUMERIC is
  enough at this scale.

---

## D12. Soft-removal semantics — three concentric mechanisms

Implements spec assumptions and FR-005 / FR-013 / FR-029 / FR-034:

| Mechanism | Field | Visibility | Reversible | Gated |
|-----------|-------|-----------|-----------|-------|
| `Cut` status | `status = 'Cut'` | Hidden from default views; visible with "Show Cut" toggle. | Yes (change status). | No. |
| Archive | `archived = true` (boolean) | Hidden from default views; visible with "Show Archived" toggle. Orthogonal to status. | Yes (`POST /cards/{id}/unarchive`). | No. |
| Hard delete | row removed | n/a | **No.** | Yes — `enable_destructive_delete` config flag (default false). |

The destructive-deletion gate is enforced at the `kcard-core` layer
so all interfaces (REST, CLI, MCP) inherit the same check.

---

## D13. Configuration & secrets

**Decision**:
- Single source of truth: environment variables, loaded at startup
  via `figment` or hand-rolled. Optional `.env` for local dev.
- Required keys: `DATABASE_URL`, `KCARD_LISTEN_ADDR`
  (default `0.0.0.0:8080`), `KCARD_LOG` (tracing filter),
  `KCARD_ENABLE_DESTRUCTIVE_DELETE` (default `false`),
  `KCARD_CORS_ORIGINS` (CORS, comma-separated; defaults to empty
  — no cross-origin allowed unless explicitly configured).
- Optional: `KCARD_DATA_DIR` for any file outputs (none in v1).
- ansible-k surface: every secret-bearing env is fed from a
  `vault_kcard_*` Ansible variable in the ansible-k role template.

**Rationale**: Aligns with the ansible-k convention (`vault_*` keys
templated into compose env) and keeps config explicit at the process
boundary (*Simplicity & Intentional Design*).

---

## D14. Observability

**Decision**: `tracing` + `tracing-subscriber` with JSON output in
non-dev mode, pretty in dev. Each request gets a trace span with
method, path, status, latency. Error responses are structured
(`{error: {code, message, fields?}}`) and never include stack traces
in non-debug mode (FR-028). No Prometheus endpoint in v1 — that's a
follow-up if observability needs to plug into kubsdb's Prometheus.

---

## D15. CORS & network model

**Decision**: CORS origins driven by `KCARD_CORS_ORIGINS`
(comma-separated allow-list). No wildcard default — cross-origin
requests are blocked unless the operator opts in. The local-compose
path sets the dev origin (e.g. `http://localhost:5173` for the
SvelteKit dev server); the ansible-k overlay sets the LAN proxy
host(s).

**Rationale**: Single-user system on a trusted network (FR-026,
FR-027). The boundary is the user's network, not the API.

---

## D16. Cross-platform CLI (Linux + Windows)

**Decision**: `kcard-cli` builds for `x86_64-unknown-linux-gnu`
(primary) and `x86_64-pc-windows-msvc` / `aarch64-apple-darwin`
(best-effort, not gated on CI in v1). `rustls` (no OpenSSL) keeps
cross-compilation simple. `is-terminal` for TTY detection works on
both platforms; `NO_COLOR` is honored uniformly.

---

## D17. Markdown safety

**Decision**: Backend stores raw markdown. Frontend renders with
`marked` and sanitizes the resulting HTML with `DOMPurify` (default
allowlist + an explicit deny on `<script>`, `on*` handlers, and
`javascript:` URLs). Backend does NOT pre-render — keeps source of
truth canonical.

---

## D18. Pagination — deferred (per spec assumption)

No pagination in v1. List endpoints return the full filtered set.
If a query ever returns > 5,000 rows we revisit (won't happen at
single-user scale).

---

## D19. Auth — explicitly none

Per spec FR-027. The image MUST NOT add a token / basic-auth layer
"just in case". Network boundary is the only access control. If a
proxy (ansible-k handoff) wants to add auth, it does so externally.

---

## Open Items

None. All decisions resolved; ready for Phase 1.
