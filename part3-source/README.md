# Part 3 source staging (NOT yet wired into the build)

Branch: `build/hygienic-part3`, based on `build/hygienic-rust-api` (Part 2, CI green).
Full original spec: `docs/PART_3_BUILD_SPEC.md` (read it first; sections 15 and 19 matter most).

Everything here was split mechanically from that spec. **Nothing has been compiled,
migrated or tested.** It sits outside `crates/` and `supabase/` on purpose so it cannot
break the verified Part 2 build. The engineering agent moves it into place, makes it
compile, and records real results in `docs/PART_3_VERIFICATION.md`.

## Layout

| Folder | What | How to apply |
|---|---|---|
| `new/` | Files that do not exist in the repo yet (vendor, specialists, consultations, agentapi, admin modules, crypto.rs, phone.rs, auth/agent.rs, 3 tests, 1 migration) | Copy into the same relative paths |
| `merge/` | `lib.rs`, `app.rs`, `http/extract.rs`. The repo already has these and they changed during Part 2 compile fixes | **Three-way merge, do not overwrite.** Keep Part 2 fixes, add Part 3 modules, routes and extractors |
| `snippets/` | `rls_append.rs` (append to `db/rls.rs`), `Cargo_workspace_and_crate_deps.toml`, `env_additions.md` | Apply by hand |

## Known conflicts and required changes

1. **Migration number.** The spec calls it `20260101000015_part3_support.sql`, but `...0015` to
   `...0019` and three timestamped migrations already exist. It is staged as
   `20261205170000_part3_support.sql`. Never edit applied migrations. The mandatory
   `carts_agent_unique` index (spec 11.2) is already appended to it.
2. **Part 2 checkout condition** (`checkout/service.rs`, the `confirmed_by_user_at.is_none()` check) must become
   `confirmed_by_user_at.is_none() && ctx.agent_id().is_none()` (spec section 15, item 10). Do not forge `confirmed_by_user_at`.
3. **Agent cart upsert** in `agentapi/service.rs`: replace the insert with the `ON CONFLICT (user_id, agent_id)` version in spec 11.2 and remove the fallback `match`.
4. **New secret:** `CONTENT_ENCRYPTION_KEY_V1`. Placeholder in `.env.example` only. Add a deterministic **test-only** key to
   `.github/workflows/rust-api.yml` env. Never commit a real key.
5. **Dependencies:** `aes-gcm`, `subtle`, `zeroize` (see snippets). `rust_decimal` may be needed for `numeric(3,2)` ratings (spec 15, item 2).
6. **SQLx:** expect `query!` inference problems on enum arrays and numerics (spec 15, items 1-2). Fix with `query_as` or SQL casts without weakening constraints. Then `cargo sqlx prepare --workspace` and commit `.sqlx` and `Cargo.lock`.
7. **CI trigger:** `rust-api.yml` only runs on PRs into `build/hygienic-marketplace`. Open the Part 3 PR against `build/hygienic-rust-api` (stacked) or merge PR #2 first, and extend the workflow if needed.
8. **Tests:** spec 14.4 lists 15 database-backed integration tests that do not exist yet. They must run as `hygienic_app`, not `postgres`.

## Rules (carry over from Part 2)

- Runtime role is `hygienic_app`. No superuser, no `BYPASSRLS`, no Supabase service-role key.
- Local and development Supabase only. **Do not connect production Supabase or any production payment credentials.**
- Money is integer UGX. Payment capture, webhooks, notifications and payouts stay in Part 4.
- Add `docs/API_PART3.md` (spec section 17) and `docs/PART_3_VERIFICATION.md` (spec section 19).
- When done and green, delete `part3-source/`.

## Suggested order

1. Merge or stack on Part 2 (PR #2). 2. Apply migration and run `./scripts/db-test.sh`. 3. Add deps, `crypto.rs`, `phone.rs`, `auth/agent.rs`, then merge `extract.rs`.
4. Add modules one at a time (vendor, specialists, consultations, agentapi, admin), then merge `lib.rs` and `app.rs`.
5. Checkout correction. 6. SQLx prepare. 7. Integration tests. 8. Verification doc.
