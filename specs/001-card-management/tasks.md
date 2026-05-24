---
description: "Task list for 001-card-management"
---

# Tasks: Card Management (MVP)

**Feature**: `001-card-management`  
**Plan**: [plan.md](plan.md) · **Spec**: [spec.md](spec.md) · **Data model**: [data-model.md](data-model.md) · **Contracts**: [contracts/](contracts/) · **Quickstart**: [quickstart.md](quickstart.md)

**Tests**: REQUIRED — Constitution Principle III (TDD) mandates failing tests before implementation for all new code, with integration tests required at cross-component boundaries (REST contract, MCP surface, CLI ↔ API, UI ↔ API).

**Organization**: Tasks are grouped by user story to enable independent implementation and testing. User Stories 1 and 2 are both P1 and together constitute the MVP; the MVP is shippable after Phase 4.

## Format: `[ID] [P?] [Story?] Description`

- **[P]**: Different files, no dependency on incomplete tasks — safe to run in parallel.
- **[Story]**: User-story tag (US1–US6) — present only on story-phase tasks; absent on Setup, Foundational, and Polish.

## Path Conventions

Per [plan.md](plan.md) Structure Decision:

- Rust workspace at repo root: `crates/kcard-{core,api,cli,mcp}/`
- Web UI: `web/`
- Deploy: `deploy/`
- Docs: `docs/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialize the empty repository into a buildable workspace + web project.

- [X] T001 Create workspace skeleton at repo root: `Cargo.toml` ([workspace] members = ["crates/*"]), `rust-toolchain.toml` (stable), `.gitignore` (Rust + Node + .env + .sqlx temp), and empty `crates/`, `web/`, `deploy/`, `docs/` directories.
- [X] T002 Scaffold the four Rust crates with `cargo new --lib`/`--bin` style `Cargo.toml`s and minimal `src/lib.rs`/`src/main.rs` stubs: `crates/kcard-core/`, `crates/kcard-api/` (bin), `crates/kcard-cli/` (bin, binary name `kcard`), `crates/kcard-mcp/` (bin).
- [X] T003 [P] Scaffold the SvelteKit 2 / Svelte 5 web project in `web/`: `package.json` (with `svelte@5`, `@sveltejs/kit@2`, `@sveltejs/adapter-static`, `typescript`, `tailwindcss@4`, `svelte-dnd-action`, `marked`, `dompurify`, `playwright`, `vitest`), `svelte.config.js` (adapter-static), `vite.config.ts`, `tsconfig.json`, `tailwind.config.ts` (Tailwind v4), `src/app.css`, `src/app.html`, `src/routes/+layout.svelte`.
- [X] T004 [P] Add `deploy/compose.dev.yml` defining only the `postgres:16` service with a named volume `kcard-pgdata-dev` and exposing 5432 — used by `cargo test` and local dev per [quickstart.md](quickstart.md) Path A.
- [X] T005 [P] Add Dockerfile stub at repo root: multi-stage scaffold (`cargo-chef` planner/builder stages, Node build stage for `web/`, distroless `cc-debian12` runtime stage). Implementation finalized in T069; this is the placeholder + base image pins.
- [X] T006 [P] Add `.pre-commit-config.yaml` at repo root wiring the Rust + TS/Svelte CI variants from [.specify/memory/constitution.md](../../.specify/memory/constitution.md) Pre-Commit Checks (`cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, `prettier --check`, `eslint`, `svelte-check`, `vitest run`).
- [X] T007 [P] Add root `README.md` with project name, one-paragraph description, link to [quickstart.md](quickstart.md), and link to [plan.md](plan.md).

**Checkpoint**: `cargo check --workspace` and `cd web && pnpm install && pnpm check` both succeed against empty stubs.

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Database schema, core domain types, sqlx wiring, axum bootstrap, error model. Nothing in any user story can begin until this phase is complete.

### Database & domain types

