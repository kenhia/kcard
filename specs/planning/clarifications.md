# Spec 001-card-management — Open Clarifications

Three items in [../001-card-management/spec.md](../001-card-management/spec.md)
are marked `[NEEDS CLARIFICATION]`. Answer inline below (replace
`_(answer here)_` with your choice, or write a custom answer), then ping
the agent to fold answers back into the spec and rerun validation.

Choose an option letter, or write a custom answer next to **Custom**.

---

## Q1 — Card removal model

**Context (spec.md, FR-005 + Edge Cases):**

> System MUST allow the user to update any card field and to delete a
> card via the REST API.
>
> The user deletes a card that has comments → comments are removed with
> it (no orphan comments).

The status enum already includes `Cut`, which is a terminal "abandoned"
state. The planning doc also exposes `DELETE /cards/{id}`. Are these
two distinct removal mechanisms, or should one go away?

| Option | Answer | Implications |
|--------|--------|--------------|
| A | **Both.** `Cut` is the soft-archive (keep history, hide by default). `DELETE` is hard delete (row + comments gone, unrecoverable). | Two paths to remove. UI needs a "Delete permanently" affordance separate from "move to Cut". |
| B | **Cut only.** Drop `DELETE /cards/{id}` from the API; the only way to remove a card is to move it to `Cut`. | Simpler model. Nothing is ever truly destroyed; DB grows monotonically. CLI/MCP have no `delete`, only status-update to `Cut`. |
| C | **Delete only, no `Cut`.** Remove `Cut` from the status enum; deletion is hard delete. | Smallest enum, but loses the "I abandoned this and want to remember I did" signal. |
| Custom | _(answer here)_ | _(answer here)_ |

**Your choice:** A - but create fence around delete (checkbox or other config to "enable" delete)

---

## Q2 — Intra-column ordering on the Kanban view

**Context (spec.md, FR-014/FR-015 + Edge Cases):**

> The Kanban view MUST support drag-and-drop to change a card's
> status [...]
>
> The user reorders cards within a Kanban column.

Cards within a column need *some* order. Two reasonable models:

| Option | Answer | Implications |
|--------|--------|--------------|
| A | **Implicit by `updated_at` (desc).** Most recently touched cards float to the top. No manual reorder. | Simplest schema (no rank field). Order changes "for free" as you work. You cannot pin a card to the top. |
| B | **Manual rank.** Drag within a column reorders; persisted as a per-card rank/position field. | Lets you express priority within a column. Adds a rank field and rebalancing logic. UX needs distinct drop targets for "between" vs "into" column. |
| C | **Implicit by `created_at` (desc).** Newest first, static. | Predictable, but stale stuff piles up at the bottom of Active forever. |
| Custom | _(answer here)_ | _(answer here)_ |

**Your choice:** B - Cards dragged to new column (or other means to update status) should be automatically ranked to appear at top.

---

## Q3 — Comment edit / delete

**Context (spec.md, FR-007/FR-008 + Edge Cases):**

> System MUST allow the user to add a markdown comment to any card
> [...]
> The user edits a previously-posted comment.

The planning doc only specifies `GET` and `POST` for comments. What
should happen to existing comments?

| Option | Answer | Implications |
|--------|--------|--------------|
| A | **Append-only.** No edit, no delete. Mistakes get a follow-up comment. | Simplest. History is honest. Typos live forever. |
| B | **Editable, not deletable.** Comments can be edited in place; track `updated_at` on comment. No delete. | Lets you fix typos / reword without history hiding. Adds `updated_at` to comment schema and an edit endpoint. |
| C | **Editable and deletable.** Full CRUD on comments. | Most flexible, least history. Adds edit + delete endpoints and matching UI. |
| Custom | _(answer here)_ | _(answer here)_ |

**Your choice:** C - this app is meant for my solo use, so want the freedom here

---

## After you answer

Reply in chat with something like:

> Q1: B, Q2: A, Q3: Custom — editable for 5 minutes then locked

The agent will:

1. Resolve each `[NEEDS CLARIFICATION]` marker in
   [../001-card-management/spec.md](../001-card-management/spec.md).
2. Update the relevant FRs / Assumptions to match.
3. Re-run the quality checklist and report.
