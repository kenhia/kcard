#!/usr/bin/env bash
# scripts/smoke-compose.sh — Phase 8 / T068 smoke test for the Docker topology.
#
# Brings up `deploy/compose.yml`, waits for /api/health, creates a card via
# the `kcard` CLI against the live container, restarts the kcard service,
# and verifies the card survived the restart (volume persistence + clean
# shutdown). Run with KCARD_IMAGE pre-set or after `docker build -t kcard:dev .`.
#
# Exit codes:
#   0 on success
#   non-zero on any failure (and `docker compose logs` printed to stderr)

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
COMPOSE_FILE="${COMPOSE_FILE:-$REPO_ROOT/deploy/compose.yml}"
CLI="${CLI:-$REPO_ROOT/target/debug/kcard}"
PORT="${KCARD_PORT:-8080}"
BASE_URL="http://localhost:$PORT"

log()  { printf '[smoke] %s\n' "$*" >&2; }
fail() { log "FAIL: $*"; docker compose -f "$COMPOSE_FILE" logs --tail=50 kcard postgres >&2 || true; exit 1; }

cleanup() {
  log "tearing down compose stack"
  docker compose -f "$COMPOSE_FILE" down -v --remove-orphans >/dev/null 2>&1 || true
}
trap cleanup EXIT

[ -x "$CLI" ] || fail "kcard CLI not found at $CLI (run: cargo build -p kcard-cli)"

log "starting compose stack ($COMPOSE_FILE)"
docker compose -f "$COMPOSE_FILE" up -d

log "waiting for /api/health"
for _ in $(seq 1 60); do
  if curl -fsS "$BASE_URL/api/health" >/dev/null 2>&1; then
    break
  fi
  sleep 1
done
curl -fsS "$BASE_URL/api/health" >/dev/null || fail "health never came up"

log "creating card via CLI"
CARD_JSON=$("$CLI" --server "$BASE_URL" --format json cards create --title "smoke-test card" --status Backlog)
CARD_ID=$(printf '%s' "$CARD_JSON" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
[ -n "$CARD_ID" ] || fail "could not extract card id"
log "created card id=$CARD_ID"

log "restarting kcard service"
docker compose -f "$COMPOSE_FILE" restart kcard

log "waiting for /api/health again"
for _ in $(seq 1 60); do
  if curl -fsS "$BASE_URL/api/health" >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

log "fetching card after restart"
FETCHED=$("$CLI" --server "$BASE_URL" --format json cards show "$CARD_ID")
TITLE=$(printf '%s' "$FETCHED" | python3 -c 'import json,sys; print(json.load(sys.stdin)["card"]["title"])')
[ "$TITLE" = "smoke-test card" ] || fail "card title mismatch after restart: got '$TITLE'"

log "OK — card survived restart"