- [X] T008 Write migration `crates/kcard-core/migrations/0001_init.sql` implementing the full [data-model.md](data-model.md) DDL: `card_status` enum, `cards` table with all columns + constraints + indexes (status_archived, rank, project, category, tags GIN), `comments` table with FK CASCADE + chronological index, `config` singleton table with seed insert, and the `touch_updated_at` trigger function + triggers on `cards` and `comments`.
- [X] T009 [P] Add `kcard-core` dependencies in `crates/kcard-core/Cargo.toml` (`sqlx` with `postgres + runtime-tokio + tls-rustls + macros + time + rust_decimal`, `serde`, `serde_json`, `time`, `rust_decimal`, `thiserror`, `tracing`, `anyhow`) and create `crates/kcard-core/src/card.rs` defining `CardStatus` (sqlx enum mapping to `card_status`) and the `Card` struct with `FromRow`/`Serialize`/`Deserialize` derives.
- [X] T010 [P] Create `crates/kcard-core/src/comment.rs` defining the `Comment` struct (`id`, `card_id`, `body`, `created_at`, `updated_at`) with sqlx `FromRow` and serde derives.
- [X] T011 [P] Create `crates/kcard-core/src/config.rs` defining `SystemConfig { enable_destructive_delete: bool }` plus `read_config(&PgPool)` and `set_destructive_delete(&PgPool, bool)` functions backed by the singleton `config` row.
- [X] T012 Create `crates/kcard-core/src/error.rs` defining `CoreError` (`Validation { field, msg }`, `NotFound`, `DeleteDisabled`, `Db(sqlx::Error)`, `Internal`) with `error_code()` returning the stable strings from [contracts/rest-api.openapi.yaml](contracts/rest-api.openapi.yaml) `Error` schema (`validation_error`, `not_found`, `delete_disabled`, `internal`).
- [X] T013 Wire the database layer in `crates/kcard-core/src/lib.rs`: re-export `Card`/`CardStatus`/`Comment`/`SystemConfig`/`CoreError`; expose `pub async fn connect(database_url: &str) -> Result<PgPool, CoreError>` that calls `sqlx::migrate!("./migrations").run(&pool)` automatically.

### Test harness

- [X] T014 [P] Add `testcontainers` dev-dependency to `kcard-core` and create `crates/kcard-core/tests/common/mod.rs` with a `pg_pool() -> PgPool` helper that spins up a `postgres:16` container and runs migrations. Shared by every integration test in subsequent stories.

### API bootstrap

- [X] T015 Add `kcard-api` dependencies (`axum` 0.7, `tokio` full, `tower`, `tower-http` with `cors + trace + fs`, `tracing-subscriber` with `json + env-filter`, `serde`, `serde_json`, `kcard-core` path dep) and write `crates/kcard-api/src/main.rs`: tracing-subscriber init (JSON in prod, pretty when `KCARD_ENV=dev`), `connect()` to Postgres, CORS layer (allow-list driven by `KCARD_CORS_ORIGINS`), `/api/health` route returning `{"status":"ok"}`, static-file fallback serving `web/build/` (404 → `index.html` for SPA routing), bind to `KCARD_LISTEN_ADDR` (default `0.0.0.0:8080`).
- [X] T016 Create `crates/kcard-api/src/error.rs` implementing `IntoResponse` for a `ApiError(CoreError)` newtype, mapping `Validation` → 400 + field map, `NotFound` → 404, `DeleteDisabled` → 409, `Db`/`Internal` → 500, all emitting the `{ "error": { "code", "message", "fields?" } }` envelope from the OpenAPI spec.

**Checkpoint**: `cargo test -p kcard-core` (testcontainers spins Postgres, migrations run clean) and `cargo run -p kcard-api` (binds and serves `/api/health`) both succeed. User-story phases can now proceed in parallel.

---

## Phase 3: User Story 1 — Capture and triage cards via Kanban (Priority: P1) 🎯 MVP

**Goal**: User can create cards (title minimum), see them in a six-column Kanban (`Backlog → Research → OnDeck → Active → Done → Cut`), and drag them between columns. Status changes auto-rank the card to the top of the target column. State persists across reload.

**Independent Test**: With only Phases 1–3 implemented, open the web UI → create card "Read paper X" → it appears in Backlog → drag to Research → to Active → to Done → reload → state persists. Cards in `Cut` are excluded from the default view; toggle includes them.

**Spec mapping**: FR-001, FR-003, FR-004, FR-006, FR-013 (Cut half), FR-014, FR-015, FR-031, FR-032, FR-033. Acceptance scenarios 1–4 of User Story 1.

### Tests for User Story 1 (Write FIRST, must fail before implementation)

- [X] T017 [P] [US1] Repo integration test in `crates/kcard-core/tests/cards_create_list.rs`: `create_card` with title only defaults to `status=Backlog`, `archived=false`, sets `rank`, populates timestamps; non-empty-after-trim title rejected with `CoreError::Validation`.
- [X] T018 [P] [US1] Repo integration test in `crates/kcard-core/tests/cards_rank.rs`: status change places the card at the top (lowest `rank`) of the destination column, even when multiple cards exist; verifies the single-statement update from [data-model.md](data-model.md) Invariant I6.
- [ ] T019 [P] [US1] Repo integration test in `crates/kcard-core/tests/cards_default_view.rs`: `list_cards(default)` excludes `Cut` and `archived` cards; passing `include_cut=true` / `include_archived=true` includes them.
- [X] T020 [P] [US1] Contract test in `crates/kcard-api/tests/us1_cards_contract.rs`: `POST /api/cards` (title only) returns 201 + body matching `Card` schema; `GET /api/cards` honors `status[]`, `include_cut`, `include_archived` params; `PATCH /api/cards/{id}` with `{status}` only auto-ranks-to-top; invalid status returns 400 `validation_error`.
- [X] T021 [P] [US1] Web component test in `web/src/lib/components/KanbanBoard.test.ts` (vitest): `KanbanBoard` renders six columns in the fixed order from FR-014 given a card list; firing a `dnd` event updates the card's status via the injected client.
- [X] T022 [P] [US1] Playwright e2e in `web/tests/e2e/us1_kanban.spec.ts`: full acceptance — create card via UI → Backlog → drag to Research → Active → Done → reload → state persists; attempt move to invalid status (synthesized API call) → card stays put.
- [X] T022a [P] [US1] Playwright e2e in `web/tests/e2e/us1_intra_column_reorder.spec.ts` (FR-033): create three cards in the same column, drag the bottom card to the top, reload, assert the new order persists. Covers the intra-column rank reorder behavior alongside the cross-column drag in T022.

