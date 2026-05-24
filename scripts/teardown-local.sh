#!/usr/bin/env bash
# Teardown for the local kai integration test stack.
# Stops compose, removes the named volume + network, kills the preview server,
# and (with --image) also deletes the kcard:dev image.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

echo "==> compose down -v --remove-orphans"
docker compose -f deploy/compose.yml down -v --remove-orphans || true

echo "==> killing vite preview on :4173"
PIDS="$(lsof -ti tcp:4173 2>/dev/null || true)"
if [ -n "$PIDS" ]; then
  kill $PIDS 2>/dev/null || true
  sleep 1
  PIDS="$(lsof -ti tcp:4173 2>/dev/null || true)"
  [ -n "$PIDS" ] && kill -9 $PIDS 2>/dev/null || true
fi

if [ "${1:-}" = "--image" ]; then
  echo "==> removing kcard:dev image"
  docker image rm kcard:dev || true
  echo "==> pruning dangling layers"
  docker image prune -f
fi

echo "==> done"
