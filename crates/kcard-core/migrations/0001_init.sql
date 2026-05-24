-- 0001_init.sql — kcard initial schema.
--
-- Implements specs/001-card-management/data-model.md verbatim:
--   - card_status enum (canonical Kanban column order, FR-014)
--   - cards table + indexes + CHECK constraints
--   - comments table with FK CASCADE (FR-009)
--   - config singleton with the destructive-delete gate (FR-034)
--   - touch_updated_at trigger (Invariant I3)

CREATE TYPE card_status AS ENUM (
    'Backlog',
    'Research',
    'OnDeck',
    'Active',
    'Done',
    'Cut'
);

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
    CONSTRAINT cards_tags_no_empty  CHECK (array_position(tags, '') IS NULL)
);

CREATE INDEX cards_status_archived_idx ON cards (status, archived);
CREATE INDEX cards_rank_idx            ON cards (status, rank ASC);
CREATE INDEX cards_project_idx         ON cards (project);
CREATE INDEX cards_category_idx        ON cards (category);
CREATE INDEX cards_tags_gin_idx        ON cards USING GIN (tags);
CREATE INDEX cards_search_idx          ON cards
    USING GIN (to_tsvector('english', title || ' ' || description));

CREATE TABLE comments (
    id         BIGSERIAL PRIMARY KEY,
    card_id    BIGINT      NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    body       TEXT        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    CONSTRAINT comments_body_nonempty CHECK (btrim(body) <> '')
);

CREATE INDEX comments_card_id_created_idx ON comments (card_id, created_at ASC);

-- Singleton config row. The BOOLEAN PK enforces single-row by construction.
CREATE TABLE config (
    singleton                  BOOLEAN PRIMARY KEY DEFAULT TRUE,
    enable_destructive_delete  BOOLEAN NOT NULL    DEFAULT FALSE,
    CONSTRAINT config_singleton CHECK (singleton = TRUE)
);

INSERT INTO config (singleton, enable_destructive_delete)
VALUES (TRUE, FALSE);

-- Invariant I3: updated_at advances on every mutation.
CREATE FUNCTION touch_updated_at() RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at := now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER cards_touch_updated_at
    BEFORE UPDATE ON cards
    FOR EACH ROW EXECUTE FUNCTION touch_updated_at();

CREATE TRIGGER comments_touch_updated_at
    BEFORE UPDATE ON comments
    FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
