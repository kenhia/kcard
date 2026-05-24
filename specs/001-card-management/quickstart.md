# kcard Quickstart

End-to-end "fresh clone to first card" for both local development and
the bundled-image quick-try. See [plan.md](plan.md) and
[research.md](research.md) for *why* the stack looks like this.

---

## Prerequisites

- Rust 1.75+ (`rustup default stable`)
- Node 20+ and `pnpm` (`corepack enable && corepack prepare pnpm@latest --activate`)
- Docker / Docker Compose v2
- `sqlx-cli` for migrations: `cargo install sqlx-cli --no-default-features --features rustls,postgres`
- (Optional) `just` for command shortcuts

---

## Path A — Local development (hot-reload, against bundled Postgres)

```bash
# 1. Clone
git clone https://github.com/<org>/kcard.git
cd kcard

# 2. Bring up only the database
docker compose -f deploy/compose.dev.yml up -d postgres
export DATABASE_URL='postgres://kcard:kcard@localhost:5432/kcard'

# 3. Apply migrations
sqlx database create
sqlx migrate run --source crates/kcard-core/migrations

# 4. (Once) regenerate the offline query cache after schema changes
cargo sqlx prepare --workspace -- --tests

# 5. Run the API server
cargo run -p kcard-api
# → listens on http://localhost:8080, serves API only

# 6. In another shell, run the web UI in dev mode
cd web
pnpm install
PUBLIC_KCARD_API=http://localhost:8080 pnpm dev
# → SvelteKit dev server on http://localhost:5173 with HMR

# 7. Smoke-test the CLI
cargo run -p kcard-cli -- --server http://localhost:8080 cards list
cargo run -p kcard-cli -- cards create --title "First card"
```

### Running tests

```bash
# Unit + integration (uses ephemeral Postgres via testcontainers)
cargo test --workspace

# Web unit / component
cd web && pnpm test

# End-to-end (Playwright) — boots full stack via compose.dev.yml
cd web && pnpm e2e
```

---

## Path B — Single-image quick-try

This mirrors the ship topology (a) from FR-025 — one image, bundled
Postgres for development standalone use.

```bash
# 1. Build the multi-stage image locally
docker build -t kcard:dev .

# 2. Bring up image + Postgres
docker compose -f deploy/compose.yml up -d
# → web UI at http://localhost:8080 (API and static UI from the same port)

# 3. Tail logs
docker compose -f deploy/compose.yml logs -f kcard
```

`deploy/compose.yml`:
- Pulls/uses `kcard:dev` (override `KCARD_IMAGE` to pull from `ghcr.io/<org>/kcard:vX.Y.Z`).
- Runs `postgres:16` alongside; data on a named volume.
- Sets `DATABASE_URL` to the in-compose Postgres.
- Runs migrations automatically at startup (`sqlx::migrate!()` in `kcard-api`).

---

## Path C — ansible-k handoff (managed-host topology)

This is the production target on `kubsdb`, replacing Vikunja.

1. **Push a tagged image**: CI publishes `ghcr.io/<org>/kcard:vX.Y.Z` on each release tag (never `:latest`).
2. **Add the role** under `~/ansible-k/roles/kcard/` modeled on existing role layout:
   - `tasks/main.yml` — render `compose.yml` + `.env` to `/datastore/kcard/`, then `docker compose up -d`.
   - `templates/compose.yml.j2` — joins `kubsdb-net`, uses external Postgres on `kubsdb`, mounts `/datastore/kcard/` for logs only (DB lives in kubsdb).
   - `templates/.env.j2` — pulls `vault_kcard_db_url`, `vault_kcard_admin_token`, etc. from Ansible Vault.
3. **Database**: create `kcard` DB + role on `kubsdb` Postgres. Apply migrations with `sqlx migrate run` from a one-shot run of the image: `docker run --rm --network kubsdb-net -e DATABASE_URL=… ghcr.io/<org>/kcard:vX.Y.Z migrate`.
4. **Deploy**: `ansible-playbook -i inventory site.yml --tags kcard --vault-password-file ~/.vault_pass`.
5. **Expose**: front with existing kubsdb reverse proxy at `kcard.<domain>`.

---

## First-card walkthrough

After Path A or B:

1. Open http://localhost:8080 (Path B) or http://localhost:5173 (Path A).
2. Click `+ New Card` in the **Backlog** column.
3. Fill in `Title: "Try kcard"`, set `Project: kcard`, add tag `meta`.
4. Drag the card to **OnDeck** — note it lands at the top of the new column (FR-032).
5. Open the card, write a comment in markdown: `Looks **good** so far.` — verify the rendered preview matches.
6. From the CLI: `kcard cards list --status OnDeck` should show the same card.

You are live.

---

## Common operations

| Task | Command |
|------|---------|
| Add a migration | `sqlx migrate add -r --source crates/kcard-core/migrations <name>` |
| Refresh offline query cache | `cargo sqlx prepare --workspace -- --tests` |
| Reformat | `cargo fmt --all && (cd web && pnpm format)` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings && (cd web && pnpm lint)` |
| Enable destructive deletion (dev only) | `kcard config set enable-destructive-delete true` |
| Inspect Postgres (Path A) | `docker compose -f deploy/compose.dev.yml exec postgres psql -U kcard` |
| Open MCP over stdio | `kcard mcp` (or directly: `cargo run -p kcard-mcp`) |

---

## Acceptance smoke (success criteria spot-check)

From the spec's SC-001..SC-010, the quickstart minimally covers:

- **SC-001** Create a card in < 5 s — Step 2 of the first-card walkthrough.
- **SC-002** Drag-rank within a column — extension of step 4.
- **SC-003** Search returns hits — `cards list --search try` from CLI.
- **SC-009** Delete gate — `kcard cards delete <id>` should fail with exit code 5 until `config set enable-destructive-delete true`.
- **SC-010** Archive visibility — archive the card, confirm it disappears from default list, reappears with `--include-archived`.
