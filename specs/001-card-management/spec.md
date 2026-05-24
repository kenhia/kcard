# Feature Specification: Card Management (MVP)

**Feature Branch**: `001-card-management`  
**Created**: 2026-05-23  
**Status**: Draft  
**Input**: `specs/planning/initial-plan.md` ("CardBoard" planning document)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Capture and triage cards via Kanban (Priority: P1)

As the sole user of kcard, I want to add cards representing things I am
considering, researching, or working on, and move them through a fixed
workflow so the state of every item is visible at a glance.

**Why this priority**: Cards and their status are the foundational
primitive of kcard. Without create + view + move, there is no product.
This is the smallest slice that delivers standalone value.

**Independent Test**: With only this story implemented, the user can
open the web UI, add a card titled "Read paper X", see it appear in the
Backlog column, drag it to Research, then to Active, then to Done, and
have those state changes persist across a reload.

**Acceptance Scenarios**:

1. **Given** an empty board, **When** the user creates a card with a
   title and no other fields, **Then** the card appears in the Backlog
   column with status `Backlog` and `created_at` / `updated_at`
   timestamps populated.
2. **Given** a card in the `Research` column, **When** the user drags
   it to the `Active` column, **Then** the card's `status` becomes
   `Active`, the card lands at the top of the `Active` column, its
   `updated_at` advances, and the change persists after reload.
3. **Given** any card, **When** the user attempts to set a status not
   in the fixed enum, **Then** the change is rejected and the card
   remains in its previous state.
4. **Given** a card in any column, **When** the user moves it to `Cut`,
   **Then** the card remains queryable and visible in the `Cut` column
   but is excluded from default list/Kanban filters that focus on
   active work.

---

### User Story 2 - Filter, search, and inspect cards in list view (Priority: P1)

As the user, I want a list view with filters and free-text search so I
can find a specific card across projects, categories, and tags without
scrolling a Kanban board.

**Why this priority**: As soon as the card count exceeds what fits on
screen, the Kanban view alone is insufficient. List + filters is what
makes the system usable past ~20 cards.

**Independent Test**: With Stories 1 + 2 implemented, the user can
populate the system with cards across multiple projects/categories/tags,
open the list view, apply filters and a search term, and see only the
matching cards.

**Acceptance Scenarios**:

1. **Given** cards across multiple projects, **When** the user selects
   project `foo` in the filters, **Then** only cards with
   `project == "foo"` are shown.
2. **Given** cards with various tags, **When** the user selects tags
   `a` and `b`, **Then** only cards tagged with both `a` AND `b` are
   shown.
3. **Given** a card whose description contains "kernel", **When** the
   user searches for "kernel", **Then** the card appears in the
   results regardless of which column/status it occupies.
4. **Given** an active set of filters, **When** the user clicks a row,
   **Then** the card detail view opens with full content (title,
   status, project, category, tags, description, comments).
5. **Given** the list view, **When** no filters are applied, **Then**
   cards in `Cut` are excluded by default and a toggle is available
   to include them.
6. **Given** archived cards exist, **When** "Show Archived" is off
   (default), **Then** archived cards are excluded from both list and
   Kanban views; **When** "Show Archived" is on, **Then** archived
   cards appear alongside non-archived cards, visually marked as
   archived.

---

### User Story 3 - Edit card content, manage comments, archive (Priority: P2)

As the user, I want to edit any card field, add / edit / delete
comments, and archive cards I no longer want in my normal views, so
cards can carry the context, notes, and history I accumulate while
working on them — and so finished work can step out of the way without
being abandoned (`Cut`) or destroyed.

**Why this priority**: Capture and triage (P1) deliver the spine; edit,
comments, and archive deliver the value of using kcard as a sustained
thinking surface. Without this, kcard is a status board, not a card
system.

