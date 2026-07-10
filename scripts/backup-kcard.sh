#!/usr/bin/env bash
# Daily kcard backup: dump Postgres to a timestamped file and prune old
# backups. Designed to be driven by a systemd user timer (see
# deploy/systemd/) but runnable by hand.
#
# Environment:
#   KCARD_BACKUP_DIR   destination dir (default: /gratch/kcard-Backup)
#   KCARD_BACKUP_KEEP  retention in days (default: 30)

set -euo pipefail

BACKUP_DIR="${KCARD_BACKUP_DIR:-/gratch/kcard-Backup}"
KEEP_DAYS="${KCARD_BACKUP_KEEP:-30}"

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
out="${BACKUP_DIR}/kcard-${stamp}.dump"

mkdir -p "$BACKUP_DIR"
"${script_dir}/migrate-data.sh" dump "$out"

# Prune dumps older than KEEP_DAYS, but always keep at least the most
# recent 7 regardless of age.
mapfile -t old < <(find "$BACKUP_DIR" -maxdepth 1 -type f -name 'kcard-*.dump' \
  -mtime "+${KEEP_DAYS}" -printf '%T@ %p\n' | sort -n | awk '{print $2}')
mapfile -t all < <(find "$BACKUP_DIR" -maxdepth 1 -type f -name 'kcard-*.dump' \
  -printf '%T@ %p\n' | sort -rn | awk '{print $2}')

keep_floor=7
if (( ${#all[@]} > keep_floor )); then
  declare -A keep
  for ((i=0; i<keep_floor && i<${#all[@]}; i++)); do
    keep["${all[i]}"]=1
  done
  for f in "${old[@]}"; do
    if [[ -z "${keep[$f]:-}" ]]; then
      echo "==> pruning $(basename "$f")"
      rm -f "$f"
    fi
  done
fi

echo "==> backup ok: $out"
