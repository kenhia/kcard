# kcard — Architecture

Authoritative system-wide architecture per Constitution Principle II.
Synthesizes [research.md](../specs/001-card-management/research.md),
[data-model.md](../specs/001-card-management/data-model.md), and
[contracts/](../specs/001-card-management/contracts/).

## Component overview

```text
┌──────────────┐    ┌─────────────────┐    ┌──────────────┐
│ web (Svelte) │◀──▶│  kcard-api       │◀──▶│  Postgres 16 │
│   (browser)  │HTTP│  axum + sqlx     │SQL │  cards/comments/
└──────────────┘    │  (REST)          │    │  config       │
                    └────────┬────────┘    └──────▲──────┘
┌──────────────┐    ┌────────▼────────┐           │
│   kcard CLI  │HTTP│  reqwest client │           │ direct
│ (terminal)   │───▶│  → REST         │           │
└──────────────┘    └─────────────────┘           │
                                                  │
┌──────────────┐    ┌─────────────────┐           │
│  AI agent    │MCP │   kcard-mcp     │───────────┘
│ (stdio)      │───▶│  rmcp stdio     │ direct (kcard-core)
└──────────────┘    └─────────────────┘
```

Three entry points (REST, CLI, MCP) **all** route writes through the
same `kcard-core` repositories so domain invariants (rank monotonicity,
destructive-delete gate, status auto-rank) cannot be bypassed by any
client. REST is the only client that goes through HTTP — CLI is just a
thin HTTP wrapper, and MCP talks to `kcard-core` directly.

## Crate boundaries (Rust workspace)

| Crate         | Owns                                                              | Depends on              |
| ------------- | ----------------------------------------------------------------- | ----------------------- |
| `kcard-core`  | Domain types, repos, SQL, migrations, `connect()`                 | sqlx, time, uuid        |
| `kcard-api`   | axum router, extractors, error envelope, CORS, REST handlers      | `kcard-core`, axum      |
| `kcard-cli`   | clap parser, reqwest blocking client, table/JSON/YAML output      | (none from workspace)   |
| `kcard-mcp`   | rmcp `ServerHandler` exposing 14 tools from `contracts/mcp-tools` | `kcard-core`, rmcp      |

`kcard-cli` deliberately does **not** depend on `kcard-core` — it only
sees the REST surface, exercising the same path third-party clients
would use.

## Data model (essentials)

See [data-model.md](../specs/001-card-management/data-model.md) for the
full ERD + invariants. The two long-lived tables:

- `cards (id, title, status, project, category, tags[], description, archived, rank::numeric, created_at, updated_at)`
- `comments (id, card_id, body, created_at, updated_at)` with `ON DELETE CASCADE`
- `config (singleton bool PK = TRUE, enable_destructive_delete bool)`

Ranking uses `NUMERIC` so the midpoint of two adjacent ranks is always
representable (Invariant I6 / I7 — never run out of space without an
explicit rebalance).

## Web stack

- SvelteKit 2 + Svelte 5 runes (`.svelte.ts` for rune-stateful stores).
- Tailwind v4 CSS-first via `@theme` block in `web/src/app.css`.
- Markdown rendering: `marked@15` + `dompurify@3` (sanitization).
- vitest for unit, Playwright for e2e (deferred until a running stack).

## Configuration

| Env var                  | Default                  | Consumer        |
| ------------------------ | ------------------------ | --------------- |
| `DATABASE_URL`           | (required)               | api, mcp        |
| `KCARD_LISTEN_ADDR`      | `0.0.0.0:8080`           | api             |
| `KCARD_CORS_ORIGINS`     | empty (same-origin only) | api             |
| `KCARD_LOG`              | `info`                   | api, mcp        |
| `KCARD_ENV`              | `prod` (JSON logs)       | api             |
| `KCARD_SERVER`           | `http://localhost:8080`  | cli             |
| `KCARD_FORMAT`           | auto (TTY→table)         | cli             |
| `NO_COLOR`               | unset                    | cli             |

No `*` CORS default by design — research decision D15. Production
deployments must enumerate allowed origins.

## Error contracts

All three surfaces share the same stable wire codes from
`CoreError::error_code()`:

| Code               | HTTP | CLI exit | MCP `is_error` payload code |
| ------------------ | ---- | -------- | --------------------------- |
| `validation_error` | 400  | 3        | `validation_error`          |
| `not_found`        | 404  | 4        | `not_found`                 |
| `delete_disabled`  | 409  | 5        | `delete_disabled`           |
| `internal`         | 500  | 1        | `internal`                  |

## Deployment topologies

(a) **Single host** — `deploy/compose.yml` (bundled Postgres).
(b) **ansible-k** — `deploy/ansible-k/` (joins external `kubsdb-net`,
    shared Postgres). See [deploy/ansible-k/README.md](../deploy/ansible-k/README.md).