**Independent Test**: The user opens an existing card, edits the title,
changes the project, adds a tag, writes a markdown description, posts a
comment, edits the comment, deletes a different comment, archives the
card, reloads with "Show Archived" off (card hidden) and on (card
visible, marked archived), and sees all changes persisted.

**Acceptance Scenarios**:

1. **Given** an existing card, **When** the user edits the title and
   saves, **Then** the new title is persisted and `updated_at`
   advances.
2. **Given** a card detail view, **When** the user writes a markdown
   description with headings, code blocks, and lists, **Then** a
   preview renders the markdown faithfully and the saved value is the
   raw markdown.
3. **Given** a card, **When** the user posts a comment, **Then** the
   comment appears in chronological order with its `created_at`
   timestamp and persists across reload.
4. **Given** an existing comment, **When** the user edits it, **Then**
   the new body is persisted, the comment's `updated_at` advances, and
   the UI indicates the comment was edited.
5. **Given** an existing comment, **When** the user deletes it,
   **Then** the comment is removed and no longer appears on reload.
6. **Given** the tag input, **When** the user types a tag that does
   not yet exist, **Then** the tag is created on save and becomes
   available for autocompletion on other cards.
7. **Given** a card, **When** the user archives it, **Then** the card
   is hidden from default views, remains visible when "Show Archived"
   is on, and can be unarchived back into normal visibility.

---

### User Story 4 - Drive kcard from a CLI (Priority: P2)

As the user, I want a CLI that mirrors the core REST operations so I
can add, edit, list, comment on, and archive cards from a terminal or
script without opening a browser.

**Why this priority**: The user works primarily in terminals; a CLI
removes friction for quick captures and enables scripting. P2 because
the web UI satisfies the primary capture/triage flow.

**Independent Test**: With backend + CLI shipped, the user can run
`kcard cards create --title "Title" --status Backlog`,
`kcard cards list --status Active`,
`kcard cards edit <id> --status Active`,
`kcard comments add <id> --body "note"`, and
`kcard cards archive <id>`, each producing the expected effect
verifiable in the web UI.

**Acceptance Scenarios**:

1. **Given** an installed CLI configured against the backend, **When**
   the user runs `kcard cards create --title "Read paper" --project
   research --tag ml --tag paper`, **Then** a card is created with
   those values and the CLI prints the new card's id and a success
   indication on stdout.
2. **Given** a CLI invocation that fails (e.g., invalid status),
   **When** it runs, **Then** the error message goes to stderr with a
   non-zero exit code and the stdout stream remains empty (or
   contains only the requested JSON payload when `--format json` is
   set).
3. **Given** `--format json`, **When** the user runs any read command,
   **Then** stdout contains a parseable JSON document matching the
   REST response schema.
4. **Given** destructive deletion is disabled (default), **When** the
   user runs `kcard cards delete <id>`, **Then** the CLI exits
   non-zero with an error explaining how to enable destructive
   deletion. **When** destructive deletion is enabled, **Then** the
   card and its comments are hard-deleted and the CLI prints
   confirmation.

---

### User Story 5 - Drive kcard from an AI agent over MCP (Priority: P3)

As the user, I want an MCP surface exposing card operations so an AI
coding agent can list, search, create, update, comment on, and archive
cards inside my normal agent workflows.

**Why this priority**: Valuable but downstream of Web UI + CLI being
correct. MCP is most useful once the underlying behavior is stable.

**Independent Test**: With the MCP server registered in the user's
agent, the agent can call `list_cards`, `search_cards`, `create_card`,
`update_card`, `add_comment`, `archive_card`, and `get_card` and
receive structured JSON suitable for reasoning over.

**Acceptance Scenarios**:

1. **Given** the MCP server is running, **When** an agent calls
   `list_cards` with `{status: "Active"}`, **Then** the response is a
   JSON array of cards whose status is `Active`, matching the REST
   `GET /cards?status=Active` payload shape.
