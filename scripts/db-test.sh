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
app_db_url="$(python3 - "$db_url" "$test_password" <<'PY'
import sys
from urllib.parse import urlsplit, urlunsplit
source = urlsplit(sys.argv[1])
userinfo = "hygienic_app:" + sys.argv[2]
host = source.hostname or "127.0.0.1"
if source.port:
    host += ":" + str(source.port)
if ":" in host and not host.startswith("["):
    host = "[" + host + "]"
print(urlunsplit((source.scheme, userinfo + "@" + host, source.path, source.query, source.fragment)))
PY
)"

for fixture in supabase/tests/fixtures/*.sql; do
  [[ -f "$fixture" ]] || continue
  psql "$db_url" -v ON_ERROR_STOP=1 -f "$fixture"
done

for test_file in supabase/tests/[0-9][0-9][0-9]_*.sql; do
  echo "Running $test_file as hygienic_app"
  psql "$app_db_url" -v ON_ERROR_STOP=1 -f "$test_file"
done