### Implementation for User Story 1

- [X] T023 [US1] Implement `CardRepo` in `crates/kcard-core/src/repo.rs` with `create_card(NewCard)`, `get_card(id)`, `list_cards(ListFilter { status, include_cut, include_archived, .. })`, `update_status(id, new_status)` (single-statement auto-rank-to-top per Invariant I6). Re-export from `lib.rs`.
- [X] T024 [US1] Implement `crates/kcard-api/src/routes/cards.rs` with handlers for `POST /api/cards`, `GET /api/cards` (parsing the US1-relevant query params), `GET /api/cards/{id}`, and `PATCH /api/cards/{id}` (status-only path used by drag-and-drop). Wire the router in `kcard-api/src/main.rs` under `/api`.
- [X] T025 [P] [US1] Generate the typed REST client in `web/src/lib/api/cards.ts` (fetch-based, returns typed `Card`) covering `listCards`, `createCard`, `patchCard` — only US1-relevant fields surfaced now; expanded in later stories.
- [X] T026 [P] [US1] Configure Tailwind v4 dark-default + base styles in `web/src/app.css` and `web/tailwind.config.ts` per FR-017.
- [X] T027 [US1] Build `web/src/lib/components/KanbanBoard.svelte` using `svelte-dnd-action`: six columns in FR-014 order, drop calls `patchCard({ status })`. Reactive store in `web/src/lib/stores/cards.ts`.
- [X] T027a [US1] Wire intra-column reorder in `web/src/lib/components/KanbanBoard.svelte` (FR-033): `svelte-dnd-action` `finalize` events that did not change column emit a `POST /api/cards/{id}/rank` call (with `before_id` / `after_id` derived from the drop neighbors, or `to_top: true` when dropped at index 0). Depends on the rank repo + handler shipped under US3 (T047a, T049a). Extends `web/src/lib/api/cards.ts` with `rankCard()`.
- [X] T028 [US1] Build `web/src/lib/components/CardCreate.svelte` (title-only minimum) and `web/src/routes/+page.svelte` mounting `KanbanBoard` + `CardCreate`; loads via `load()` calling `listCards()`.

**Checkpoint**: MVP-ready slice 1/2 complete. The Kanban capture loop works end-to-end with persistence. Story 1 ships independently if Story 2 is descoped.

---

## Phase 4: User Story 2 — Filter, search, and inspect cards in list view (Priority: P1) 🎯 MVP

**Goal**: List view with filters (project, category, ANDed tags), free-text substring search over title + description, card detail drawer, and "Show Cut"/"Show Archived" toggles persisted across reloads.

**Independent Test**: Populate cards across multiple projects/categories/tags → open list view → apply project filter + multi-tag AND filter + search term → only matching cards shown → click row → drawer shows full content. Toggle "Show Archived" reveals archived cards visually marked as archived.

**Spec mapping**: FR-010, FR-011, FR-012, FR-013 (full, both toggles), FR-016 (read path), FR-018, FR-029 (visibility half). Acceptance scenarios 1–6 of User Story 2.

### Tests for User Story 2

- [X] T029 [P] [US2] Repo integration test in `crates/kcard-core/tests/cards_filter.rs`: `list_cards` filters by `project`, `category`, `tags` (AND), and substring `q` (case-insensitive over `title + description`); regex/SQL-like chars treated as literal substring (edge case from spec).
- [X] T030 [P] [US2] Repo integration test in `crates/kcard-core/tests/metadata.rs`: distinct `project`, `category`, and `tag` queries return sorted unique non-empty values across all (default-filtered) cards.
- [X] T031 [P] [US2] Contract test in `crates/kcard-api/tests/us2_filters_contract.rs`: `GET /api/cards` with each filter combo returns 200; `GET /api/projects`, `/api/categories`, `/api/tags` return string arrays per the OpenAPI spec.
- [X] T032 [P] [US2] Web component test in `web/src/lib/components/FilterSidebar.test.ts`: emitting filter changes calls `listCards` with the correct query; toggles persist to `localStorage`.
- [X] T033 [P] [US2] Playwright e2e in `web/tests/e2e/us2_list_filter.spec.ts`: populate cards via API → list view → apply filters + search → result set matches; toggle Show Cut / Show Archived; reload restores toggle state (FR-018).

