#!/usr/bin/env bash
set -Eeuo pipefail

status_json="$(supabase status --output json)"
db_url="$(printf '%s' "$status_json" | python3 -c 'import json,sys; print(json.load(sys.stdin)["DB_URL"])')"

case "$db_url" in
  *127.0.0.1*|*localhost*) ;;
  *)
    echo "Refusing to run mutation-capable database tests against non-local URL." >&2
    exit 1
    ;;
esac

export PGPASSWORD="${HYGIENIC_APP_DB_PASSWORD:-local-app-password}"

for fixture in supabase/tests/fixtures/*.sql; do
  [[ -f "$fixture" ]] || continue
  psql "$db_url" -v ON_ERROR_STOP=1 -f "$fixture"
done

for test_file in supabase/tests/[0-9][0-9][0-9]_*.sql; do
  echo "Running $test_file"
  psql "$db_url" -v ON_ERROR_STOP=1 \
    -c "SET ROLE hygienic_app;" \
    -f "$test_file"
done

Because SET ROLE hygienic_app does not use the role password, this script may connect locally as the Supabase database owner and immediately reduce privileges. The test itself executes under hygienic_app.