2. **Given** the MCP manifest, **When** the agent inspects it,
   **Then** every exposed tool has a name, description, and JSON
   schema for its inputs and outputs.
3. **Given** an MCP `create_card` call with invalid fields, **When**
   it runs, **Then** the response is a structured error including
   the offending field(s) and a human-readable message.
4. **Given** destructive deletion is disabled, **When** an agent calls
   `delete_card`, **Then** the response is a structured error stating
   the operation is gated by configuration. (The MCP surface MUST
   never bypass the deletion gate.)

---

### User Story 6 - Self-host via Docker (Priority: P3)

As the user, I want to run kcard as a single container on my home
network, with its database persisted to a volume, so the system
survives restarts and is reachable from any device on the LAN.

**Why this priority**: Required for daily use, but only after the
application itself works. Local dev satisfies earlier stories.

**Independent Test**: The user runs `docker compose up -d`, opens the
published port from another device on the LAN, and confirms the web
UI loads, the API responds, and data created persists across
`docker compose down && docker compose up -d`.

**Acceptance Scenarios**:

1. **Given** a fresh checkout, **When** the user runs the documented
   `docker compose up`, **Then** the service starts and serves the
   web UI and API on the documented port.
2. **Given** cards created in the running container, **When** the
   container is recreated, **Then** all cards, comments, and metadata
   remain intact via the mounted volume.
3. **Given** a request from another host on the local network,
   **When** it hits the API, **Then** CORS does not block the call.

---

### Edge Cases

- A card is created with a title consisting only of whitespace → the
  request is rejected with a clear validation error; no card is
  persisted.
- A card is updated to a `status` value not in the fixed enum → the
  request is rejected; the existing status is preserved.
- A filter combination returns zero results → the list/Kanban view
  shows an explicit empty state, not a blank page.
- A search term contains regex/SQL-like characters → the search treats
  the input as a literal substring; no injection occurs.
- A card has hundreds of comments → the detail view remains responsive
  and renders the full comment thread in chronological order.
- The user opens the same card in two browser tabs and edits both →
  last-write-wins; the later save overwrites the earlier, and reload
  shows the latest persisted state.
- The user attempts to hard-delete a card while destructive deletion
  is disabled (the default) → the request is rejected with an
  explanation pointing at the configuration switch. The user retains
  the `Cut` status and archive flag as non-destructive removal
  options.
- The user hard-deletes a card while destructive deletion is enabled
  → the card and all its comments are removed from the database
  without recovery; the UI confirms the irreversible action before
  proceeding.
- A markdown description includes an embedded image URL or script →
  rendering sanitizes any active content; only safe inline content
  renders.
- The user changes a card's status (drag-and-drop or direct edit)
  → the card is automatically placed at the top of the target
  column's manual rank order.
- The user reorders cards within a Kanban column via drag-and-drop
  → the new manual rank persists and is reflected on reload.
- The user archives a card that is currently shown in the active
  filter → the card immediately disappears from the view (unless
  "Show Archived" is on); unarchive restores it.
- The user edits a comment they posted earlier → the edited body
  replaces the prior content; the comment's `updated_at` advances
  and the UI indicates "edited".

## Requirements *(mandatory)*

### Functional Requirements

> **Numbering note**: FR identifiers are grouped by topic, not by
> numeric order. The ranges (FR-001..009, FR-029..035, FR-010..028)
> reflect the order in which requirement groups were authored; the
> grouping below is canonical and traceability links use the FR-###
> identifier as the stable key.

**Cards**

- **FR-001**: System MUST allow the user to create a card with a
  required `title` and a `status` defaulting to `Backlog`. New cards
  MUST be created with `archived = false`.
- **FR-002**: System MUST persist optional card fields: `project`
  (string), `category` (string), `tags` (list of strings), and
  `description` (markdown text).
- **FR-003**: System MUST automatically maintain `id`, `created_at`,
  and `updated_at` for every card; `updated_at` MUST advance on any
  field change.