### Implementation for User Story 2

- [X] T034 [US2] Extend `CardRepo` in `crates/kcard-core/src/repo.rs` with the full `ListFilter` (project, category, tags AND via `@>` on the `text[]` column, `q` via `ILIKE '%…%'` on `title || ' ' || description`) and add `list_projects()`, `list_categories()`, `list_tags()` (using `unnest`).
- [X] T035 [US2] Extend `crates/kcard-api/src/routes/cards.rs` `GET /api/cards` handler to accept and forward all filter params; add `crates/kcard-api/src/routes/metadata.rs` with `/api/projects`, `/api/categories`, `/api/tags` and wire into the router.
- [X] T036 [P] [US2] Extend `web/src/lib/api/cards.ts` with the full `listCards` filter args; add `web/src/lib/api/metadata.ts` for the three distinct-values endpoints.
- [X] T037 [P] [US2] Build `web/src/lib/stores/filters.ts` — Svelte 5 rune-backed store holding active filters + `showCut` + `showArchived`; persists to `localStorage` (FR-018).
- [X] T038 [US2] Build `web/src/lib/components/FilterSidebar.svelte` (project/category dropdowns sourced from metadata; tag multi-select with AND semantics; search input; Show Cut + Show Archived toggles).
- [X] T039 [US2] Build `web/src/routes/list/+page.svelte` (row table + empty-state when filter returns zero) and `web/src/lib/components/CardDetail.svelte` (read-only drawer for now — edit added in US3) opened on row click.
- [X] T040 [US2] Apply the `showArchived` toggle and a visual `archived` badge throughout `KanbanBoard.svelte` + `list` route; default view excludes archived cards (FR-013 second sentence, FR-029 visibility half).

**Checkpoint**: MVP complete. Both P1 stories deliver the spec's primary capture + browse loop. System is shippable.

---

## Phase 5: User Story 3 — Edit card content, manage comments, archive (Priority: P2)

**Goal**: Full edit of any card field; comment CRUD with chronological ordering and "edited" markers; archive/unarchive controls.

**Independent Test**: Open a card → edit title and project → add a tag → write a markdown description → post a comment → edit it (verify "edited" marker) → delete a different comment → archive the card → reload with Show Archived off (hidden) / on (visible, marked archived). All changes persist.

**Spec mapping**: FR-002, FR-005 (update path + gated delete), FR-007, FR-008, FR-009, FR-016 (write path), FR-029, FR-030, FR-033 (rank repo + handler shared with US1 reorder wiring), FR-035 (UI gate). Acceptance scenarios 1–7 of User Story 3.

### Tests for User Story 3

- [X] T041 [P] [US3] Repo integration test in `crates/kcard-core/tests/cards_update.rs`: `update_card` applies partial field changes; `updated_at` advances; status change still auto-ranks to top.
- [X] T042 [P] [US3] Repo integration test in `crates/kcard-core/tests/comments_crud.rs`: create/list/edit/delete comments; chronological ASC order; `updated_at > created_at` after edit; non-empty body validation.
- [X] T043 [P] [US3] Repo integration test in `crates/kcard-core/tests/archive.rs`: `archive_card` and `unarchive_card` are idempotent; do not change `status`; only `archived` and `updated_at` move; comments untouched.
- [X] T044 [P] [US3] Contract test in `crates/kcard-api/tests/us3_edit_contract.rs`: `PATCH /api/cards/{id}` with arbitrary subsets; `PUT /api/cards/{id}` full replacement; `POST /api/cards/{id}/archive` + `/unarchive` idempotency; comments endpoints (GET list, POST create, PATCH edit, DELETE).
- [X] T045 [P] [US3] Web unit test in `web/src/lib/markdown.test.ts`: `renderMarkdown(src)` produces sanitized HTML — links with `http(s)`/`mailto:` survive, `<script>`, inline `on*`, and `javascript:` URLs are stripped (per research.md D17).
- [X] T046 [P] [US3] Playwright e2e in `web/tests/e2e/us3_edit_comment_archive.spec.ts`: the independent-test scenario end-to-end.
- [X] T046a [P] [US3] Repo integration test in `crates/kcard-core/tests/cards_rank_reorder.rs` (FR-033): seed three cards in one column, call `reorder(id, RankPlacement::ToTop)` / `Before(other)` / `After(other)`, assert the resulting `rank` ordering and that `(prev.rank + next.rank) / 2` is used for between-card placement.
- [X] T046b [P] [US3] Repo integration test in `crates/kcard-core/tests/cards_delete_cascade.rs` (FR-009): with the destructive-delete gate ON, hard-delete a card that has comments → row is removed and all comments are gone (FK CASCADE verified end-to-end).
- [X] T046c [P] [US3] Contract test in `crates/kcard-api/tests/us3_rank_delete_contract.rs`: `POST /api/cards/{id}/rank` with each placement variant returns 200 + updated card; `DELETE /api/cards/{id}` returns 409 `delete_disabled` while the gate is OFF and 204 once toggled ON.
- [X] T046d [P] [US3] Playwright e2e in `web/tests/e2e/us3_delete_gate.spec.ts` (FR-035): with the gate OFF, the `CardDetail` delete affordance is hidden or disabled; toggle the gate ON via `/api/config` → the delete affordance appears and requires a type-to-confirm modal (typing the card title) before the DELETE call is issued.

