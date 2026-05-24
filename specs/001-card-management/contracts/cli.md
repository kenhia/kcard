# kcard CLI Contract

**Spec**: [../spec.md](../spec.md) — User Story 4 (P2)  
**Backend**: REST API ([rest-api.openapi.yaml](rest-api.openapi.yaml))  
**Crate**: `kcard-cli` (binary name `kcard`)  
**Framework**: clap v4 derive, reqwest blocking + rustls

The CLI is a thin client over the REST API. All operations map 1:1
to documented REST endpoints; the CLI does not implement business
logic. This file documents the user-facing command surface.

## Global flags

| Flag | Env | Default | Purpose |
|------|-----|---------|---------|
| `--server <URL>` | `KCARD_SERVER` | `http://localhost:8080` | API base URL |
| `--format <fmt>` | `KCARD_FORMAT`  | `table` (TTY) / `json` (pipe) | Output format: `table`, `json`, `yaml` |
| `--color <when>` | `NO_COLOR`     | `auto` | `always`, `auto`, `never` |
| `--quiet` / `-q` | — | off | Suppress non-error output |
| `--verbose` / `-v` | — | off | Repeatable; `-v` info, `-vv` debug |

Output format auto-detects: TTY → `table`, non-TTY → `json` (FR-022).
Color follows `NO_COLOR` per the convention.

## Commands

```text
kcard cards list   [--status …] [--project …] [--category …] [--tag …]…
                   [--include-cut] [--include-archived] [--search <q>]
kcard cards show   <id>
kcard cards create --title <t> [--status …] [--project …] [--category …]
                   [--tag …]… [--description-file <path> | --description <md>]
kcard cards edit   <id> [--title …] [--status …] [--project …] [--category …]
                   [--tag …]… [--description-file <path>]
kcard cards move   <id> --status <new-status>            # FR-032 auto-rank to top
kcard cards rank   <id> (--top | --before <id> | --after <id>)
kcard cards archive   <id>
kcard cards unarchive <id>
kcard cards delete <id> [--yes]                           # gated by config (FR-034)

kcard comments list   <card-id>
kcard comments add    <card-id> (--body <text> | --body-file <path> | -)
kcard comments edit   <comment-id> (--body <text> | --body-file <path> | -)
kcard comments delete <comment-id> [--yes]

kcard projects
kcard categories
kcard tags

kcard config get
kcard config set enable-destructive-delete (true|false)

kcard mcp                                                 # exec MCP server on stdio (replaces process)
kcard version
kcard completions <shell>                                 # bash | zsh | fish | powershell
```

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Generic error (network, server 5xx) |
| 2 | Usage error (bad flags / missing args) — clap default |
| 3 | Validation error (server 400) |
| 4 | Not found (server 404) |
| 5 | Destructive deletion disabled (server 409 `delete_disabled`) |

## Stdin conventions

`--body -` and `--description-file -` read the body from stdin. This
makes the CLI scriptable from editors and pipelines.

## Pretty output (table format)

`cards list` default columns: `ID  STATUS  TITLE  PROJECT  TAGS  UPDATED`.
`cards show` renders the card header in a key/value block, the description
as raw markdown (no rendering — terminal-safe), and comments numbered
in chronological order with `(edited)` markers per FR-008.

## Mapping table (CLI ↔ REST)

| CLI command | REST call |
|-------------|-----------|
| `cards list` | `GET /api/cards` |
| `cards show <id>` | `GET /api/cards/{id}` + `GET /api/cards/{id}/comments` |
| `cards create` | `POST /api/cards` |
| `cards edit <id>` | `PATCH /api/cards/{id}` |
| `cards move <id>` | `PATCH /api/cards/{id}` (with `status` only) |
| `cards rank <id>` | `POST /api/cards/{id}/rank` |
| `cards archive <id>` | `POST /api/cards/{id}/archive` |
| `cards unarchive <id>` | `POST /api/cards/{id}/unarchive` |
| `cards delete <id>` | `DELETE /api/cards/{id}` |
| `comments list <id>` | `GET /api/cards/{id}/comments` |
| `comments add <id>` | `POST /api/cards/{id}/comments` |
| `comments edit <id>` | `PATCH /api/comments/{id}` |
| `comments delete <id>` | `DELETE /api/comments/{id}` |
| `projects` / `categories` / `tags` | `GET /api/projects` / `…/categories` / `…/tags` |
| `config get` / `config set …` | `GET /api/config` / `PATCH /api/config` |
| `mcp` | `exec`s `kcard-mcp` (stdio, replaces the current process); not over REST |
