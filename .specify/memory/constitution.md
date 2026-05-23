<!-- Sync Impact Report
Version change: N/A → 1.0.0 (initial ratification)
Added principles:
  - I. Spec-Driven Development (SDD)
  - II. Architecture First
  - III. Test-Driven Development (TDD)
  - IV. Code Standards Gate
  - V. Documentation
  - VI. Quality & Observability
  - VII. Simplicity & Intentional Design
Added sections:
  - Directory Structure
  - Pre-Commit Checks
  - Development Workflow
  - Governance
Removed sections: none
Templates requiring updates:
  - .specify/templates/plan-template.md ⚠ verify Constitution Check aligns
  - .specify/templates/spec-template.md ⚠ verify scope/requirements alignment
  - .specify/templates/tasks-template.md ⚠ verify task categorization
Follow-up TODOs:
  - Tech stack decision (Rust definite; Python/Svelte/React TBD) to be finalized in planning; prune unused pre-commit blocks once decided
-->

# kcard Constitution

## Core Principles

### I. Spec-Driven Development (SDD)

All changes MUST be documented in `/specs/` before implementation begins.
Iteration-scoped changes live in their spec directory (e.g.,
`/specs/001-feature-name/spec.md`). Ad-hoc changes that fall outside an
active spec MUST be added to the current spec or to
`/specs/supplemental-spec.md`.

A combined specification at `/docs/specification.md` MUST be created or
updated during the polish phase of each spec and following any ad-hoc
changes. This serves as the canonical, up-to-date reference for the full
system.

- No code change without a corresponding spec entry.
- Specs define acceptance criteria before implementation starts.
- Spec updates are part of the definition of done for every iteration.

### II. Architecture First

An architecture document at `docs/architecture.md` MUST be maintained as
the authoritative technical reference for the system. kcard spans
multiple components (backend service, web UI, CLI, MCP surface, SQLite
schema), and these MUST remain coherent.

- The architecture document MUST be updated during the polish phase of
  each spec and following ad-hoc changes.
- Supporting documents MUST remain consistent with the architecture
  document.
- Architectural decisions MUST be recorded with rationale.
- Implementation MUST NOT diverge from the documented architecture
  without updating the architecture document first.

### III. Test-Driven Development (TDD)

TDD is mandatory for all new code changes. The Red-Green-Refactor cycle
MUST be followed:

1. Write a failing test that captures the requirement.
2. Implement the minimum code to make the test pass.
3. Refactor while keeping tests green.

- Tests MUST exist before or alongside the code they validate.
- Test coverage MUST NOT decrease with new changes.
- Integration tests are required for cross-component boundaries (REST
  API contract, MCP surface, CLI ↔ API, UI ↔ API).

### IV. Code Standards Gate

All code MUST pass the following checks before commit:

1. **Formatted** — code is auto-formatted per ecosystem tooling.
2. **Linted** — no lint errors or warnings.
3. **Type-checked** — static type analysis passes (where applicable).
4. **Unit tests** — all tests pass.

The CI variant of each check (strict/non-interactive) MUST pass clean.
This applies to both new and existing code — no broken windows.

Use of `--unsafe-fixes` (e.g., `ruff check --fix --unsafe-fixes`) MUST
be approved by the user before execution.

