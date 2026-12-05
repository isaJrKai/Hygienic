#!/usr/bin/env bash
set -Eeuo pipefail

: "${DATABASE_URL:?DATABASE_URL is required}"
: "${WORKER_DATABASE_URL:?WORKER_DATABASE_URL is required}"

check_url() {
  local label="$1"
  local url="$2"
  local row

  row="$(psql "$url" -Atc \
    "SELECT current_user || '|' || rolsuper || '|' || rolbypassrls || '|' || rolcreatedb || '|' || rolcreaterole
       FROM pg_roles WHERE rolname = current_user")"

  IFS='|' read -r role super bypass createdb createrole <<<"$row"

  if [[ "$super" != "f" || "$bypass" != "f" || "$createdb" != "f" || "$createrole" != "f" ]]; then
    echo "$label role $role has unsafe privileges: $row" >&2
    exit 1
  fi

  echo "$label role verified: $role"
}

check_url "API" "$DATABASE_URL"
check_url "Worker" "$WORKER_DATABASE_URL"

Mark scripts executable:

chmod +x scripts/db-reset-local.sh scripts/db-test.sh scripts/verify-no-superuser.sh

7. Database CI