### Implementation for User Story 3

- [X] T047 [US3] Extend `CardRepo` in `crates/kcard-core/src/repo.rs` with `update_card(id, CardPatch)` (partial, status change still triggers auto-rank), `archive_card(id)` / `unarchive_card(id)`.
- [X] T047a [US3] Extend `CardRepo` with `reorder(id, RankPlacement { ToTop | Before(other_id) | After(other_id) })` implementing the fractional NUMERIC algorithm from research.md D11 + data-model.md (FR-033), and `delete_card(id)` which reads `config.enable_destructive_delete` in the same transaction and returns `CoreError::DeleteDisabled` when OFF (Invariant I5).
- [X] T048 [US3] Add `CommentRepo` in `crates/kcard-core/src/repo.rs` (or `src/comment_repo.rs`) with `list_for_card(card_id)`, `create(card_id, body)`, `update(id, body)`, `delete(id)`.
- [X] T049 [US3] Extend `crates/kcard-api/src/routes/cards.rs` with full `PATCH` (all fields) and `PUT` handlers + `POST /api/cards/{id}/archive` + `POST /api/cards/{id}/unarchive` per the OpenAPI spec.
- [X] T049a [US3] Add `POST /api/cards/{id}/rank` and `DELETE /api/cards/{id}` handlers in `crates/kcard-api/src/routes/cards.rs`: the rank handler accepts the `{ before_id | after_id | to_top }` body from the OpenAPI spec and calls `reorder()`; the delete handler returns 204 on success and maps `DeleteDisabled` → 409 via the shared `ApiError` mapper.
- [X] T049b [US3] Add `GET /api/config` and `PATCH /api/config` handlers in a new `crates/kcard-api/src/routes/config.rs`; wire into the router. Required so the web UI can read the gate state for FR-035 and toggle it for the smoke flow.
- [X] T051 [P] [US3] Implement `web/src/lib/markdown.ts` wrapping `marked` (GFM enabled) + `DOMPurify` sanitization with the deny list from research.md D17.
- [X] T050 [US3] Add `crates/kcard-api/src/routes/comments.rs` (`GET /api/cards/{id}/comments`, `POST /api/cards/{id}/comments`, `PATCH /api/comments/{id}`, `DELETE /api/comments/{id}`); wire into router.
- [X] T052 [P] [US3] Extend `web/src/lib/api/cards.ts` with `updateCard`, `archiveCard`, `unarchiveCard`, `rankCard`, `deleteCard`; add `web/src/lib/api/comments.ts` with the four comment operations; add `web/src/lib/api/config.ts` with `getConfig`/`setConfig` covering the destructive-delete toggle.
- [X] T053 [P] [US3] Build `web/src/lib/components/TagInput.svelte` — chip-style multi-input with autocomplete from `/api/tags`; new tags created implicitly on save (spec assumption).
- [X] T054 [P] [US3] Build `web/src/lib/components/CommentThread.svelte` — chronological list, post box, inline edit, delete confirmation, "edited" marker when `updated_at > created_at` (FR-008).
- [X] T055 [US3] Upgrade `web/src/lib/components/CardDetail.svelte` from read-only to full edit: editable fields (title, status, project, category, tags, description with markdown preview), archive/unarchive button, embedded `CommentThread`.
- [X] T055a [US3] Add a hard-delete affordance to `web/src/lib/components/CardDetail.svelte` (FR-035): button hidden/disabled when `getConfig().enable_destructive_delete === false`; when enabled, clicking opens a type-to-confirm modal (`web/src/lib/components/ConfirmDeleteModal.svelte` — user types the card title to confirm) before issuing `deleteCard()`. Add a small `web/src/lib/stores/config.ts` rune-store loaded once at boot and refreshed on demand.

**Checkpoint**: kcard is a usable thinking surface end-to-end via the web UI.

---

## Phase 6: User Story 4 — Drive kcard from a CLI (Priority: P2)

**Goal**: A `kcard` binary covering all card + comment + metadata + config + archive operations, with TTY-aware output, `--format json`, `NO_COLOR` honored, and gated `cards delete`.

**Independent Test**: `kcard cards create --title "X"`, `kcard cards list --status Active`, `kcard cards edit <id> --status Active`, `kcard comments add <id> --body "note"`, `kcard cards archive <id>`. Each effect verifiable in the web UI. `kcard cards delete <id>` fails with exit 5 until `kcard config set enable-destructive-delete true`.