- **FR-004**: System MUST restrict `status` to the fixed enum:
  `Backlog`, `Research`, `OnDeck`, `Active`, `Done`, `Cut`.
- **FR-005**: System MUST allow the user to update any card field via
  the REST API. Hard delete of a card MUST also be available via the
  REST API but MUST be gated by the destructive-deletion configuration
  switch (see FR-034). Soft-removal alternatives (`Cut` status,
  `archived` flag) MUST remain unconditionally available.
- **FR-006**: System MUST validate that `title` is non-empty after
  trimming whitespace; invalid input MUST be rejected with a
  structured error and the card MUST NOT be persisted.

**Comments**

- **FR-007**: System MUST allow the user to add, edit, and delete
  markdown comments on any card. Comments record `id`, `card_id`,
  `body`, `created_at`, and `updated_at`.
- **FR-008**: System MUST return comments for a card in chronological
  (ascending `created_at`) order. Edits MUST update `updated_at` and
  MUST be visually distinguishable from never-edited comments in the
  UI.
- **FR-009**: When a card is hard-deleted, the system MUST delete its
  associated comments (no orphan comments). Soft-removal via `Cut`
  or `archived` MUST NOT delete comments.

**Archive (independent of status)**

- **FR-029**: Cards MUST carry a boolean `archived` flag, independent
  of `status`. Setting `archived = true` is reversible (unarchive)
  and MUST NOT alter the card's `status` or any other field beyond
  `updated_at`. (Visibility behavior is defined in FR-013.)
- **FR-030**: REST, CLI, and MCP surfaces MUST each expose archive
  and unarchive operations.

**Ranking within Kanban columns**

- **FR-031** *(rank)*: Cards MUST carry a per-card manual `rank`
  used to order cards within their Kanban column. Default list
  ordering (when no manual rank applies) is by `updated_at`
  descending.
- **FR-032**: When a card's `status` changes (drag-and-drop, direct
  edit, CLI, MCP), the system MUST automatically place the card at
  the top of the target column's rank order.
- **FR-033**: The Kanban view MUST support drag-and-drop within a
  column to manually reorder cards; the new order MUST persist.

**Destructive deletion gate**

- **FR-034**: The system MUST expose a configuration switch
  ("Enable destructive deletion") that is OFF by default. When OFF,
  hard-delete requests on REST, CLI, and MCP MUST be rejected with a
  structured error explaining the gate. When ON, hard-delete
  succeeds and is irreversible.
- **FR-035**: The web UI MUST reflect the current gate state: when
  OFF, hard-delete affordances MUST be hidden or disabled; when ON,
  the UI MUST require an explicit confirmation (e.g., type-to-confirm
  or modal) before performing a hard delete.

**Browsing, filtering, and search**

- **FR-010**: System MUST support filtering cards by any combination
  of `status`, `project`, `category`, and `tags`. Multiple selected
  tags MUST combine with AND semantics.
- **FR-011**: System MUST support free-text search across `title` and
  `description`, treating the query as a case-insensitive literal
  substring.
- **FR-012**: System MUST expose distinct values for `project`,
  `category`, and `tags` so the UI and CLI can populate filter and
  autocomplete options.
- **FR-013**: Default list and Kanban views MUST exclude cards with
  status `Cut`; a user-visible toggle MUST be available to include
  them. Independently, default views MUST exclude cards with
  `archived = true`; a separate user-visible "Show Archived" toggle
  MUST be available to include them.

**Web UI**

- **FR-014**: The web UI MUST provide both a List view and a Kanban
  view of cards, with Kanban columns in the fixed order
  `Backlog → Research → OnDeck → Active → Done → Cut`.
- **FR-015**: The Kanban view MUST support drag-and-drop to change a
  card's status; the underlying status update MUST go through the
  same validation path as a direct field edit and MUST trigger the
  auto-rank-to-top behavior in FR-032.
