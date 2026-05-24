# kcard — Usage

Three equivalent surfaces over the same `kcard-core` domain. Use whatever
matches the moment: the **Web UI** for browsing/dragging, the **CLI**
for scripting and SSH sessions, the **MCP** server for AI agents.

## Web UI

Default at `http://localhost:8080` (Path B) or `http://localhost:5173`
(Path A, dev).

- **Kanban board** (`/`) — six columns (Backlog · Research · OnDeck ·
  Active · Done · Cut). Drag cards between columns or within a column;
  ranks are persisted as `NUMERIC` midpoints so order is stable.
- **List view** (`/list`) — flat table with filter sidebar
  (search · project · category · tags · include cut · include archived).
  Filters persist in `localStorage` under `kcard:filters`.
- **Card detail** — markdown description (sanitized via DOMPurify),
  tag chips with autocomplete, comment thread with edit history
  (`(edited)` badge when `updated_at != created_at`), archive /
  unarchive, delete (gated, see below).

## CLI (`kcard`)

Full reference: [contracts/cli.md](../specs/001-card-management/contracts/cli.md).
Global flags: `--server` (env `KCARD_SERVER`), `--format table|json|yaml`
(env `KCARD_FORMAT`; auto: TTY→table, pipe→json), `--color
always|auto|never` (respects `NO_COLOR`).

Common operations:

```bash
# Cards
kcard cards list --status OnDeck --tag urgent
kcard cards show 42
kcard cards create --title "New idea" --project research --tag draft
kcard cards edit 42 --status Active
kcard cards move 42 --status Done                # auto-ranks to top
kcard cards rank 42 --before 17                  # within column
kcard cards archive 42
kcard cards delete 42 --yes                      # gated, see below

# Comments
kcard comments add 42 --body "ship it"
echo "from stdin" | kcard comments add 42
kcard comments edit 99 --body "edited body"

# Metadata
kcard projects
kcard categories
kcard tags

# Config (destructive-delete gate, FR-034)
kcard config get
kcard config set enable-destructive-delete true

# MCP entry-point
kcard mcp                # exec's kcard-mcp on stdio
```

Exit codes: 0 success · 1 generic/transport · 2 usage (clap) ·
3 validation · 4 not found · 5 destructive deletion disabled.

## MCP (AI agents)

The `kcard-mcp` binary speaks MCP on stdio (rmcp v0.1). Register it in
your agent host (Claude Desktop, Continue, Aider, …) with:

```jsonc
{
  "mcpServers": {
    "kcard": {
      "command": "kcard-mcp",
      "env": {
        "DATABASE_URL": "postgres://kcard:kcard@localhost:5432/kcard",
        "KCARD_LOG": "info"
      }
    }
  }
}
```

Fourteen tools, fully described by their JSON Schemas in
[contracts/mcp-tools.json](../specs/001-card-management/contracts/mcp-tools.json):

| Tool              | Purpose                                      |
| ----------------- | -------------------------------------------- |
| `list_cards`      | Filter by status/project/category/tags       |
| `search_cards`    | Case-insensitive substring search            |
| `get_card`        | Fetch a card + its comments                  |
| `create_card`     | Create (defaults to Backlog, top of column)  |
| `update_card`     | Patch fields; status change auto-ranks       |
| `delete_card`     | Hard delete (gated)                          |
| `archive_card`    | Set `archived=true` (idempotent)             |
| `unarchive_card`  | Set `archived=false`                         |
| `add_comment`     | Append a comment                             |
| `update_comment`  | Edit body; advances `updated_at`             |
| `delete_comment`  | Delete (not gated)                           |
| `list_projects`   | Distinct project values                      |
| `list_categories` | Distinct category values                     |
| `list_tags`       | Distinct tag values                          |

Tool errors are returned as `CallToolResult { is_error: true, content:
[{type:"text", text: "{\"code\":\"...\",\"message\":\"...\"}"}] }` with
codes `validation_error` · `not_found` · `delete_disabled` · `internal`.

### Destructive-delete gate (FR-034)

Hard `delete_card` is off by default and returns the structured
`delete_disabled` error on all three surfaces (HTTP 409, CLI exit 5,
MCP error payload). Enable per-environment:

```bash
kcard config set enable-destructive-delete true
```

Archive (`archive_card` / `cards archive`) is always available and is
the recommended way to hide cards from default views without losing data.
