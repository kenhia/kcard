#!/usr/bin/env bash
# Dump the kcard Postgres on one host and restore it on another.
#
# Usage:
#   scripts/migrate-data.sh dump [OUTFILE]
#       Dump from the local docker compose stack (container "kcard-pg").
#       OUTFILE defaults to ./kcard-<UTC timestamp>.dump.
#
#   scripts/migrate-data.sh restore INFILE
#       Restore INFILE into the local docker compose stack. Refuses to
#       run unless the target database is empty (zero rows in `cards`).
#
#   scripts/migrate-data.sh migrate-to USER@HOST [REMOTE_REPO_DIR]
#       End-to-end: dump locally, scp to USER@HOST, restore there.
#       REMOTE_REPO_DIR defaults to ~/src/kcard.
#       The remote host must already have the kcard stack running
#       (kcard-api will have applied migrations on first boot).
#
# Environment overrides (rarely needed):
#   PG_CONTAINER   docker container name (default: kcard-pg)
#   PG_USER        Postgres role (default: kcard)
#   PG_DB          Postgres database (default: kcard)

set -euo pipefail

PG_CONTAINER="${PG_CONTAINER:-kcard-pg}"
PG_USER="${PG_USER:-kcard}"
PG_DB="${PG_DB:-kcard}"

die() { echo "error: $*" >&2; exit 1; }

require_container() {
  docker inspect --format '{{.State.Status}}' "$PG_CONTAINER" >/dev/null 2>&1 \
    || die "container '$PG_CONTAINER' not found. Is the stack up?"
}

cmd_dump() {
  require_container
  local out="${1:-kcard-$(date -u +%Y%m%dT%H%M%SZ).dump}"
  echo "==> dumping $PG_DB from $PG_CONTAINER -> $out"
  docker exec -i "$PG_CONTAINER" \
    pg_dump -U "$PG_USER" -d "$PG_DB" --format=custom --no-owner --no-acl \
    > "$out"
  echo "==> wrote $(du -h "$out" | cut -f1) to $out"
  echo "$out"
}

cmd_restore() {
  local infile="${1:-}"
  [[ -n "$infile" ]] || die "usage: restore INFILE"
  [[ -f "$infile" ]] || die "no such file: $infile"
  require_container

  local count
  count="$(docker exec -i "$PG_CONTAINER" \
    psql -U "$PG_USER" -d "$PG_DB" -tAc 'SELECT count(*) FROM cards' 2>/dev/null || echo 'ERR')"
  if [[ "$count" == "ERR" ]]; then
    die "could not query cards table. Is the schema applied? (start kcard-api first)"
  fi
  if [[ "$count" != "0" ]]; then
    die "target db has $count rows in 'cards'; refusing to overwrite. Drop the volume first if intentional."
  fi

  echo "==> restoring $infile into $PG_DB"
  docker exec -i "$PG_CONTAINER" \
    pg_restore -U "$PG_USER" -d "$PG_DB" \
    --no-owner --no-acl --data-only --disable-triggers \
    < "$infile"

  echo "==> resetting sequences"
  docker exec -i "$PG_CONTAINER" psql -U "$PG_USER" -d "$PG_DB" <<'SQL'
SELECT setval(pg_get_serial_sequence('cards', 'id'),
              COALESCE((SELECT MAX(id) FROM cards), 0) + 1, false);
SELECT setval(pg_get_serial_sequence('comments', 'id'),
              COALESCE((SELECT MAX(id) FROM comments), 0) + 1, false);
SQL

  local restored
  restored="$(docker exec -i "$PG_CONTAINER" \
    psql -U "$PG_USER" -d "$PG_DB" -tAc 'SELECT count(*) FROM cards')"
  echo "==> done. cards table now has $restored rows."
}

cmd_migrate_to() {
  local dest="${1:-}"
  [[ -n "$dest" ]] || die "usage: migrate-to USER@HOST [REMOTE_REPO_DIR]"
  local remote_dir="${2:-~/src/kcard}"

  local dump
  dump="$(cmd_dump | tail -1)"
  local remote_path="/tmp/$(basename "$dump")"

  echo "==> scp $dump -> $dest:$remote_path"
  scp "$dump" "$dest:$remote_path"

  echo "==> running restore on $dest"
  # shellcheck disable=SC2087
  ssh "$dest" bash -s -- "$remote_path" "$remote_dir" <<'REMOTE'
set -euo pipefail
infile="$1"
repo_dir="$2"
cd "$repo_dir"
bash scripts/migrate-data.sh restore "$infile"
rm -f "$infile"
REMOTE

  echo "==> migration complete. Local dump kept at: $dump"
}

case "${1:-}" in
  dump)        shift; cmd_dump "$@" ;;
  restore)     shift; cmd_restore "$@" ;;
  migrate-to)  shift; cmd_migrate_to "$@" ;;
  ""|-h|--help)
    sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
    ;;
  *)
    die "unknown subcommand: $1 (try --help)"
    ;;
esac