- **FR-016**: The web UI MUST provide a detail view (drawer or modal)
  exposing every card field (including `archived`) for inspection
  and editing, plus the full chronological comment thread with
  controls to post, edit, and delete comments.
- **FR-017**: The web UI MUST default to a dark color scheme and MUST
  remain usable at viewport widths ≥ 1024 px (laptop) and ≥ 1440 px
  (desktop). Narrower viewports (tablet, phone) are out of scope for
  v1.
- **FR-018**: The web UI MUST persist the user's active filter, view
  selections, "Show Cut", and "Show Archived" toggles across page
  reloads.

**CLI**

- **FR-019**: The CLI MUST expose the command surface enumerated in
  [contracts/cli.md](contracts/cli.md), including at minimum
  `cards create`, `cards edit`, `cards list`, `cards move`,
  `cards rank`, `cards archive`, `cards unarchive`,
  `cards delete` (gated per FR-034), `comments add`/`edit`/`delete`,
  the metadata commands (`projects`, `categories`, `tags`), and
  `config get`/`set`.
- **FR-020**: The CLI MUST send results to stdout and errors to
  stderr, exit non-zero on failure, and accept a `--format json`
  flag that emits machine-parseable JSON for read commands.
  Auto-detection MUST default `--format` to `json` when stdout is not
  a TTY and to `table` when it is.
- **FR-021**: The CLI MUST honor `NO_COLOR` and produce plain output
  when the variable is set or when stdout is not a TTY.

**MCP**

- **FR-022**: The MCP server MUST expose at least the operations
  `list_cards`, `search_cards`, `get_card`, `create_card`,
  `update_card`, `add_comment`, `update_comment`, `delete_comment`,
  `archive_card`, `unarchive_card`, and `delete_card` (gated per
  FR-034).
- **FR-023**: Every MCP tool MUST publish input and output JSON
  schemas in its manifest, and responses MUST be structured JSON
  suitable for LLM consumption.
- **FR-024**: MCP error responses MUST be structured (not free-form
  prose) and MUST identify the offending field(s) when applicable.

**Deployment & runtime**

- **FR-025**: The system MUST ship as a single published Docker image
  containing the API server and the built web UI. The image MUST be
  runnable in two documented topologies: (a) a local `compose.yml`
  that bundles the image with its own PostgreSQL service for
  development and standalone use, and (b) a managed-host topology
  (e.g., ansible-k on kubsdb) where the image runs alone and connects
  to an externally provided PostgreSQL via a configurable connection
  string. In both topologies the database storage MUST be durable
  (mounted volume or external managed instance).
- **FR-026**: The HTTP API MUST permit cross-origin requests from
  hosts on the user's local network so the web UI and CLI can be
  used from any LAN device.
- **FR-027**: The system MUST operate as a single-user system with
  no authentication, relying on the user's network boundary for
  access control.
- **FR-028**: Error responses MUST be actionable (state what went
  wrong and what the user can do) and MUST NOT expose raw stack
  traces in non-debug mode.

### Key Entities

- **Card**: The primary unit of work or thought tracked by kcard.
  Attributes: `id`, `title`, `status` (fixed enum), `project` (free
  text), `category` (free text), `tags` (set of free text), markdown
  `description`, `archived` (boolean, default false), `rank`
  (orderable value scoped to its column), `created_at`, `updated_at`.
  Has zero or more comments.
- **Comment**: A timestamped, markdown-formatted note attached to
  exactly one card. Attributes: `id`, `card_id`, `body`, `created_at`,
  `updated_at`. Editable and deletable. Lifetime is bounded by the
  parent card's lifetime (hard delete only).
- **Status**: A fixed enumeration of six values that defines the
  Kanban column structure and the workflow stages a card can occupy.
- **Tag / Project / Category**: Free-text labels attached to cards.
  No standalone lifecycle; their domains are derived from the values
  in use across the current card set.
