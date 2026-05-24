# Phase 1 — Data Model

**Spec**: [spec.md](spec.md) · **Research**: [research.md](research.md)  
**Storage**: PostgreSQL 16 via `sqlx`  
**Date**: 2026-05-23

This document defines the canonical schema, invariants, and state
transitions for the entities introduced by spec 001-card-management.
SQL is illustrative; final DDL lives in `crates/kcard-core/migrations/`.

---

## Entities

### Card

| Field | Type | Constraints | Spec ref |
|-------|------|-------------|----------|
| `id` | `BIGSERIAL PRIMARY KEY` | auto | FR-003 |
| `title` | `TEXT NOT NULL` | non-empty after `btrim` (DB `CHECK`) | FR-001, FR-006 |
| `status` | `card_status NOT NULL DEFAULT 'Backlog'` | enum (see below) | FR-001, FR-004 |
| `project` | `TEXT NULL` | free text | FR-002 |
| `category` | `TEXT NULL` | free text | FR-002 |
| `tags` | `TEXT[] NOT NULL DEFAULT '{}'` | each element non-empty | FR-002 |
| `description` | `TEXT NOT NULL DEFAULT ''` | raw markdown (CommonMark + GFM) | FR-002 |
| `archived` | `BOOLEAN NOT NULL DEFAULT FALSE` | orthogonal to status | FR-029 |
| `rank` | `NUMERIC NOT NULL` | within-column ordering; auto-assigned (see Invariants) | FR-031, FR-032 |
| `created_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()` | immutable after insert | FR-003 |
| `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()` | bumped on every mutation | FR-003 |

**Status enum** (Postgres `CREATE TYPE card_status AS ENUM`):
`'Backlog', 'Research', 'OnDeck', 'Active', 'Done', 'Cut'`. The
enum's element order is the canonical Kanban column order (FR-014).

**Indexes**:
- `cards_status_archived_idx ON cards (status, archived)` — primary
  list/Kanban filter.
- `cards_rank_idx ON cards (status, rank ASC)` — column ordering.
- `cards_project_idx ON cards (project)` — distinct-values endpoint.
- `cards_category_idx ON cards (category)` — distinct-values endpoint.
- `cards_tags_gin_idx ON cards USING GIN (tags)` — tag-AND filter.
- `cards_search_idx ON cards USING GIN (to_tsvector('english', title || ' ' || description))`
  — substring search fallback; v1 query uses `ILIKE` per FR-011, the
  GIN index is reserved for the optional ranked-FTS upgrade.

**Constraints**:
- `CHECK (btrim(title) <> '')` (FR-006).
- `CHECK (array_position(tags, '') IS NULL)` — no empty tag elements.

---

### Comment

| Field | Type | Constraints | Spec ref |
|-------|------|-------------|----------|
| `id` | `BIGSERIAL PRIMARY KEY` | auto | FR-007 |
| `card_id` | `BIGINT NOT NULL REFERENCES cards(id) ON DELETE CASCADE` | FK | FR-007, FR-009 |
| `body` | `TEXT NOT NULL` | non-empty after `btrim` | FR-007 |
| `created_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()` | immutable | FR-007 |
| `updated_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()` | bumped on edit | FR-008 |

**Indexes**:
- `comments_card_id_created_idx ON comments (card_id, created_at ASC)`
  — chronological retrieval (FR-008).

**Cascade**: Hard-delete of a card cascades to its comments
(FR-009). Soft removals (`Cut` status, `archived`) do NOT touch
comments.

**Edit-marker UI**: A comment is "edited" iff `updated_at > created_at`
(application-level convention; no DB flag).

---

### System Configuration

Single-row table (`id BOOLEAN PRIMARY KEY DEFAULT TRUE` trick or just
a one-row constraint), holding tunables that the user may toggle at
runtime without redeploy.

| Field | Type | Default | Purpose |
|-------|------|---------|---------|
| `enable_destructive_delete` | `BOOLEAN NOT NULL` | `FALSE` | FR-034 / FR-035 destructive-deletion gate |

Out-of-band override: the same flag is also readable from the
environment variable `KCARD_ENABLE_DESTRUCTIVE_DELETE`. The DB row
is the source of truth at runtime; env is the bootstrap default,
applied to the row on first start only.

---

## Type mapping (Rust ↔ SQL)

| Rust | Postgres | Notes |
|------|----------|-------|
| `i64` | `BIGINT` / `BIGSERIAL` | All IDs. |
| `String` | `TEXT` | UTF-8. |
| `Option<String>` | `TEXT NULL` | `project`, `category`. |
| `Vec<String>` | `TEXT[]` | `tags`. |
| `CardStatus` (Rust enum) | `card_status` (PG enum) | Bidirectional via `#[derive(sqlx::Type)]` with `#[sqlx(type_name = "card_status")]`. |
| `bool` | `BOOLEAN` | `archived`. |
| `rust_decimal::Decimal` | `NUMERIC` | `rank`. |
| `time::OffsetDateTime` | `TIMESTAMPTZ` | `created_at`, `updated_at`. |

---

## Invariants

**I1. Status is enum-bounded** (FR-004). Enforced in Postgres by the
`card_status` type and in Rust by the `CardStatus` enum. There is no
code path that writes a free-form status string.

**I2. Title is non-empty trimmed** (FR-006). Enforced both in the
service layer (returns a structured `validation_error`) and at the
DB by `CHECK (btrim(title) <> '')`.

**I3. `updated_at` advances on every mutation** (FR-003). Enforced
by a `BEFORE UPDATE` trigger:

