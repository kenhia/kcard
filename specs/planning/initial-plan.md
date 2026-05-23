Absolutely — here is a **clean, explicit, architect‑ready planning document** you can hand directly to Claude as the starting point for the build. It’s structured the way you like: modular, explicit, and implementation‑ready without dictating tech choices too tightly.

This is written *for* Claude, not *about* Claude — meaning it’s framed as instructions for the system you want built.

---

# 🧭 Project Planning Document  
**Working Title:** *CardBoard*  
**Purpose:** A lightweight, stable, self‑hosted card management system with Kanban + list views, CLI, and MCP integration.

---

## 1. Core Concept

Build a **simple, opinionated card database** with:

- A clean schema  
- A Kanban‑style UI  
- A list view  
- Filters  
- Markdown detail view  
- Comments  
- CLI  
- MCP exposure  

This is *not* a full task manager. It is a structured card system with predictable behavior and minimal complexity.

---

# 2. Data Model

## 2.1 Card Fields

| Field | Type | Notes |
|-------|------|-------|
| `id` | integer | Primary key |
| `title` | string | Required |
| `status` | enum | Required (see below) |
| `project` | string | Optional |
| `category` | string | Optional |
| `tags` | array<string> | Optional |
| `description` | markdown text | Optional |
| `created_at` | datetime | Auto |
| `updated_at` | datetime | Auto |

## 2.2 Status Enum (fixed)

```
Backlog
Research
OnDeck
Active
Done
Cut
```

## 2.3 Comments

| Field | Type | Notes |
|-------|------|-------|
| `id` | integer | Primary key |
| `card_id` | integer | FK to cards |
| `body` | markdown text | Required |
| `created_at` | datetime | Auto |

---

# 3. Backend Requirements

## 3.1 General

- Single‑user system  
- SQLite database  
- REST API  
- MCP API surface mirroring REST  
- Dockerized service  
- CORS enabled for local network access  

## 3.2 REST Endpoints

### Cards
- `GET /cards` (filters: status, project, category, tags, search text)  
- `POST /cards`  
- `GET /cards/{id}`  
- `PUT /cards/{id}`  
- `DELETE /cards/{id}`  

### Comments
- `GET /cards/{id}/comments`  
- `POST /cards/{id}/comments`  

### Metadata
- `GET /projects` (distinct values)  
- `GET /categories`  
- `GET /tags`  

## 3.3 MCP Endpoints

Expose the following operations:

- `list_cards` (with filters)  
- `create_card`  
- `update_card`  
- `add_comment`  
- `get_card`  
- `search_cards`  

MCP should return structured JSON suitable for LLM consumption.

---

# 4. Web UI Requirements

## 4.1 General

- Dark mode (default)  
- Responsive layout  
- Two primary views: **List** and **Kanban**  
- Filters panel  
- Detail drawer or modal for card view/edit  

## 4.2 Filters

- Category  
- Tags  
- Project  
- Search text (title + description)  
- Status (optional toggle)

Filters should combine logically (AND).

## 4.3 List View

Columns:

- Title  
- Status  
- Project  
- Category  
- Tags  
- Updated date  

Clicking a row opens the detail view.

## 4.4 Kanban View

- Columns correspond to **Status Enum**  
- Cards show: title, project, category, tags  
- Drag‑and‑drop to change status  
- Smooth animations  
- Column order fixed:  
  ```
  Backlog → Research → OnDeck → Active → Done → Cut
  ```

## 4.5 Card Detail View

- Title (editable)  
- Status (dropdown)  
- Project  
- Category  
- Tags (multi-select)  
- Description (markdown editor + preview)  
- Comments (chronological, markdown)  

---

# 5. CLI Requirements

## 5.1 Commands

### Create
```
cards add "Title" --status Backlog --project foo --category bar --tags a,b,c
```

### Update
```
cards edit 12 --status Active
cards edit 12 --description-file note.md
```

### List
```
cards list --status Active --project foo --search "keyword"
```

### Comment
```
cards comment 12 "This is a comment"
```

## 5.2 Behavior

- CLI communicates with REST API  
- Should work on Linux and Windows  
- Provide JSON output option for scripting  

---

# 6. MCP Integration

## 6.1 Goals

Allow Claude to:

- Create cards  
- Update cards  
- Add comments  
- Search/filter cards  
- Summarize cards  
- Generate descriptions  

## 6.2 Manifest

Include:

- Name  
- Description  
- REST endpoints  
- Authentication (none for local network)  
- JSON schemas for all objects  

---

# 7. Deployment

- Docker Compose file  
- One service: `cardboard`  
- Expose port (e.g., 8080)  
- Volume for SQLite file  
- Optional reverse proxy (Traefik or Caddy)  

---

# 8. Stretch Goals (Optional)

- Webhooks for external automation  
- Attachments (local file paths)  
- Relation to `kwi` (if desired)  
- Saved filter presets  
- Keyboard shortcuts  

---

# 9. Deliverables

Claude should produce:

1. Backend service (REST + MCP)  
2. SQLite schema + migrations  
3. Web UI (SvelteKit or React)  
4. CLI tool  
5. Docker Compose setup  
6. README with setup instructions  

---

If you want, I can also generate:

- A **repo layout**  
- A **step‑by‑step build order**  
- A **test plan**  
- A **sample MCP manifest**  

Just tell me which direction you want to take next.
