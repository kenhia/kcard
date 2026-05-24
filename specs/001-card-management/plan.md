# Implementation Plan: Card Management

**Branch**: `001-card-management` | **Date**: 2026-05-23 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from [spec.md](spec.md)

## Summary

kcard is Ken's personal Kanban-style card system, replacing Vikunja on
the `kubsdb` host. The first feature ships the full single-user
workflow: capture cards into a six-column Kanban (Backlog → Research →
OnDeck → Active → Done → Cut) with project/category/tags/markdown
description; list, filter (project + category + ANDed tags), and
substring-search across title + description; edit/comment/archive
cards with the destructive-delete operation gated behind a single
runtime toggle; and reach the system from three surfaces (Web UI, CLI,
MCP) all backed by one REST API.

The implementation is a Rust workspace (`kcard-core`, `kcard-api`,
`kcard-cli`, `kcard-mcp`) on **axum + tokio + sqlx + PostgreSQL 16**,
with a **SvelteKit 2 / Svelte 5 (runes) + TailwindCSS v4** web UI
built to a static bundle and served by the Rust API. The whole thing
ships as one multi-stage Docker image runnable in two documented
topologies (local bundled Postgres, and ansible-k on `kubsdb` against
external Postgres on `kubsdb-net`). Decisions and rationale live in
[research.md](research.md); the data shape lives in
[data-model.md](data-model.md); the external surfaces are in
[contracts/](contracts/); and end-to-end first-run steps are in
[quickstart.md](quickstart.md).

## Technical Context

**Language/Version**: Rust 1.75+ (workspace); TypeScript 5+ on Node 20+ (web)  
**Primary Dependencies**:  
- Backend: `axum` 0.7+, `tokio` 1.x, `tower-http` (CORS, trace, static-file), `sqlx` 0.8+ with `postgres + runtime-tokio + tls-rustls + macros`, `serde`, `serde_json`, `time`, `rust_decimal`, `tracing`, `tracing-subscriber`, `thiserror`, `anyhow`.  
- CLI: `clap` v4 derive, `reqwest` blocking + rustls, `is-terminal`, `serde_yaml`, `comfy-table`.  
- MCP: `rmcp` (official Rust SDK) over stdio, depends directly on `kcard-core`.  
- Web: SvelteKit 2 / Svelte 5 (runes), TailwindCSS v4, `svelte-dnd-action`, `marked`, `dompurify`, Playwright.  
**Storage**: PostgreSQL 16 (sqlx, forward-only migrations under `crates/kcard-core/migrations/`, offline query cache `.sqlx/` checked in)  
**Testing**: `cargo test` workspace-wide; `testcontainers` for ephemeral Postgres in integration tests; `vitest` for web unit; Playwright for e2e against the compose-built stack  
**Target Platform**: Linux server (single Docker image, distroless cc-debian12 runtime); CLI builds for Linux x86_64/aarch64 and macOS arm64  
**Project Type**: Web service + multi-binary workspace (single repo, no submodules)  
**Performance Goals**: Spec is single-user; functional targets only (SC-001..010). p95 page interactions under 200 ms locally; default Kanban view assumed < 5,000 active cards — no pagination in v1.  
**Constraints**: No authentication (FR-027 — single-user, network-bounded); destructive deletion off by default (FR-034); markdown description rendered safely (sanitized via DOMPurify after marked); CORS configured for known origins only (research.md D15); structured JSON logging in prod, pretty in dev.  
**Scale/Scope**: Personal use (single user). Card count expected in the low thousands; comments low tens per card; tag/project/category cardinality low hundreds. No tenancy.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-checked after Phase 1 design.*