**Spec mapping**: FR-019, FR-020, FR-021, FR-030 (CLI half), FR-034 (CLI enforcement). Acceptance scenarios 1–4 of User Story 4 and the full [contracts/cli.md](contracts/cli.md) surface.

### Tests for User Story 4

- [X] T056 [P] [US4] CLI unit test in `crates/kcard-cli/src/output.rs` (or `tests/output.rs`): format auto-detection (TTY → table, pipe → json), `NO_COLOR` honored, `--format json` overrides.
- [ ] T057 [P] [US4] CLI e2e integration test in `crates/kcard-cli/tests/e2e_cards.rs` (assert_cmd): boots `kcard-api` against testcontainers Postgres, runs `cards create`/`list`/`edit`/`move`/`rank`/`archive`/`delete`, asserts exit codes per [contracts/cli.md](contracts/cli.md), asserts stdout JSON shape matches REST.
- [ ] T058 [P] [US4] CLI e2e integration test in `crates/kcard-cli/tests/e2e_comments_config.rs`: comments CRUD + `config get`/`set` + destructive-delete gate transition.

### Implementation for User Story 4

- [X] T059 [US4] Add `kcard-cli` dependencies (`clap` v4 derive, `reqwest` blocking + rustls, `is-terminal`, `serde`, `serde_json`, `serde_yaml`, `comfy-table`, `anyhow`); build `crates/kcard-cli/src/client.rs` (typed reqwest blocking client over the OpenAPI surface) and `crates/kcard-cli/src/output.rs` (table/json/yaml emitter, TTY+NO_COLOR aware).
- [X] T060 [P] [US4] Implement `crates/kcard-cli/src/cmd/cards.rs` covering `list`, `show`, `create`, `edit`, `move`, `rank`, `archive`, `unarchive`, `delete` per [contracts/cli.md](contracts/cli.md).
- [X] T061 [P] [US4] Implement `crates/kcard-cli/src/cmd/comments.rs` covering `list`, `add`, `edit`, `delete`.
- [X] T062 [P] [US4] Implement `crates/kcard-cli/src/cmd/metadata.rs` (`projects`, `categories`, `tags`) and `crates/kcard-cli/src/cmd/config.rs` (`config get`, `config set enable-destructive-delete`).
- [X] T063 [US4] Wire `crates/kcard-cli/src/main.rs` with the top-level clap parser, global flags (`--server`, `--format`, `--color`, `-q`, `-v`), exit-code mapping per [contracts/cli.md](contracts/cli.md), and dispatch into the `cmd/*` modules. Add `version` and `completions` subcommands. The `mcp` subcommand simply `exec`s the `kcard-mcp` binary (added in Phase 7).

**Checkpoint**: The full CLI satisfies SC-005 (scripted Backlog→Done < 500 ms per command).

---

## Phase 7: User Story 5 — Drive kcard from an AI agent over MCP (Priority: P3)

**Goal**: An `rmcp`-based stdio MCP server exposing the 14 tools in [contracts/mcp-tools.json](contracts/mcp-tools.json), depending directly on `kcard-core` (no HTTP hop), with the destructive-delete gate enforced in-core.

**Independent Test**: Register the MCP server in an agent → agent calls `list_cards`, `search_cards`, `create_card`, `update_card`, `add_comment`, `archive_card`, `get_card` and receives schema-compliant structured JSON. `delete_card` returns the `delete_disabled` structured error when the gate is off.

**Spec mapping**: FR-022, FR-023, FR-024, FR-030 (MCP half), FR-034 (MCP enforcement). Acceptance scenarios 1–4 of User Story 5.

### Tests for User Story 5

- [ ] T064 [P] [US5] MCP integration test in `crates/kcard-mcp/tests/tools.rs`: spawn the `kcard-mcp` binary with a stdio transport bound to a temp PIPE, call each of the 14 tools, assert input/output validate against the JSON schemas in `contracts/mcp-tools.json`.
- [ ] T065 [P] [US5] MCP integration test in `crates/kcard-mcp/tests/delete_gate.rs`: `delete_card` returns the `delete_disabled` structured error while the config flag is off; after enabling via core, the same call succeeds.

### Implementation for User Story 5

- [X] T066 [US5] Add `kcard-mcp` dependencies (`rmcp`, `tokio`, `serde`, `serde_json`, `kcard-core` path dep, `tracing`); write `crates/kcard-mcp/src/main.rs` bootstrapping the stdio server, initializing tracing to stderr (stdout reserved for MCP protocol), connecting to Postgres via `kcard_core::connect`.
- [X] T067 [US5] Implement `crates/kcard-mcp/src/tools.rs` registering all 14 tools from [contracts/mcp-tools.json](contracts/mcp-tools.json) as `rmcp` tool handlers calling directly into `kcard-core` repos. Map `CoreError` to the structured error codes in the contract (`validation_error`, `not_found`, `delete_disabled`, `internal`).

**Checkpoint**: SC-006 demonstrable — agent can create / comment / archive / fetch in one cold-start run from manifest alone.

