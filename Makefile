.PHONY: db-up db-reset db-test db-lint db-stop verify-roles

db-up:
	supabase start
	supabase db reset

db-reset:
	bash ./scripts/db-reset-local.sh

db-test:
	bash ./scripts/db-test.sh

db-lint:
	supabase db lint --level warning

db-stop:
	supabase stop

verify-roles:
	bash ./scripts/verify-no-superuser.sh