Constitution version: 1.0.0 — [.specify/memory/constitution.md](../../.specify/memory/constitution.md).

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Spec-Driven Development (SDD) | ✅ Pass | All work scoped to [spec.md](spec.md); clarifications resolved (see [../planning/clarifications.md](../planning/clarifications.md)); ad-hoc changes (archive) folded into FR-029..030 + SC-010 before planning began. `docs/specification.md` polish-phase update lands in `tasks.md` Phase 9 (T077). |
| II. Architecture First | ✅ Pass | Architecture captured across [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/); `docs/architecture.md` synthesized in `tasks.md` Phase 9 (T073). Decisions D1-D19 record rationale. |
| III. Test-Driven Development (TDD) | ✅ Pass (gate at task level) | Per-story tests are mandatory; each task in `tasks.md` defines its acceptance test up-front (test tasks precede implementation tasks within every user-story phase). Integration tests required for REST contract, MCP surface, CLI ↔ API, UI ↔ API (per Principle III). Test-strategy decisions are documented in research.md D10. |
| IV. Code Standards Gate | ✅ Pass | Stack now fixed → Python and TS/React blocks in `constitution.md` Pre-Commit Checks will be pruned in the documentation user story; Rust + TS/Svelte blocks retained. `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `prettier --check`, `eslint`, `svelte-check`, `vitest run`, Playwright are all required to pass before commit. |
| V. Documentation | ✅ Pass (gate at iteration close) | README, `docs/architecture.md`, `docs/setup.md`, `docs/usage.md` updates land in `tasks.md` Phase 9 (T073–T076), not as a follow-up. |
| VI. Quality & Observability | ✅ Pass | Consistent error shape defined in [contracts/rest-api.openapi.yaml](contracts/rest-api.openapi.yaml) `Error` schema (`code` + `message` + optional `fields`), mirrored by MCP error codes ([contracts/mcp-tools.json](contracts/mcp-tools.json) `errorCodes`) and CLI exit codes ([contracts/cli.md](contracts/cli.md)). CLI honors `NO_COLOR`, auto-formats JSON when piped (FR-022). Structured `tracing` everywhere; no raw stack traces escape in non-debug mode. |
| VII. Simplicity & Intentional Design | ✅ Pass | No auth (FR-027). No pagination v1 (research D18). No Prometheus, no per-card audit log, no soft-delete table — Cut + archived + hard-delete-gated covers the requirement. Fractional NUMERIC ranks instead of an LWW CRDT. Distinct values are queries, not a metadata table. |

**Result**: No violations. Complexity Tracking table empty.

## Project Structure

### Documentation (this feature)

```text
specs/001-card-management/
├── plan.md                              # This file
├── spec.md                              # Feature specification
├── research.md                          # Phase 0 — decisions D1-D19
├── data-model.md                        # Phase 1 — schema + invariants
├── quickstart.md                        # Phase 1 — first-card walkthrough
├── contracts/
│   ├── rest-api.openapi.yaml            # REST surface (OpenAPI 3.1)
│   ├── mcp-tools.json                   # MCP tool schemas (rmcp / stdio)
│   └── cli.md                           # CLI command surface
├── checklists/
│   └── requirements.md                  # /speckit.checklist — all pass
└── tasks.md                             # Phase 2 — NOT created by /speckit.plan
```

### Source Code (repository root)

```text
kcard/                                   # workspace root
├── Cargo.toml                           # [workspace] members = ["crates/*"]
├── Cargo.lock
├── rust-toolchain.toml                  # pin stable
├── .sqlx/                               # offline query cache (committed)
├── Dockerfile                           # multi-stage; cargo-chef + distroless
├── crates/
│   ├── kcard-core/                      # domain + sqlx repos + migrations
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── card.rs                  # Card, CardStatus, validation
│   │   │   ├── comment.rs               # Comment
│   │   │   ├── config.rs                # SystemConfig + destructive-delete gate
│   │   │   ├── repo.rs                  # sqlx Postgres repository
│   │   │   └── error.rs                 # CoreError + error code mapping
│   │   ├── migrations/                  # forward-only, sqlx::migrate!()
│   │   │   └── 0001_init.sql
│   │   └── tests/                       # integration (testcontainers)
│   ├── kcard-api/                       # axum HTTP layer + static-file serve
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── routes/
│   │   │   │   ├── cards.rs
│   │   │   │   ├── comments.rs
│   │   │   │   ├── metadata.rs          # projects/categories/tags
│   │   │   │   ├── config.rs
│   │   │   │   └── health.rs
│   │   │   ├── error.rs                 # CoreError → HTTP response
│   │   │   └── static_ui.rs             # serves web/build/
│   │   └── tests/                       # contract tests against OpenAPI
│   ├── kcard-cli/                       # `kcard` binary
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── client.rs                # reqwest blocking
│   │   │   ├── output.rs                # table/json/yaml + NO_COLOR
│   │   │   └── cmd/                     # one module per subcommand
│   │   └── tests/                       # assert_cmd
│   └── kcard-mcp/                       # MCP server (stdio)
│       ├── src/
│       │   ├── main.rs                  # rmcp stdio bootstrap
│       │   └── tools.rs                 # tool wiring → kcard-core
│       └── tests/
├── web/                                 # SvelteKit 2 / Svelte 5
│   ├── package.json
│   ├── svelte.config.js                 # adapter-static
│   ├── tailwind.config.ts               # Tailwind v4
│   ├── playwright.config.ts
│   ├── src/
│   │   ├── routes/                      # Kanban, list, card detail
│   │   ├── lib/
│   │   │   ├── api/                     # typed REST client
│   │   │   ├── components/
│   │   │   └── markdown.ts              # marked + DOMPurify
│   │   └── app.css                      # Tailwind entry
│   └── tests/                           # vitest + Playwright
├── deploy/
│   ├── compose.yml                      # Topology (a) — bundled Postgres
│   ├── compose.dev.yml                  # Local dev — postgres only
│   └── ansible-k/                       # Topology (b) — pointers + sample
│       ├── README.md
│       └── compose.yml.j2.sample        # for kubsdb-net + external Postgres
├── docs/
│   ├── architecture.md                  # synthesized in tasks.md Phase 9
│   ├── setup.md
│   └── usage.md
└── README.md
```

**Structure Decision**:

- **Multi-crate Rust workspace** (`crates/kcard-{core,api,cli,mcp}`) — chosen to give MCP a direct, in-process dependency on the core (no HTTP hop) while keeping the CLI a thin reqwest client and the API a thin axum adapter. Justified by research.md D9.
- **Co-located web UI** (`web/`) — single repo so the Dockerfile can build both halves from one checkout and the API can embed the static bundle.
- **Deploy directory** (`deploy/`) — keeps the two documented topologies (FR-025) discoverable, with the ansible-k sample as a starter template rather than the live role (the role lives in `~/ansible-k` per ops convention).
- No additional sub-projects (no separate `backend/` + `frontend/` split; the Rust workspace *is* the backend, and `web/` is the UI). This satisfies Principle VII (Simplicity).

## Complexity Tracking

> Fill ONLY if Constitution Check has violations that must be justified.

*None — all gates pass cleanly.*
