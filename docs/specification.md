# kcard — System Specification

Consolidated, post-implementation system specification per Constitution
Principle I. The original requirements live in
[specs/001-card-management/spec.md](../specs/001-card-management/spec.md);
this document captures the **as-built** system.

## Purpose

Single-user, self-hosted Kanban / thinking-surface. Three coequal
surfaces — Web UI, CLI, MCP — over a small, fixed schema in Postgres.
Designed to replace Vikunja on a homelab Postgres node and be drivable
by AI agents.

## Functional surface (as-built)

- Six-column Kanban (Backlog · Research · OnDeck · Active · Done · Cut)
  with drag-rank within and across columns; ranks survive restart.
- Card metadata: title (required), status, project, category, tags[],
  description (markdown, sanitized), archived flag, monotonic
  `NUMERIC` rank, created/updated timestamps.
- Comments per card (id, body, created_at, updated_at); `(edited)`
  surfaces when `updated_at != created_at`. Cascade delete with parent
  card.
- Filter/search: status (OR), project, category, tags (AND),
  case-insensitive substring search over title+description, include-cut
  and include-archived toggles.
- System config (singleton row): `enable_destructive_delete` gate
  enforced uniformly across REST, CLI, and MCP.

## Non-functional surface

- Pure Rust workspace (4 crates) + SvelteKit 2 web client.
- Postgres 16 is the only persistence; no caches, no extra services.
- All three surfaces share `kcard-core` for invariants.
- Single distroless Docker image (`gcr.io/distroless/cc-debian12:nonroot`)
  bundling api + mcp + built web assets.
- Two deployment topologies: bundled-Postgres compose, and
  ansible-k-managed external Postgres on `kubsdb-net`.
- CORS allowlist via `KCARD_CORS_ORIGINS` env (no `*` default).

## Stable wire contracts

- [contracts/rest-api.openapi.yaml](../specs/001-card-management/contracts/rest-api.openapi.yaml)
- [contracts/mcp-tools.json](../specs/001-card-management/contracts/mcp-tools.json)
- [contracts/cli.md](../specs/001-card-management/contracts/cli.md)

Wire-stable error codes: `validation_error`, `not_found`,
`delete_disabled`, `internal`. CLI exit-code mapping: 0/1/2/3/4/5
(success/generic/usage/validation/not_found/delete_disabled).

## What is intentionally out of scope

- Multi-user authentication, RBAC, sharing. (Single-user system.)
- Notifications, reminders, due dates, calendar integration.
- Plugins or extensibility surface beyond the MCP toolset.
- Realtime updates (no WebSocket layer; client polls/reloads on demand).
- Mobile-native client (responsive web only).

## Crate / file map

See [architecture.md](architecture.md) for the as-built component
diagram and crate dependency graph. Source-of-truth artifacts:

- Domain & SQL: `crates/kcard-core/src/{card,comment,config,repo,error}.rs`
  + `crates/kcard-core/migrations/`
- REST: `crates/kcard-api/src/{lib,routes,extract,error}.rs`
- CLI: `crates/kcard-cli/src/{main,client,output,cmd/*}.rs`
- MCP: `crates/kcard-mcp/src/{main,tools}.rs`
- Web: `web/src/{lib,routes}/**`

## Success criteria (post-implementation)

See [specs/001-card-management/checklists/success-criteria.md](../specs/001-card-management/checklists/success-criteria.md)
for the SC-001 .. SC-010 verification record.