---

## Phase 8: User Story 6 — Self-host via Docker (Priority: P3)

**Goal**: One published Docker image runnable in the two documented topologies (FR-025). Data persists across container restarts.

**Independent Test**: `docker compose -f deploy/compose.yml up -d` → open `http://localhost:8080` from another LAN device → create cards → `docker compose down && docker compose up -d` → all cards and comments intact.

**Spec mapping**: FR-025, FR-026, FR-027 (implicit — no auth layer added). Acceptance scenarios 1–3 of User Story 6.

### Tests for User Story 6

- [X] T068 [P] [US6] Smoke script `scripts/smoke-compose.sh`: `docker compose up -d`, poll `/api/health`, POST a card via CLI against the container, `docker compose restart kcard`, GET that card, assert presence. Runs in CI on the `001-card-management` branch.

### Implementation for User Story 6

- [X] T069 [US6] Finalize the root `Dockerfile`: cargo-chef recipe + builder stages compiling `kcard-api` (release, static against musl optional), Node stage running `pnpm install && pnpm build` against `web/`, runtime stage on `gcr.io/distroless/cc-debian12` copying the API binary + the `web/build/` directory; default `CMD` runs `kcard-api`. Label with OCI `org.opencontainers.image.source` etc.
- [X] T070 [US6] Write `deploy/compose.yml` (topology (a)): `kcard` service from `${KCARD_IMAGE:-kcard:dev}` + `postgres:16` + named volumes, env-var wiring (`DATABASE_URL`, `KCARD_LISTEN_ADDR`, `KCARD_CORS_ORIGINS`).
- [X] T071 [P] [US6] Write `deploy/ansible-k/README.md` + `deploy/ansible-k/compose.yml.j2.sample` (topology (b)): joins external `kubsdb-net`, uses `{{ vault_kcard_db_url }}` for `DATABASE_URL`, mounts `/datastore/kcard/` for logs, image pinned to `ghcr.io/<org>/kcard:vX.Y.Z` (never `:latest`), pre-start migration via one-shot `docker run`.
- [X] T072 [P] [US6] Add CORS configuration in `kcard-api/src/main.rs` to accept the LAN origin pattern from `KCARD_CORS_ORIGINS` (env-driven, no `*` default — research.md D15).

**Checkpoint**: Daily-use ready. Spec SC-007 satisfied.

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Documentation gate (Constitution Principle V), constitution cleanup (now that the stack is fixed), and the SC verification pass that closes the iteration.