See [Pre-Commit Checks](#pre-commit-checks) for specific tooling per
language.

### V. Documentation

Each iteration (spec/sprint) MUST update user-facing documentation:

- **README.md** — project overview and getting started
- **Architecture** — `docs/architecture.md`
- **Setup** — `docs/setup.md` (Docker Compose, local dev, configuration)
- **Usage** — `docs/usage.md` (web UI, CLI, MCP usage)

Documentation updates are part of the definition of done for every
iteration, not a follow-up task. If a feature changes how the system is
built, configured, or used, the docs MUST reflect that before the
iteration is complete.

### VI. Quality & Observability

User experience MUST be consistent across all interfaces kcard exposes
(Web UI, CLI, REST, MCP). Specific standards:

- **CLI output**: Consistent formatting; errors to stderr, results to
  stdout; `--json` output available for scripting; `NO_COLOR` honored.
- **REST API responses**: Consistent error shape, status codes, and
  pagination patterns across all endpoints.
- **MCP responses**: Structured JSON suitable for LLM consumption;
  schemas published in the manifest.
- **Web UI**: Dark mode default, responsive, keyboard-accessible
  primary actions; errors surfaced inline with actionable messages.
- **Error messages**: Actionable — tell the user what went wrong and
  what they can do about it. Never expose raw stack traces in non-debug
  mode.
- **Logging**: Structured, leveled, and sufficient for debugging without
  being noisy at default verbosity.

### VII. Simplicity & Intentional Design

Every addition MUST justify its complexity. YAGNI applies:

- Do not add features, abstractions, or configuration options for
  hypothetical future requirements.
- Prefer explicit over implicit behavior.
- Start with the simplest approach that meets the spec; refactor only
  when measured need arises.
- Defensive coding at system boundaries only (user input, external APIs,
  file I/O). Trust internal code and framework guarantees.
- Stretch goals from the planning document MUST remain out of scope
  until promoted into a spec.

## Directory Structure

| Directory | Purpose | Git tracked |
|-----------|---------|-------------|
| `.scratch-agent/` | Temporary workspace for agent use | No (`.gitignore`) |
| `.scratch/` | Temporary workspace for user use | No (`.gitignore`) |
| `docs/` | Project documentation (architecture, setup, usage) | Yes |
| `specs/` | Iteration and supplemental specifications (SDD) | Yes |
| `.specify/` | Spec Kit memory, templates, and workflows | Yes |

Project-specific directories (e.g., `backend/`, `web/`, `cli/`, `mcp/`,
`deploy/`) will be added during planning once the stack is finalized;
updates to this table MUST accompany those additions.

## Pre-Commit Checks

The final stack will be selected during planning. Rust is committed;
Python, TypeScript/Svelte, and TypeScript/React are candidates. Retain
only the blocks that apply once the stack is finalized.

### Rust

```bash
# Standard
cargo fmt
cargo clippy --all-targets --all-features
cargo check
cargo test

# CI variant (must pass clean before commit)
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

### Python

```bash
# Standard
ruff format
ruff check            # or: ruff check --fix (no --unsafe-fixes without approval)
ty check
pytest

# CI variant (must pass clean before commit)
ruff format --check
ruff check
ty check
pytest -q
```

### TypeScript / Svelte

```bash
# Standard
prettier --write .
eslint .
svelte-check
vitest run
npx playwright test   # as needed for e2e

# CI variant (must pass clean before commit)
prettier --check .
eslint .
svelte-check
vitest run
npx playwright test
```

### TypeScript / React

```bash
# Standard
prettier --write .
eslint .
tsc --noEmit
vitest run
npx playwright test   # as needed for e2e

# CI variant (must pass clean before commit)
prettier --check .
eslint .
tsc --noEmit
vitest run
npx playwright test
```

## Development Workflow

1. **Spec** — Define or update the spec (`/specs/`).
2. **Plan** — Create implementation plan from spec.
3. **Implement** — Follow TDD; write tests first, then code.
4. **Check** — Run pre-commit checks (format, lint, type, test).
5. **Document** — Update `docs/` as needed.
6. **Review** — Verify constitution compliance before commit.

Ad-hoc changes follow the same workflow but reference
`/specs/supplemental-spec.md` instead of a feature spec.

## Governance

This constitution supersedes all other development practices for the
kcard project. All code changes, reviews, and architectural decisions
MUST verify compliance with these principles.

**Amendment procedure**:
1. Propose the change with rationale.
2. Document the amendment in this file.
3. Update the version number per semantic versioning:
   - **MAJOR**: Principle removal or backward-incompatible redefinition.
   - **MINOR**: New principle or materially expanded guidance.
   - **PATCH**: Clarifications, wording, or typo fixes.
4. Update `LAST_AMENDED_DATE`.
5. Propagate changes to dependent templates and documentation.

**Compliance review**: Every commit MUST pass the Code Standards Gate.
Architecture and spec alignment are verified during iteration polish.

**Version**: 1.0.0 | **Ratified**: 2026-05-23 | **Last Amended**: 2026-05-23
