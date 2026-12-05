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

# Test as the actual restricted runtime role, not SET ROLE from postgres.
# The generated password exists only in this disposable local database.
test_password="$(python3 -c 'import secrets; print(secrets.token_hex(24))')"
psql "$db_url" -v ON_ERROR_STOP=1 -c "ALTER ROLE hygienic_app WITH PASSWORD '$test_password';"
export PGPASSWORD="$test_password"

for fixture in supabase/tests/fixtures/*.sql; do
  [[ -f "$fixture" ]] || continue
  psql "$db_url" -v ON_ERROR_STOP=1 -f "$fixture"
done

for test_file in supabase/tests/[0-9][0-9][0-9]_*.sql; do
  [[ "$test_file" == "supabase/tests/011_payout_guard.sql" ]] && continue
  [[ "$test_file" == "supabase/tests/013_part4_worker_security.sql" ]] && continue
  echo "Running $test_file as hygienic_app"
  psql -h 127.0.0.1 -p 54322 -U hygienic_app -d postgres -v ON_ERROR_STOP=1 -f "$test_file"
done

# Payout execution is a worker responsibility. Verify its database guard as the
# restricted worker role, never as postgres or the request API role.
worker_password="$(python3 -c 'import secrets; print(secrets.token_hex(24))')"
psql "$db_url" -v ON_ERROR_STOP=1 -c "ALTER ROLE hygienic_worker WITH PASSWORD '$worker_password';"
PGPASSWORD="$worker_password" psql -h 127.0.0.1 -p 54322 -U hygienic_worker -d postgres -v ON_ERROR_STOP=1 \
  -f supabase/tests/011_payout_guard.sql
PGPASSWORD="$worker_password" psql -h 127.0.0.1 -p 54322 -U hygienic_worker -d postgres -v ON_ERROR_STOP=1 \\
  -f supabase/tests/013_part4_worker_security.sql
