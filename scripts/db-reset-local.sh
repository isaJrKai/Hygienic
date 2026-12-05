#!/usr/bin/env bash
set -Eeuo pipefail

if [[ "${HYGIENIC_ALLOW_REMOTE_DB:-0}" == "1" ]]; then
  echo "Refusing: the local reset script must never run with remote-write approval enabled." >&2
  exit 1
fi

status_json="$(supabase status --output json 2>/dev/null || true)"
if [[ -z "$status_json" ]] || ! grep -q '"DB_URL"' <<<"$status_json"; then
  echo "Local Supabase is not running. Start it with: supabase start" >&2
  exit 1
fi

db_url="$(printf '%s' "$status_json" | python3 -c 'import json,sys; print(json.load(sys.stdin)["DB_URL"])')"

case "$db_url" in
  *127.0.0.1*|*localhost*) ;;
  *)
    echo "Refusing to reset a non-local database: $db_url" >&2
    exit 1
    ;;
esac

supabase db reset
supabase db lint --level warning
bash ./scripts/db-test.sh