- [X] T073 [P] Write `docs/architecture.md` synthesizing [research.md](../001-card-management/research.md), [data-model.md](../001-card-management/data-model.md), and [contracts/](../001-card-management/contracts/) into the authoritative system-wide architecture document required by Constitution Principle II.
- [X] T074 [P] Write `docs/setup.md` from [quickstart.md](../001-card-management/quickstart.md) (Paths A, B, C) — Docker Compose + local dev + configuration reference.
- [X] T075 [P] Write `docs/usage.md` covering Web UI, CLI ([contracts/cli.md](../001-card-management/contracts/cli.md)), and MCP ([contracts/mcp-tools.json](../001-card-management/contracts/mcp-tools.json)) examples.
- [X] T076 [P] Update root `README.md` from stub to the full overview + getting-started linking to `docs/`.
- [X] T077 Create or update `docs/specification.md` as the canonical, consolidated system specification required by Constitution Principle I polish phase.
- [X] T078 Prune the Python and TypeScript/React blocks from `.specify/memory/constitution.md` Pre-Commit Checks (now that the stack is committed to Rust + TypeScript/Svelte); add a note recording the prune. Do NOT bump the constitution version — the principles are unchanged.
- [X] T079 Run the full quickstart acceptance smoke (SC spot-checks in [quickstart.md](quickstart.md) bottom section) and tick off SC-001 through SC-010 with measured/observed evidence captured inline in a checklist file at `specs/001-card-management/checklists/success-criteria.md`.
- [ ] T079a [P] (DEFERRED — requires live stack) Playwright durability test in `web/tests/e2e/sc004_drag_durability.spec.ts` (SC-004): perform 50 consecutive status drag operations across a known card set and assert the final per-column ordering matches the expected sequence with zero lost updates.
- [ ] T079b [P] (DEFERRED — requires live stack) Playwright concurrency test in `web/tests/e2e/lww_two_clients.spec.ts` (spec edge case "same card in two browser tabs"): two browser contexts open the same card and submit conflicting edits; assert last-write-wins and that a reload of either context shows the latest persisted state.
- [X] T080 Run the Rust CI gate: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`. All green.
- [X] T081 Run the web CI gate: `cd web && pnpm format:check && pnpm lint && pnpm svelte-check && pnpm test` (all green). `pnpm e2e` deferred with T079a/T079b — requires running stack.

---

## Dependencies & Execution Order

### Phase dependencies

- **Phase 1 (Setup)**: no deps — start immediately.
- **Phase 2 (Foundational)**: depends on Phase 1 — **blocks every user-story phase**.
- **Phases 3–8 (User Stories)**: each depends only on Phase 2. They can proceed in parallel once Phase 2 is complete.
- **Phase 9 (Polish)**: depends on whichever user-story phases the iteration intends to ship. Minimum ship is Phases 1+2+3+4 (MVP) followed by Phase 9.

### User-story dependencies

- **US1 (P1)**: independent. Foundational only.
- **US2 (P1)**: independent. Can share data with US1 cards but does not require US1 code; both can be built in parallel.
- **US3 (P2)**: independent. Reuses `CardRepo`/`CommentRepo` from foundational + US1; no code dependency on US2.
- **US4 (P2)**: independent. Talks REST — only needs whatever endpoints exist; can be built in parallel with US3 if developers split.
- **US5 (P3)**: independent. Talks core directly; can be built in parallel with US3/US4.
- **US6 (P3)**: independent. Needs a working API binary (Phase 2) and the built web UI (US1 minimum) to produce a useful image.

### Within each story

- Tests are written first (Constitution Principle III). All test tasks must be added and observed to fail before their implementation counterparts.
- Repo/core changes precede API handlers, which precede web/CLI/MCP wiring.

### Parallel opportunities

- All `[P]` tasks within Phase 1 (T003–T007) run in parallel.
- All `[P]` tasks within Phase 2 (T009, T010, T011, T014) run in parallel after T008.
- All US1 test tasks (T017–T022) run in parallel before any US1 implementation.
- All US2 test tasks (T029–T033) run in parallel before any US2 implementation.
- All US3 test tasks (T041–T046) run in parallel before any US3 implementation.
- All US4 test tasks (T056–T058) run in parallel before any US4 implementation.
- US5 test tasks (T064–T065) run in parallel.
- US6 test task (T068) runs after Phase 2 + at least US1 implementation.
- Across stories: once Phase 2 closes, US1+US2+US3+US4+US5 can run on five tracks in parallel; US6 joins after US1.

---

## Parallel Example: User Story 1

```bash
# Round 1 — all US1 tests in parallel (each in its own file):
Task: "Repo test: cards_create_list (crates/kcard-core/tests/cards_create_list.rs)"
Task: "Repo test: cards_rank (crates/kcard-core/tests/cards_rank.rs)"
Task: "Repo test: cards_default_view (crates/kcard-core/tests/cards_default_view.rs)"
Task: "Contract test: us1_cards_contract (crates/kcard-api/tests/us1_cards_contract.rs)"
Task: "Component test: KanbanBoard (web/src/lib/components/KanbanBoard.test.ts)"
Task: "Playwright: us1_kanban (web/tests/e2e/us1_kanban.spec.ts)"

# Round 2 — verify red, then implementation. Web client and Tailwind
# config are parallelizable with the Rust work:
Task: "Implement CardRepo (crates/kcard-core/src/repo.rs)"  # T023
Task: "REST client (web/src/lib/api/cards.ts)"               # T025 [P]
Task: "Tailwind v4 dark default (web/src/app.css)"           # T026 [P]
```

---

## Implementation Strategy

### MVP first

1. Phase 1 (Setup).
2. Phase 2 (Foundational).
3. Phase 3 (US1) → checkpoint, demo Kanban capture.
4. Phase 4 (US2) → checkpoint, MVP complete and shippable. Cut here if stopping early.
5. Phase 9 (Polish, minimal: T076, T079, T080, T081).

### Incremental delivery beyond MVP

- Add US3 → demo edit+comment+archive.
- Add US4 → demo CLI workflow end-to-end (SC-005).
- Add US5 → demo MCP from an agent (SC-006).
- Add US6 → ship the image, validate restart persistence (SC-007).
- Run full Phase 9.

### Parallel-team play

- Track A (backend): T008 → T023 → T024 → T034 → T035 → T047/T048/T049/T050.
- Track B (web): T003, T026 → T025 → T027/T028 → T036–T040 → T051–T055.
- Track C (CLI): waits on the REST contract being green; starts at T056 once Phase 4 API is in.
- Track D (MCP): waits on `kcard-core` stable surface (after US3 repos exist); starts at T064.
- Track E (deploy): T068–T072 begin once US1 is live so the image has something to serve.

---

## Notes

- `[P]` = different file, no incomplete-task dependency. Verify by inspection before parallelizing.
- `[Story]` tag is the traceability link from task → spec user story.
- Every user story is independently testable per its **Independent Test** statement.
- Constitution Principle III: tests precede implementation, full stop. CI gates (T080, T081) match the constitution's Pre-Commit Checks variant.
- Polish phase is mandatory at iteration close (Constitution Principles I and V) — `docs/architecture.md`, `docs/setup.md`, `docs/usage.md`, and the spec consolidation are part of the definition of done, not follow-ups.
