# kcard — Setup

Three supported paths, mirroring [quickstart.md](../specs/001-card-management/quickstart.md).

## Path A — Local development (hot reload)

```bash
git clone <repo> kcard && cd kcard

# 1. Database only
docker compose -f deploy/compose.dev.yml up -d postgres
export DATABASE_URL='postgres://kcard:kcard@localhost:5432/kcard'

# 2. Migrations
cargo install sqlx-cli --no-default-features --features rustls,postgres
sqlx database create
sqlx migrate run --source crates/kcard-core/migrations

# 3. API
cargo run -p kcard-api       # http://localhost:8080

# 4. Web (separate shell)
cd web && pnpm install
PUBLIC_KCARD_API=http://localhost:8080 pnpm dev   # http://localhost:5173

# 5. CLI smoke
cargo run -p kcard-cli -- cards list
```

## Path B — Single-image quick try

```bash
docker build -t kcard:dev .
docker compose -f deploy/compose.yml up -d
open http://localhost:8080
```

Override the image for prod use:

```bash
KCARD_IMAGE=ghcr.io/<org>/kcard:vX.Y.Z \
  docker compose -f deploy/compose.yml up -d
```

## Path C — ansible-k production (kubsdb host)

See [../deploy/ansible-k/README.md](../deploy/ansible-k/README.md).
Requires `vault_kcard_db_url` and an `external: kubsdb-net` Docker
network on the target host.

## Configuration reference

See [architecture.md](architecture.md#configuration). Key knobs:

- `DATABASE_URL` (required)
- `KCARD_LISTEN_ADDR` (`0.0.0.0:8080`)
- `KCARD_CORS_ORIGINS` (comma-separated allowlist; empty = same-origin only)
- `KCARD_LOG` (tracing-subscriber EnvFilter — `info`, `debug`, `kcard_api=debug`, …)
- `KCARD_ENV` (`prod` → JSON logs, `dev` → human logs)

## Verifying

```bash
curl -fsS http://localhost:8080/api/health
cargo run -p kcard-cli -- cards list
```

## Tests

```bash
cargo test --workspace                  # Rust unit+integration
cd web && pnpm test                     # Web unit
cd web && pnpm e2e                      # Playwright (requires running stack)
bash scripts/smoke-compose.sh           # End-to-end Docker smoke
```