- **System Configuration**: At minimum, an `enable_destructive_delete`
  flag (default false) governing whether hard-delete operations are
  permitted across REST, CLI, and MCP.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From an empty system, the user can capture a new card
  (title only) in under 10 seconds via either the web UI or the CLI.
- **SC-002**: With 500 cards in the database, the list view loads
  initial results in under 1 second on the user's primary device on
  the local network.
- **SC-003**: With 500 cards in the database, a free-text search
  returns matching results in under 500 ms.
- **SC-004**: Dragging a card between Kanban columns reflects the
  new status in any other open client (after refresh) within one
  reload, with zero lost updates over a sequence of 50 consecutive
  drags. The moved card consistently appears at the top of the
  target column's rank order.
- **SC-005**: The user can complete the full Backlog → Research →
  OnDeck → Active → Done workflow for a card using only the CLI,
  scripted end-to-end, with each command exiting in under 500 ms
  against a local backend.
- **SC-006**: An AI agent, given only the MCP manifest, can
  successfully create a card, attach a comment, archive the card,
  and retrieve the resulting card on the first attempt in at least
  9 of 10 cold-start trials.
- **SC-007**: After `docker compose down && docker compose up -d`,
  100% of previously created cards, comments, and metadata
  (including `archived` and `rank`) are intact and visible.
- **SC-008**: Zero card status values outside the fixed enum exist
  in the database at any point during normal operation.
- **SC-009**: With destructive deletion disabled (default), zero
  hard-delete operations succeed across REST, CLI, and MCP in any
  fuzzing or scripted attempt; the gate cannot be bypassed by client
  choice.
- **SC-010**: Archived cards are invisible in 100% of default-view
  page loads and visible in 100% of loads with "Show Archived" on,
  with no card ever both shown and marked as archived without the
  toggle being active.

## Assumptions

- **Single user, trusted network**: kcard runs on the user's home
  network behind whatever ingress/firewall the user already operates.
  No authentication, accounts, multi-tenancy, audit logging, or
  authorization model is in scope.
- **Concurrency**: The user may have multiple clients (browser tabs,
  CLI shells, MCP agent) connected simultaneously. Conflict
  resolution is last-write-wins; no optimistic locking, no presence
  awareness, no realtime push to other clients in v1.
- **Markdown flavor**: Descriptions and comments use CommonMark plus
  GitHub-flavored extensions (tables, fenced code, task lists).
  Embedded HTML and scripts are sanitized.
- **Tag / project / category vocabulary**: All three are free text,
  created implicitly when first used on a card. Autocomplete is
  driven by the current set of distinct values.
- **Removal model**: Three concentric mechanisms exist —
  (a) `Cut` status for "abandoned but remembered",
  (b) `archived` flag for "out of the way but still active work I
  might revisit", and
  (c) hard delete for true destruction, gated OFF by default behind
  a configuration switch.
- **Ranking**: Manual rank applies within Kanban columns; status
  changes auto-place at top of the destination column. List view
  defaults to `updated_at` descending and is not affected by rank.
- **Pagination**: The personal-scale target (low thousands of cards
  lifetime) does not require paginated list endpoints in v1; the
  API may return the full filtered set. Pagination becomes a
  follow-up if measured load demands it.
- **Realtime sync**: Out of scope. Other clients see updates on
  reload, not via push.
- **Attachments, webhooks, presets, shortcuts, kwi integration**:
  All stretch goals from the planning document remain out of scope
  for this spec.
- **Tech stack**: Final choice (Rust definite; Python / Svelte /
  React possible) is deferred to `/speckit.plan` per the
  constitution. This spec is technology-agnostic.

## Dependencies

- A POSIX or Windows host capable of running Docker / Docker Compose
  for the deployed mode.
- A local development toolchain matching the stack chosen during
  planning (deferred).
