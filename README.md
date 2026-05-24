# kcard

Single-user, self-hosted Kanban / thinking-surface for research and
personal knowledge work. Drivable from a browser, a terminal, **and**
an AI agent over MCP. Replaces Vikunja on the homelab `kubsdb` node.

- **Rust workspace** — `kcard-core` (domain + SQL), `kcard-api`
  (axum REST), `kcard-cli` (clap + reqwest), `kcard-mcp` (rmcp stdio).
- **SvelteKit 2 / Svelte 5** web UI with Tailwind v4.
- **Postgres 16** is the only persistence.
- **Distroless** single-image deployment.

## A note on portability

This repository is tailored to my homelab — hostnames like `kubsdb` /
`kai`, an `ansible-k` deployment role, an external `kubsdb-net` Docker
network, and a handful of opinionated defaults baked into
[deploy/](deploy/) and [.specify/](.specify/). Nothing in `kcard-core`,
`kcard-api`, `kcard-cli`, `kcard-mcp`, or `web/` depends on any of
that — they're a clean Rust + SvelteKit + Postgres stack — but the
deployment glue will need light tweaking to fit elsewhere
(image registry, compose network, Postgres credentials, CORS origins).

If you're adapting it for your own environment, this is exactly the
kind of mechanical, well-scoped refactor an agentic coding assistant
(Claude Code, Copilot agent mode, Aider, etc.) can knock out in one
session — point it at this README, [docs/setup.md](docs/setup.md),
and [deploy/](deploy/), and ask it to retarget for your hostnames and
registry.

## Quick start

```bash
docker build -t kcard:dev .
docker compose -f deploy/compose.yml up -d
open http://localhost:8080
```

Full setup paths (local dev, single-image, ansible-k production) live
in [docs/setup.md](docs/setup.md).

## Documentation

- [Architecture](docs/architecture.md) — components, crate boundaries,
  data model, error contracts, deployment topologies.
- [Setup](docs/setup.md) — paths A/B/C plus configuration reference.
- [Usage](docs/usage.md) — Web UI, CLI commands, MCP tool registration.
- [Specification](docs/specification.md) — as-built consolidated spec.

## Spec Kit artifacts

- [Plan](specs/001-card-management/plan.md)
- [Spec](specs/001-card-management/spec.md)
- [Tasks](specs/001-card-management/tasks.md)
- [Constitution](.specify/memory/constitution.md)

## Surfaces at a glance

| Surface | Entry point          | Talks to             |
| ------- | -------------------- | -------------------- |
| Web     | `web/` (SvelteKit)   | `kcard-api` (HTTP)   |
| CLI     | `kcard` binary       | `kcard-api` (HTTP)   |
| MCP     | `kcard-mcp` binary   | `kcard-core` (direct, stdio MCP) |

All three route writes through the same `kcard-core` repositories so
invariants (rank monotonicity, destructive-delete gate, status
auto-rank) cannot be bypassed.

## License

MIT. See [LICENSE](LICENSE).