```sql
CREATE FUNCTION touch_updated_at() RETURNS TRIGGER AS $$
BEGIN NEW.updated_at = now(); RETURN NEW; END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER cards_touch_updated_at BEFORE UPDATE ON cards
  FOR EACH ROW EXECUTE FUNCTION touch_updated_at();

CREATE TRIGGER comments_touch_updated_at BEFORE UPDATE ON comments
  FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
```

**I4. Comments cascade with cards on hard delete** (FR-009). Enforced
by `ON DELETE CASCADE` on `comments.card_id`.

**I5. Hard delete is gated** (FR-034). Enforced in `kcard-core`:
every `delete_card` call reads the live config row inside the same
transaction and aborts with `error.code = "delete_disabled"` when
`enable_destructive_delete = false`. No interface (REST, CLI, MCP)
bypasses the core.

**I6. Auto-rank to top on status change** (FR-032). On any update
that changes `status`, the service sets:

```sql
UPDATE cards
SET status = $new_status,
    rank = COALESCE((SELECT MIN(rank) FROM cards WHERE status = $new_status), 0) - 1.0
WHERE id = $id;
```

This runs as a single statement to avoid races with concurrent
inserts. (Concurrency on a single-user system is benign, but
last-write-wins still needs to be deterministic.)

**I7. Default-view exclusions** (FR-013). The repository's
`list_cards` accepts `include_cut: bool` and `include_archived: bool`
flags, both defaulting to `false`. The SQL predicate becomes:

```sql
WHERE ($include_cut OR status <> 'Cut')
  AND ($include_archived OR archived = FALSE)
  AND ...other filters...
```

---

## State transitions

### Card lifecycle

```mermaid
stateDiagram-v2
    [*] --> Backlog: create
    Backlog --> Research
    Backlog --> OnDeck
    Backlog --> Active
    Backlog --> Done
    Backlog --> Cut
    Research --> OnDeck
    Research --> Active
    Research --> Done
    Research --> Cut
    OnDeck --> Active
    OnDeck --> Done
    OnDeck --> Cut
    Active --> Done
    Active --> Cut
    Done --> Active
    Done --> Cut
    Cut --> Backlog: revive
    Cut --> Research
    Cut --> OnDeck
    Cut --> Active
    Cut --> Done

    note right of Cut
      Status transitions are unrestricted — every
      status can move to every other status. Diagram
      shows representative flows; spec FR-004 only
      requires that the destination is in the enum.
    end note
```

All transitions are unrestricted (FR-004 only constrains the
*value*, not the *graph*). The diagram captures the common flow for
documentation purposes.

### Archive lifecycle (orthogonal to status)

```mermaid
stateDiagram-v2
    [*] --> Unarchived: create (archived=false)
    Unarchived --> Archived: POST /cards/{id}/archive
    Archived --> Unarchived: POST /cards/{id}/unarchive
```

`archived` does not interact with `status`. A `Cut` card can be
archived, an `Active` card can be archived, etc.

### Destructive-deletion gate

```mermaid
stateDiagram-v2
    Disabled --> Enabled: PATCH /config { enable_destructive_delete: true }
    Enabled --> Disabled: PATCH /config { enable_destructive_delete: false }

    note right of Disabled
      DELETE /cards/{id} returns 409 delete_disabled.
      cards delete (CLI) exits non-zero.
      delete_card (MCP) returns structured error.
    end note
```

---

## Sample DDL (illustrative)

```sql
CREATE TYPE card_status AS ENUM
    ('Backlog', 'Research', 'OnDeck', 'Active', 'Done', 'Cut');

CREATE TABLE cards (
    id           BIGSERIAL PRIMARY KEY,
    title        TEXT        NOT NULL,
    status       card_status NOT NULL DEFAULT 'Backlog',
    project      TEXT,
    category     TEXT,
    tags         TEXT[]      NOT NULL DEFAULT '{}',
    description  TEXT        NOT NULL DEFAULT '',
    archived     BOOLEAN     NOT NULL DEFAULT FALSE,
    rank         NUMERIC     NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT cards_title_nonempty CHECK (btrim(title) <> ''),
    CONSTRAINT cards_tags_nonempty  CHECK (array_position(tags, '') IS NULL)
);

CREATE INDEX cards_status_archived_idx ON cards (status, archived);
CREATE INDEX cards_rank_idx            ON cards (status, rank ASC);
CREATE INDEX cards_project_idx         ON cards (project);
CREATE INDEX cards_category_idx        ON cards (category);
CREATE INDEX cards_tags_gin_idx        ON cards USING GIN (tags);

CREATE TABLE comments (
    id         BIGSERIAL PRIMARY KEY,
    card_id    BIGINT      NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    body       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT comments_body_nonempty CHECK (btrim(body) <> '')
);

CREATE INDEX comments_card_id_created_idx
    ON comments (card_id, created_at ASC);

CREATE TABLE config (
    only_row                   BOOLEAN PRIMARY KEY DEFAULT TRUE,
    enable_destructive_delete  BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT config_singleton CHECK (only_row = TRUE)
);

INSERT INTO config (only_row) VALUES (TRUE) ON CONFLICT DO NOTHING;
```

---

## Distinct-values queries (FR-012)

Project / category / tag autocomplete avoids a separate "metadata"
table — they are computed from `cards`:

```sql
-- Projects
SELECT DISTINCT project FROM cards
 WHERE project IS NOT NULL AND project <> ''
 ORDER BY project;

-- Categories
SELECT DISTINCT category FROM cards
 WHERE category IS NOT NULL AND category <> ''
 ORDER BY category;

-- Tags (flattened, unique, sorted)
SELECT DISTINCT unnest(tags) AS tag FROM cards ORDER BY tag;
```

For < ~5,000 cards these are sub-millisecond on the indexed columns
and need no caching. Pagination is deferred (spec assumption).
