# Hygienic Build Part 3: Vendor Portal, Consultations and Agentic Commerce API

## Summary

This is Part 3 of 6 of the Hygienic source build. It extends the Part 2 Rust API with every remaining authenticated business surface: the vendor portal (shop profile, catalogue management, image registration, order fulfilment, inventory, payout visibility), the specialist side (application, services, availability, bookings, outcomes), the client consultation journey (discovery, slots, booking, encrypted messaging, reviews), the agentic-commerce API (scoped agent tokens, delegated cart, quote, bounded order placement) and the admin moderation boundary (vendor approval, specialist verification, restricted-product review, audited access to consultation content).

It adds one migration (`20260101000015_part3_support.sql`) containing database-level transition guards, agent spend accounting and payout-period helpers, so business rules are enforced by PostgreSQL even if an API handler is wrong.

Everything here must be materialised and executed by a repository-enabled coding agent. Nothing in this chat has been compiled, migrated or tested. Every check stays **NOT VERIFIED** until the agent runs the commands in section 19 and records real output.

Design rules carried forward and tightened:

- **The database is the last line of defence.** Order and booking transitions, agent limits, payout approvals and consultation access all have SQL-level guards in addition to Rust checks.
- **Consultation content is encrypted in the API.** AES-256-GCM with a versioned key; PostgreSQL stores ciphertext only, and no admin policy can read plaintext without going through the audited function.
- **Agents are delegated, bounded and revocable.** An agent token never carries more authority than its owner, never exceeds its per-order and daily limits, and cannot place an order from an unconfirmed quote unless it holds explicit autonomous authority within those limits.
- **Money never moves inside a handler.** Vendor payouts are requested and approved; mobile-money capture stays with the Part 4 workers.
- **Every state change writes an audit row and, where another system must react, an outbox row, in the same transaction.**

# 1. Prerequisites check

Before starting, the agent must confirm Part 2 state:

```bash
git checkout build/hygienic-marketplace
git log --oneline -5
supabase start
supabase db reset
supabase db lint --level warning
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If any of these fail, fix Part 2 before continuing. Part 3 assumes:

- `app.profiles`, `app.vendors`, `app.specialists`, `app.bookings`, `app.agents`, `app.quotes` exist as defined in Part 1 (with the migration-0001 correction applied).
- `AppState`, `RequestContext`, `Authenticated`, `IdempotencyKey`, `set_request_context`, `enrich_user_context`, `ApiError`, `ApiOk<T>` are exported exactly as in Part 2.

# 2. New files

```text
hygienic/
├── supabase/
│   └── migrations/
│       └── 20260101000015_part3_support.sql        # new
├── crates/
│   └── hygienic-api/
│       ├── src/
│       │   ├── crypto.rs                           # new
│       │   ├── phone.rs                            # new
│       │   ├── http/
│       │   │   └── extract.rs                      # replaced
│       │   ├── auth/
│       │   │   └── agent.rs                        # new
│       │   ├── vendor/
│       │   │   ├── mod.rs
│       │   │   ├── dto.rs
│       │   │   ├── repo.rs
│       │   │   └── orders.rs
│       │   ├── specialists/
│       │   │   ├── mod.rs
│       │   │   ├── dto.rs
│       │   │   └── repo.rs
│       │   ├── consultations/
│       │   │   ├── mod.rs
│       │   │   ├── dto.rs
│       │   │   └── service.rs
│       │   ├── agentapi/
│       │   │   ├── mod.rs
│       │   │   ├── dto.rs
│       │   │   └── service.rs
│       │   ├── admin/
│       │   │   ├── mod.rs
│       │   │   ├── dto.rs
│       │   │   └── repo.rs
│       │   ├── app.rs                              # replaced
│       │   └── lib.rs                              # replaced
│       └── tests/
│           ├── crypto.rs                           # new
│           ├── phone.rs                            # new
│           └── agent_limits.rs                     # new
└── docs/
    └── API_PART3.md                                # new
```

# 3. Dependency additions

## 3.1 Root `Cargo.toml` workspace dependencies

Add these three lines to `[workspace.dependencies]`, keeping the existing entries unchanged:

```toml
aes-gcm = "0.10.3"
subtle = "2.6.1"
zeroize = { version = "1.8.1", features = ["zeroize_derive"] }
```

## 3.2 `crates/hygienic-api/Cargo.toml`

Add to `[dependencies]`:

```toml
aes-gcm.workspace = true
subtle.workspace = true
zeroize.workspace = true
```

# 4. Migration `20260101000015_part3_support.sql`

```sql
-- Part 3 support: transition guards, agent spend accounting, payout period helper,
-- vendor/specialist dashboard views. All objects are additive.

-- ---------------------------------------------------------------------------
-- Order transition guard.
-- Enforces app.order_transitions at the database level and releases reserved
-- stock when an order leaves the pipeline.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.guard_order_transition() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
  v_role text := app.current_role_name();
  v_allowed text[];
BEGIN
  IF NEW.status IS NOT DISTINCT FROM OLD.status THEN
    RETURN NEW;
  END IF;

  SELECT allowed_roles INTO v_allowed
  FROM app.order_transitions
  WHERE from_status = OLD.status AND to_status = NEW.status;

  IF v_allowed IS NULL THEN
    RAISE EXCEPTION 'illegal order transition % -> %', OLD.status, NEW.status
      USING ERRCODE = '23514';
  END IF;

  IF NOT (v_role = ANY(v_allowed) OR app.is_system()
          OR v_role IN ('ops_admin','super_admin') AND 'ops_admin' = ANY(v_allowed)) THEN
    RAISE EXCEPTION 'role % may not move an order from % to %', v_role, OLD.status, NEW.status
      USING ERRCODE = '42501';
  END IF;

  -- Optimistic concurrency: callers must send the version they read.
  NEW.version := OLD.version + 1;

  IF NEW.status = 'paid' AND NEW.paid_at IS NULL THEN
    NEW.paid_at := now();
  END IF;
  IF NEW.status = 'delivered' AND NEW.delivered_at IS NULL THEN
    NEW.delivered_at := now();
  END IF;
  IF NEW.status IN ('cancelled','failed') AND NEW.cancelled_at IS NULL THEN
    NEW.cancelled_at := now();
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS orders_transition_guard ON app.orders;
CREATE TRIGGER orders_transition_guard
  BEFORE UPDATE OF status ON app.orders
  FOR EACH ROW EXECUTE FUNCTION app.guard_order_transition();

-- Release reserved stock exactly once when an order ends without delivery.
CREATE OR REPLACE FUNCTION app.release_order_reservations() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE r record;
BEGIN
  IF NEW.status IN ('cancelled','failed','refunded')
     AND OLD.status NOT IN ('cancelled','failed','refunded') THEN
    FOR r IN SELECT variant_id, vendor_id, qty FROM app.order_items WHERE order_id = NEW.id LOOP
      UPDATE app.product_variants
         SET reserved_qty = GREATEST(reserved_qty - r.qty, 0)
       WHERE id = r.variant_id;

      INSERT INTO app.inventory_movements
        (variant_id, vendor_id, delta, reason, order_id, actor_user_id, note)
      VALUES
        (r.variant_id, r.vendor_id, r.qty, 'cancel_release', NEW.id,
         app.current_user_id(), 'reservation released');
    END LOOP;
  END IF;

  -- On delivery the reservation becomes a real stock decrement.
  IF NEW.status = 'delivered' AND OLD.status <> 'delivered' THEN
    FOR r IN SELECT variant_id, qty FROM app.order_items WHERE order_id = NEW.id LOOP
      UPDATE app.product_variants
         SET stock_qty = GREATEST(stock_qty - r.qty, 0),
             reserved_qty = GREATEST(reserved_qty - r.qty, 0)
       WHERE id = r.variant_id;
    END LOOP;
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS orders_release_reservations ON app.orders;
CREATE TRIGGER orders_release_reservations
  AFTER UPDATE OF status ON app.orders
  FOR EACH ROW EXECUTE FUNCTION app.release_order_reservations();

-- ---------------------------------------------------------------------------
-- Booking transition guard.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.guard_booking_transition() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
  v_role text := app.current_role_name();
  v_allowed text[];
BEGIN
  IF NEW.status IS NOT DISTINCT FROM OLD.status THEN
    RETURN NEW;
  END IF;

  SELECT allowed_roles INTO v_allowed
  FROM app.booking_transitions
  WHERE from_status = OLD.status AND to_status = NEW.status;

  IF v_allowed IS NULL THEN
    RAISE EXCEPTION 'illegal booking transition % -> %', OLD.status, NEW.status
      USING ERRCODE = '23514';
  END IF;

  IF NOT (v_role = ANY(v_allowed) OR app.is_system()
          OR v_role IN ('ops_admin','super_admin') AND 'ops_admin' = ANY(v_allowed)) THEN
    RAISE EXCEPTION 'role % may not move a booking from % to %', v_role, OLD.status, NEW.status
      USING ERRCODE = '42501';
  END IF;

  NEW.version := OLD.version + 1;

  IF NEW.status = 'confirmed' AND NEW.confirmed_at IS NULL THEN NEW.confirmed_at := now(); END IF;
  IF NEW.status = 'in_progress' AND NEW.started_at IS NULL THEN NEW.started_at := now(); END IF;
  IF NEW.status = 'completed' AND NEW.completed_at IS NULL THEN NEW.completed_at := now(); END IF;
  IF NEW.status IN ('cancelled','failed','no_show') AND NEW.cancelled_at IS NULL THEN
    NEW.cancelled_at := now();
  END IF;

  RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS bookings_transition_guard ON app.bookings;
CREATE TRIGGER bookings_transition_guard
  BEFORE UPDATE OF status ON app.bookings
  FOR EACH ROW EXECUTE FUNCTION app.guard_booking_transition();

-- ---------------------------------------------------------------------------
-- Agent spend accounting. Atomic, enforced regardless of API code.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.agent_record_spend(p_agent_id uuid, p_amount_ugx bigint)
RETURNS void
LANGUAGE plpgsql AS $$
DECLARE
  v_daily_limit bigint;
  v_per_order_limit bigint;
  v_spent bigint;
BEGIN
  SELECT daily_limit_ugx, per_order_limit_ugx
    INTO v_daily_limit, v_per_order_limit
  FROM app.agents
  WHERE id = p_agent_id AND status = 'active' AND expires_at > now()
  FOR UPDATE;

  IF v_daily_limit IS NULL THEN
    RAISE EXCEPTION 'agent is not active' USING ERRCODE = '42501';
  END IF;

  IF p_amount_ugx > v_per_order_limit THEN
    RAISE EXCEPTION 'order exceeds agent per-order limit' USING ERRCODE = '42501';
  END IF;

  INSERT INTO app.agent_daily_spend (agent_id, on_date, spent_ugx)
  VALUES (p_agent_id, (now() AT TIME ZONE 'Africa/Kampala')::date, p_amount_ugx)
  ON CONFLICT (agent_id, on_date)
  DO UPDATE SET spent_ugx = app.agent_daily_spend.spent_ugx + EXCLUDED.spent_ugx
  RETURNING spent_ugx INTO v_spent;

  IF v_spent > v_daily_limit THEN
    RAISE EXCEPTION 'order exceeds agent daily limit' USING ERRCODE = '42501';
  END IF;
END $$;

GRANT EXECUTE ON FUNCTION app.agent_record_spend(uuid, bigint) TO hygienic_app, hygienic_worker;

-- ---------------------------------------------------------------------------
-- Payout period helper: unpaid, delivered vendor earnings up to a cut-off.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION app.vendor_unpaid_balance(p_vendor_id uuid, p_until timestamptz)
RETURNS bigint
LANGUAGE sql STABLE AS $$
  SELECT COALESCE(SUM(o.vendor_net_ugx), 0)::bigint
  FROM app.orders o
  WHERE o.vendor_id = p_vendor_id
    AND o.status = 'delivered'
    AND o.delivered_at <= p_until
    AND NOT EXISTS (
      SELECT 1 FROM app.ledger_entries le
      WHERE le.order_id = o.id AND le.account = 'payouts'
    )
$$;

GRANT EXECUTE ON FUNCTION app.vendor_unpaid_balance(uuid, timestamptz)
  TO hygienic_app, hygienic_worker, authenticated;

-- ---------------------------------------------------------------------------
-- Dashboard views. RLS of the base tables still applies.
-- ---------------------------------------------------------------------------
CREATE OR REPLACE VIEW app.vendor_dashboard AS
SELECT
  v.id AS vendor_id,
  v.name,
  v.status,
  (SELECT count(*) FROM app.products p
     WHERE p.vendor_id = v.id AND p.status = 'active' AND p.deleted_at IS NULL) AS active_products,
  (SELECT count(*) FROM app.orders o
     WHERE o.vendor_id = v.id AND o.status IN ('paid','cod_confirmed','packing')) AS orders_to_fulfil,
  (SELECT count(*) FROM app.orders o
     WHERE o.vendor_id = v.id AND o.status = 'out_for_delivery') AS orders_in_transit,
  (SELECT count(*) FROM app.product_variants pv
     WHERE pv.vendor_id = v.id AND pv.is_active
       AND (pv.stock_qty - pv.reserved_qty) <= pv.low_stock_threshold) AS low_stock_variants,
  app.vendor_payable_balance(v.id) AS payable_balance_ugx
FROM app.vendors v;

CREATE OR REPLACE VIEW app.specialist_dashboard AS
SELECT
  s.id AS specialist_id,
  s.display_name,
  s.status,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'confirmed'
       AND b.scheduled_start >= now()) AS upcoming_bookings,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'in_progress') AS active_consultations,
  (SELECT count(*) FROM app.bookings b
     WHERE b.specialist_id = s.id AND b.status = 'completed') AS completed_consultations,
  (SELECT COALESCE(avg(r.rating), 0)::numeric(3,2) FROM app.consult_reviews r
     WHERE r.specialist_id = s.id AND r.status = 'published') AS average_rating,
  app.specialist_payable_balance(s.id) AS payable_balance_ugx
FROM app.specialists s;

GRANT SELECT ON app.vendor_dashboard, app.specialist_dashboard
  TO authenticated, hygienic_app;

-- ---------------------------------------------------------------------------
-- Agent token lookup helper used by the API under a system-scoped transaction.
-- ---------------------------------------------------------------------------
CREATE INDEX IF NOT EXISTS agents_client_id_active_idx
  ON app.agents(client_id) WHERE status = 'active';
```

# 5. Cryptography and phone modules

## 5.1 `crates/hygienic-api/src/crypto.rs`

```rust
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rand::RngCore;
use zeroize::Zeroizing;

use crate::error::ApiError;

pub const CURRENT_KEY_VERSION: i16 = 1;
const NONCE_LEN: usize = 12;

#[derive(Clone)]
pub struct ContentCipher {
    keys: Vec<(i16, Vec<u8>)>,
}

impl ContentCipher {
    /// Loads every configured key version. Version 1 is mandatory.
    pub fn from_env() -> anyhow::Result<Self> {
        let mut keys = Vec::new();

        for version in 1..=9i16 {
            let var = format!("CONTENT_ENCRYPTION_KEY_V{version}");
            if let Ok(value) = std::env::var(&var) {
                let raw = B64
                    .decode(value.trim())
                    .map_err(|_| anyhow::anyhow!("{var} must be base64"))?;
                if raw.len() != 32 {
                    anyhow::bail!("{var} must decode to exactly 32 bytes");
                }
                keys.push((version, raw));
            }
        }

        if !keys.iter().any(|(v, _)| *v == CURRENT_KEY_VERSION) {
            anyhow::bail!("CONTENT_ENCRYPTION_KEY_V1 is required");
        }

        Ok(Self { keys })
    }

    fn key_for(&self, version: i16) -> Result<&[u8], ApiError> {
        self.keys
            .iter()
            .find(|(v, _)| *v == version)
            .map(|(_, k)| k.as_slice())
            .ok_or_else(|| {
                ApiError::Internal(anyhow::anyhow!("encryption key version {version} is not loaded"))
            })
    }

    /// Returns nonce || ciphertext || tag.
    pub fn encrypt(&self, plaintext: &str) -> Result<(Vec<u8>, i16), ApiError> {
        let key_bytes = self.key_for(CURRENT_KEY_VERSION)?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));

        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|_| ApiError::Internal(anyhow::anyhow!("encryption failed")))?;

        let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);

        Ok((out, CURRENT_KEY_VERSION))
    }

    pub fn decrypt(&self, blob: &[u8], version: i16) -> Result<String, ApiError> {
        if blob.len() <= NONCE_LEN {
            return Err(ApiError::Internal(anyhow::anyhow!("ciphertext is too short")));
        }

        let key_bytes = self.key_for(version)?;
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key_bytes));
        let nonce = Nonce::from_slice(&blob[..NONCE_LEN]);

        let plaintext = Zeroizing::new(
            cipher
                .decrypt(nonce, &blob[NONCE_LEN..])
                .map_err(|_| ApiError::Internal(anyhow::anyhow!("decryption failed")))?,
        );

        String::from_utf8(plaintext.to_vec())
            .map_err(|_| ApiError::Internal(anyhow::anyhow!("decrypted content is not valid UTF-8")))
    }
}
```

## 5.2 `crates/hygienic-api/src/phone.rs`

```rust
use crate::error::ApiError;

/// Normalises Ugandan numbers to E.164. Accepts 0700000000, 256700000000,
/// +256700000000 and spaced variants.
pub fn normalise_ug(input: &str) -> Result<String, ApiError> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();

    let national = if let Some(rest) = digits.strip_prefix("256") {
        rest.to_string()
    } else if let Some(rest) = digits.strip_prefix('0') {
        rest.to_string()
    } else {
        digits.clone()
    };

    if national.len() != 9 {
        return Err(ApiError::Validation(
            "Enter a valid Ugandan phone number, for example 0700 000 000".to_string(),
        ));
    }

    if !national.starts_with('7') && !national.starts_with('3') && !national.starts_with('4') {
        return Err(ApiError::Validation(
            "Enter a valid Ugandan mobile number".to_string(),
        ));
    }

    Ok(format!("+256{national}"))
}

/// Best-effort network detection for mobile money routing.
pub fn network_for(e164: &str) -> Option<&'static str> {
    let national = e164.strip_prefix("+256")?;
    let prefix = &national[..2.min(national.len())];
    match prefix {
        "77" | "78" | "76" | "39" => Some("mtn"),
        "70" | "75" | "74" => Some("airtel"),
        _ => None,
    }
}
```

# 6. Replaced extractors

## 6.1 `crates/hygienic-api/src/http/extract.rs` (full replacement)

```rust
use axum::{
    async_trait,
    extract::{FromRequestParts, State},
    http::{header, request::Parts},
};
use uuid::Uuid;

use crate::{
    app::AppState,
    auth::{
        agent::authenticate_agent,
        context::{Actor, RequestContext},
        jwt::verify_supabase_jwt,
    },
    error::ApiError,
};

/// Any signed-in Supabase user.
pub struct Authenticated(pub RequestContext);

#[async_trait]
impl FromRequestParts<AppState> for Authenticated {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        State(state): &State<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer(parts)?;

        if token.starts_with("hyg_agent_") {
            return Err(ApiError::Forbidden);
        }

        let claims = verify_supabase_jwt(&token, &state.settings.auth)?;

        Ok(Self(RequestContext {
            request_id: request_id_from_headers(parts),
            actor: Actor::User {
                user_id: claims.sub,
                role: None,
                vendor_id: None,
                specialist_id: None,
            },
        }))
    }
}

pub struct OptionalAuth(pub Option<RequestContext>);

#[async_trait]
impl FromRequestParts<AppState> for OptionalAuth {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &State<AppState>,
    ) -> Result<Self, Self::Rejection> {
        match parts.headers.get(header::AUTHORIZATION) {
            Some(_) => Authenticated::from_request_parts(parts, state)
                .await
                .map(|a| OptionalAuth(Some(a.0))),
            None => Ok(OptionalAuth(None)),
        }
    }
}

/// An AI agent acting for its owner. The token is a Hygienic-issued secret,
/// never a Supabase JWT.
pub struct AgentAuthenticated {
    pub ctx: RequestContext,
    pub scopes: Vec<String>,
    pub per_order_limit_ugx: i64,
    pub requires_confirmation: bool,
    pub allowed_payment_methods: Vec<String>,
}

#[async_trait]
impl FromRequestParts<AppState> for AgentAuthenticated {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        State(state): &State<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let token = bearer(parts)?;

        if !token.starts_with("hyg_agent_") {
            return Err(ApiError::Unauthorized);
        }

        let request_id = request_id_from_headers(parts);
        let agent = authenticate_agent(&state.pool, &token, request_id).await?;

        Ok(agent)
    }
}

/// Signed-in user who must be an active member of a vendor team.
pub struct VendorActor {
    pub ctx: RequestContext,
    pub vendor_id: Uuid,
}

/// Signed-in user who must own an approved or pending specialist profile.
pub struct SpecialistActor {
    pub ctx: RequestContext,
    pub specialist_id: Uuid,
}

/// Signed-in user with an administrative role.
pub struct AdminActor {
    pub ctx: RequestContext,
    pub role: String,
}

pub struct IdempotencyKey(pub Option<String>);

#[async_trait]
impl<S> FromRequestParts<S> for IdempotencyKey
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let key = parts
            .headers
            .get("idempotency-key")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(ToOwned::to_owned);

        if let Some(ref k) = key {
            if k.len() < 8 || k.len() > 128 {
                return Err(ApiError::Validation(
                    "Idempotency-Key must be between 8 and 128 characters".to_string(),
                ));
            }
            if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err(ApiError::Validation(
                    "Idempotency-Key may contain only letters, digits, hyphen and underscore"
                        .to_string(),
                ));
            }
        }

        Ok(Self(key))
    }
}

/// Optional vendor selection header for users who belong to several vendors.
pub struct VendorSelection(pub Option<Uuid>);

#[async_trait]
impl<S> FromRequestParts<S> for VendorSelection
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        let value = parts
            .headers
            .get("x-hygienic-vendor-id")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|v| !v.is_empty());

        match value {
            None => Ok(Self(None)),
            Some(raw) => Uuid::parse_str(raw)
                .map(|id| Self(Some(id)))
                .map_err(|_| ApiError::Validation("X-Hygienic-Vendor-Id must be a UUID".to_string())),
        }
    }
}

fn bearer(parts: &Parts) -> Result<String, ApiError> {
    parts
        .headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or(ApiError::Unauthorized)
}

fn request_id_from_headers(parts: &Parts) -> Uuid {
    parts
        .headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4)
}
```

## 6.2 Role resolution helpers

Add to `crates/hygienic-api/src/db/rls.rs` (append, keep existing functions):

```rust
use crate::http::extract::{AdminActor, SpecialistActor, VendorActor};

/// Resolves and verifies the caller's vendor membership. The selected vendor
/// must be one the user actually belongs to.
pub async fn resolve_vendor_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    selected: Option<Uuid>,
) -> Result<VendorActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = match selected {
        Some(vendor_id) => sqlx::query!(
            r#"
            SELECT vm.vendor_id, p.role
            FROM app.vendor_members vm
            JOIN app.profiles p ON p.id = vm.user_id
            WHERE vm.user_id = $1 AND vm.vendor_id = $2 AND p.status = 'active'
            "#,
            user_id,
            vendor_id
        )
        .fetch_optional(&mut **tx)
        .await?,
        None => sqlx::query!(
            r#"
            SELECT vm.vendor_id, p.role
            FROM app.vendor_members vm
            JOIN app.profiles p ON p.id = vm.user_id
            WHERE vm.user_id = $1 AND p.status = 'active'
            ORDER BY vm.created_at
            LIMIT 1
            "#,
            user_id
        )
        .fetch_optional(&mut **tx)
        .await?,
    }
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role),
            vendor_id: Some(row.vendor_id),
            specialist_id: None,
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(VendorActor {
        ctx,
        vendor_id: row.vendor_id,
    })
}

pub async fn resolve_specialist_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<SpecialistActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = sqlx::query!(
        r#"
        SELECT s.id AS specialist_id, p.role
        FROM app.specialists s
        JOIN app.profiles p ON p.id = s.user_id
        WHERE s.user_id = $1 AND s.deleted_at IS NULL AND p.status = 'active'
        "#,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role),
            vendor_id: None,
            specialist_id: Some(row.specialist_id),
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(SpecialistActor {
        ctx,
        specialist_id: row.specialist_id,
    })
}

pub async fn resolve_admin_actor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<AdminActor, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let row = sqlx::query!(
        r#"
        SELECT role FROM app.profiles
        WHERE id = $1 AND status = 'active'
          AND role IN ('ops_admin','finance_admin','super_admin')
        "#,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let ctx = RequestContext {
        request_id: ctx.request_id,
        actor: Actor::User {
            user_id,
            role: Some(row.role.clone()),
            vendor_id: None,
            specialist_id: None,
        },
    };

    set_request_context(tx, &ctx).await?;

    Ok(AdminActor {
        ctx,
        role: row.role,
    })
}
```

# 7. Agent authentication

## 7.1 `crates/hygienic-api/src/auth/agent.rs`

```rust
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::context::{Actor, RequestContext},
    error::ApiError,
    http::extract::AgentAuthenticated,
};

pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// Resolves an agent bearer token. This is the only place the API uses a
/// system-scoped transaction, and it reads nothing except app.agents.
pub async fn authenticate_agent(
    pool: &PgPool,
    token: &str,
    request_id: Uuid,
) -> Result<AgentAuthenticated, ApiError> {
    let token_hash = hash_token(token);
    let mut tx = pool.begin().await?;

    sqlx::query("SELECT set_config('app.role', 'system', true)")
        .execute(&mut *tx)
        .await?;

    let row = sqlx::query!(
        r#"
        SELECT id,
               owner_user_id,
               scopes,
               per_order_limit_ugx,
               daily_limit_ugx,
               requires_confirmation,
               allowed_payment_methods,
               status,
               expires_at
        FROM app.agents
        WHERE token_hash = $1
        "#,
        token_hash
    )
    .fetch_optional(&mut *tx)
    .await?;

    let Some(agent) = row else {
        tx.rollback().await.ok();
        return Err(ApiError::Unauthorized);
    };

    if agent.status != "active" || agent.expires_at <= chrono::Utc::now() {
        tx.rollback().await.ok();
        return Err(ApiError::Unauthorized);
    }

    sqlx::query!(
        "UPDATE app.agents SET last_used_at = now() WHERE id = $1",
        agent.id
    )
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(AgentAuthenticated {
        ctx: RequestContext {
            request_id,
            actor: Actor::Agent {
                owner_user_id: agent.owner_user_id,
                agent_id: agent.id,
                role: "shopper".to_string(),
            },
        },
        scopes: agent.scopes,
        per_order_limit_ugx: agent.per_order_limit_ugx,
        requires_confirmation: agent.requires_confirmation,
        allowed_payment_methods: agent.allowed_payment_methods,
    })
}

impl AgentAuthenticated {
    pub fn require_scope(&self, scope: &str) -> Result<(), ApiError> {
        if self.scopes.iter().any(|s| s == scope) {
            Ok(())
        } else {
            Err(ApiError::Forbidden)
        }
    }
}
```

Update `crates/hygienic-api/src/auth/mod.rs`:

```rust
pub mod agent;
pub mod context;
pub mod jwt;
```

# 8. Vendor portal

## 8.1 `crates/hygienic-api/src/vendor/dto.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateVendorRequest {
    #[validate(length(min = 2, max = 100))]
    pub name: String,
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    #[validate(length(max = 140))]
    pub tagline: Option<String>,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    pub division: String,
    #[validate(length(min = 5, max = 300))]
    pub pickup_address: String,
    pub contact_phone: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateVendorRequest {
    #[validate(length(min = 2, max = 100))]
    pub name: Option<String>,
    #[validate(length(max = 140))]
    pub tagline: Option<String>,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    #[validate(length(min = 5, max = 300))]
    pub pickup_address: Option<String>,
    pub contact_phone: Option<String>,
    pub agent_visible: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct VendorDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub division: String,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub pickup_address: String,
    pub commission_bps: i32,
    pub agent_visible: bool,
}

#[derive(Debug, Serialize)]
pub struct VendorDashboardDto {
    pub vendor_id: Uuid,
    pub name: String,
    pub status: String,
    pub active_products: i64,
    pub orders_to_fulfil: i64,
    pub orders_in_transit: i64,
    pub low_stock_variants: i64,
    pub payable_balance_ugx: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertProductRequest {
    pub category_id: Uuid,
    #[validate(length(min = 2, max = 140))]
    pub name: String,
    #[validate(length(min = 3, max = 60))]
    pub slug: String,
    #[validate(length(max = 80))]
    pub brand: Option<String>,
    #[validate(length(max = 5000))]
    pub description: Option<String>,
    #[validate(length(max = 3000))]
    pub ingredients: Option<String>,
    #[validate(length(max = 2000))]
    pub usage_notes: Option<String>,
    #[serde(default)]
    pub attributes: serde_json::Value,
    #[serde(default = "default_true")]
    pub agent_visible: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertVariantRequest {
    #[validate(length(min = 1, max = 64))]
    pub sku: String,
    #[validate(length(min = 1, max = 80))]
    pub label: String,
    #[validate(range(min = 100, max = 50_000_000))]
    pub price_ugx: i64,
    pub compare_at_ugx: Option<i64>,
    #[validate(range(min = 0, max = 1_000_000))]
    pub stock_qty: i32,
    #[validate(range(min = 0, max = 10_000))]
    pub low_stock_threshold: i32,
    pub weight_grams: Option<i32>,
    pub barcode: Option<String>,
    pub expiry_date: Option<chrono::NaiveDate>,
    #[validate(length(max = 64))]
    pub batch_number: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterImageRequest {
    #[validate(length(min = 10, max = 400))]
    pub object_key: String,
    #[validate(length(min = 1, max = 200))]
    pub alt_text: String,
    #[validate(range(min = 1, max = 4000))]
    pub width_px: i32,
    #[validate(range(min = 1, max = 4000))]
    pub height_px: i32,
    #[validate(range(min = 1, max = 2_097_152))]
    pub bytes: i32,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PublishProductRequest {
    pub status: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AdjustStockRequest {
    #[validate(range(min = -100_000, max = 100_000))]
    pub delta: i32,
    pub reason: String,
    #[validate(length(max = 300))]
    pub note: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductAdminDto {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub status: String,
    pub category_id: Uuid,
    pub agent_visible: bool,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct VariantAdminDto {
    pub id: Uuid,
    pub sku: String,
    pub label: String,
    pub price_ugx: i64,
    pub stock_qty: i32,
    pub reserved_qty: i32,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct VendorOrderStatusRequest {
    pub status: String,
    pub expected_version: i32,
    #[validate(length(max = 300))]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct VendorOrderDto {
    pub id: Uuid,
    pub order_number: String,
    pub status: String,
    pub payment_method: String,
    pub total_ugx: i64,
    pub vendor_net_ugx: i64,
    pub placed_at: chrono::DateTime<chrono::Utc>,
    pub version: i32,
    pub discreet_packaging: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PayoutDestinationRequest {
    pub phone: String,
    pub network: String,
}
```

## 8.2 `crates/hygienic-api/src/vendor/repo.rs`

```rust
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    error::ApiError,
    phone,
    vendor::dto::*,
};

pub async fn create_vendor(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: CreateVendorRequest,
) -> Result<VendorDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let contact = phone::normalise_ug(&payload.contact_phone)?;
    let slug = payload.slug.to_lowercase();

    let existing = sqlx::query!(
        "SELECT 1 AS present FROM app.vendor_members WHERE user_id = $1 LIMIT 1",
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?;

    if existing.is_some() {
        return Err(ApiError::Conflict(
            "this account already belongs to a shop".to_string(),
        ));
    }

    let vendor = sqlx::query!(
        r#"
        INSERT INTO app.vendors
          (slug, name, tagline, description, owner_user_id, division,
           pickup_address, contact_phone_e164)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        RETURNING id, slug::text AS slug, name, status, division, tagline,
                  description, pickup_address, commission_bps, agent_visible
        "#,
        slug,
        payload.name,
        payload.tagline,
        payload.description,
        user_id,
        payload.division,
        payload.pickup_address,
        contact
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.constraint() == Some("vendors_slug_key") => {
            ApiError::Conflict("that shop address is already taken".to_string())
        }
        _ => ApiError::Database(e),
    })?;

    sqlx::query!(
        r#"
        INSERT INTO app.vendor_members (vendor_id, user_id, member_role)
        VALUES ($1, $2, 'owner')
        "#,
        vendor.id,
        user_id
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log
          (actor_user_id, actor_role, vendor_id, action, entity_type, entity_id, after, request_id)
        VALUES ($1, app.current_role_name(), $2, 'vendor.created', 'vendor', $2,
                jsonb_build_object('slug', $3::text), current_setting('app.request_id', true))
        "#,
        user_id,
        vendor.id,
        slug
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES ('vendor.registered', $1, jsonb_build_object('vendor_id', $1))
        "#,
        vendor.id
    )
    .execute(&mut **tx)
    .await?;

    Ok(VendorDto {
        id: vendor.id,
        slug: vendor.slug,
        name: vendor.name,
        status: vendor.status,
        division: vendor.division,
        tagline: vendor.tagline,
        description: vendor.description,
        pickup_address: vendor.pickup_address,
        commission_bps: vendor.commission_bps,
        agent_visible: vendor.agent_visible,
    })
}

pub async fn update_vendor(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    payload: UpdateVendorRequest,
) -> Result<VendorDto, ApiError> {
    let contact = match payload.contact_phone {
        Some(ref raw) => Some(phone::normalise_ug(raw)?),
        None => None,
    };

    let vendor = sqlx::query!(
        r#"
        UPDATE app.vendors
           SET name = COALESCE($2, name),
               tagline = COALESCE($3, tagline),
               description = COALESCE($4, description),
               pickup_address = COALESCE($5, pickup_address),
               contact_phone_e164 = COALESCE($6, contact_phone_e164),
               agent_visible = COALESCE($7, agent_visible)
         WHERE id = $1
         RETURNING id, slug::text AS slug, name, status, division, tagline,
                   description, pickup_address, commission_bps, agent_visible
        "#,
        vendor_id,
        payload.name,
        payload.tagline,
        payload.description,
        payload.pickup_address,
        contact,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(VendorDto {
        id: vendor.id,
        slug: vendor.slug,
        name: vendor.name,
        status: vendor.status,
        division: vendor.division,
        tagline: vendor.tagline,
        description: vendor.description,
        pickup_address: vendor.pickup_address,
        commission_bps: vendor.commission_bps,
        agent_visible: vendor.agent_visible,
    })
}

pub async fn dashboard(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
) -> Result<VendorDashboardDto, ApiError> {
    let row = sqlx::query_as!(
        VendorDashboardDto,
        r#"
        SELECT vendor_id AS "vendor_id!",
               name AS "name!",
               status AS "status!",
               active_products AS "active_products!",
               orders_to_fulfil AS "orders_to_fulfil!",
               orders_in_transit AS "orders_in_transit!",
               low_stock_variants AS "low_stock_variants!",
               payable_balance_ugx AS "payable_balance_ugx!"
        FROM app.vendor_dashboard
        WHERE vendor_id = $1
        "#,
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn create_product(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    payload: UpsertProductRequest,
) -> Result<ProductAdminDto, ApiError> {
    let slug = payload.slug.to_lowercase();

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        INSERT INTO app.products
          (vendor_id, category_id, slug, name, brand, description,
           ingredients, usage_notes, attributes, agent_visible, status)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,COALESCE($9,'{}'::jsonb),$10,'draft')
        RETURNING id, slug::text AS "slug!", name, status, category_id,
                  agent_visible, updated_at
        "#,
        vendor_id,
        payload.category_id,
        slug,
        payload.name,
        payload.brand,
        payload.description,
        payload.ingredients,
        payload.usage_notes,
        payload.attributes,
        payload.agent_visible
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.constraint() == Some("products_vendor_id_slug_key") => {
            ApiError::Conflict("you already have a product with that address".to_string())
        }
        _ => ApiError::Database(e),
    })?;

    Ok(row)
}

pub async fn update_product(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    payload: UpsertProductRequest,
) -> Result<ProductAdminDto, ApiError> {
    let slug = payload.slug.to_lowercase();

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        UPDATE app.products
           SET category_id = $3,
               slug = $4,
               name = $5,
               brand = $6,
               description = $7,
               ingredients = $8,
               usage_notes = $9,
               attributes = COALESCE($10,'{}'::jsonb),
               agent_visible = $11,
               status = CASE WHEN status = 'active' THEN 'pending_review' ELSE status END
         WHERE id = $2 AND vendor_id = $1 AND deleted_at IS NULL
         RETURNING id, slug::text AS "slug!", name, status, category_id,
                   agent_visible, updated_at
        "#,
        vendor_id,
        product_id,
        payload.category_id,
        slug,
        payload.name,
        payload.brand,
        payload.description,
        payload.ingredients,
        payload.usage_notes,
        payload.attributes,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn set_product_status(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    status: &str,
) -> Result<ProductAdminDto, ApiError> {
    let requested = match status {
        "draft" | "archived" => status,
        "pending_review" => "pending_review",
        "active" => "pending_review", // vendors request publication; admins approve
        other => {
            return Err(ApiError::Validation(format!(
                "status '{other}' cannot be set by a vendor"
            )))
        }
    };

    let has_variant = sqlx::query!(
        r#"
        SELECT 1 AS present FROM app.product_variants
        WHERE product_id = $1 AND is_active LIMIT 1
        "#,
        product_id
    )
    .fetch_optional(&mut **tx)
    .await?;

    if requested == "pending_review" && has_variant.is_none() {
        return Err(ApiError::Validation(
            "add at least one active size or pack before requesting publication".to_string(),
        ));
    }

    let row = sqlx::query_as!(
        ProductAdminDto,
        r#"
        UPDATE app.products
           SET status = $3
         WHERE id = $2 AND vendor_id = $1 AND deleted_at IS NULL
         RETURNING id, slug::text AS "slug!", name, status, category_id,
                   agent_visible, updated_at
        "#,
        vendor_id,
        product_id,
        requested
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(row)
}

pub async fn upsert_variant(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    variant_id: Option<Uuid>,
    payload: UpsertVariantRequest,
) -> Result<VariantAdminDto, ApiError> {
    if let Some(compare) = payload.compare_at_ugx {
        if compare <= payload.price_ugx {
            return Err(ApiError::Validation(
                "the compare-at price must be higher than the selling price".to_string(),
            ));
        }
    }

    let row = match variant_id {
        Some(id) => sqlx::query_as!(
            VariantAdminDto,
            r#"
            UPDATE app.product_variants
               SET sku = $4, label = $5, price_ugx = $6, compare_at_ugx = $7,
                   low_stock_threshold = $8, weight_grams = $9, barcode = $10,
                   expiry_date = $11, batch_number = $12, is_active = $13
             WHERE id = $3 AND product_id = $2 AND vendor_id = $1
             RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
            "#,
            vendor_id,
            product_id,
            id,
            payload.sku,
            payload.label,
            payload.price_ugx,
            payload.compare_at_ugx,
            payload.low_stock_threshold,
            payload.weight_grams,
            payload.barcode,
            payload.expiry_date,
            payload.batch_number,
            payload.is_active
        )
        .fetch_optional(&mut **tx)
        .await?
        .ok_or(ApiError::NotFound)?,

        None => sqlx::query_as!(
            VariantAdminDto,
            r#"
            INSERT INTO app.product_variants
              (product_id, vendor_id, sku, label, price_ugx, compare_at_ugx,
               stock_qty, low_stock_threshold, weight_grams, barcode,
               expiry_date, batch_number, is_active)
            VALUES ($2,$1,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)
            RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
            "#,
            vendor_id,
            product_id,
            payload.sku,
            payload.label,
            payload.price_ugx,
            payload.compare_at_ugx,
            payload.stock_qty,
            payload.low_stock_threshold,
            payload.weight_grams,
            payload.barcode,
            payload.expiry_date,
            payload.batch_number,
            payload.is_active
        )
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db)
                if db.constraint() == Some("product_variants_vendor_id_sku_key") =>
            {
                ApiError::Conflict("that SKU is already used in your shop".to_string())
            }
            _ => ApiError::Database(e),
        })?,
    };

    Ok(row)
}

pub async fn adjust_stock(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    vendor_id: Uuid,
    variant_id: Uuid,
    payload: AdjustStockRequest,
) -> Result<VariantAdminDto, ApiError> {
    let reason = match payload.reason.as_str() {
        "restock" | "adjustment" | "damage" | "return" | "expired" => payload.reason.clone(),
        _ => {
            return Err(ApiError::Validation(
                "reason must be restock, adjustment, damage, return or expired".to_string(),
            ))
        }
    };

    if payload.delta == 0 {
        return Err(ApiError::Validation("delta cannot be zero".to_string()));
    }

    let row = sqlx::query_as!(
        VariantAdminDto,
        r#"
        UPDATE app.product_variants
           SET stock_qty = GREATEST(stock_qty + $3, reserved_qty)
         WHERE id = $2 AND vendor_id = $1
         RETURNING id, sku, label, price_ugx, stock_qty, reserved_qty, is_active
        "#,
        vendor_id,
        variant_id,
        payload.delta
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        INSERT INTO app.inventory_movements
          (variant_id, vendor_id, delta, reason, actor_user_id, note)
        VALUES ($1,$2,$3,$4,$5,$6)
        "#,
        variant_id,
        vendor_id,
        payload.delta,
        reason,
        ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    Ok(row)
}

pub async fn register_image(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    product_id: Uuid,
    payload: RegisterImageRequest,
) -> Result<(), ApiError> {
    let expected_prefix = format!("vendors/{vendor_id}/products/{product_id}/");

    if !payload.object_key.starts_with(&expected_prefix) {
        return Err(ApiError::Forbidden);
    }

    let count = sqlx::query!(
        "SELECT count(*) AS total FROM app.product_images WHERE product_id = $1",
        product_id
    )
    .fetch_one(&mut **tx)
    .await?
    .total
    .unwrap_or(0);

    if count >= 8 {
        return Err(ApiError::Validation(
            "a product can have at most 8 photos".to_string(),
        ));
    }

    sqlx::query!(
        r#"
        INSERT INTO app.product_images
          (product_id, vendor_id, object_key, alt_text, width_px, height_px, bytes, sort_order)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        "#,
        product_id,
        vendor_id,
        payload.object_key,
        payload.alt_text,
        payload.width_px,
        payload.height_px,
        payload.bytes,
        payload.sort_order
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn request_payout_destination(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    vendor_id: Uuid,
    payload: PayoutDestinationRequest,
) -> Result<(), ApiError> {
    let new_phone = phone::normalise_ug(&payload.phone)?;
    let network = match payload.network.as_str() {
        "mtn" | "airtel" => payload.network.clone(),
        _ => return Err(ApiError::Validation("network must be mtn or airtel".to_string())),
    };

    let current = sqlx::query!(
        "SELECT payout_phone_e164 FROM app.vendors WHERE id = $1",
        vendor_id
    )
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.payout_destination_changes
          (vendor_id, old_phone_e164, new_phone_e164, new_network, requested_by)
        VALUES ($1,$2,$3,$4,$5)
        "#,
        vendor_id,
        current.payout_phone_e164,
        new_phone,
        network,
        ctx.user_id().ok_or(ApiError::Unauthorized)?
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES ('payout.destination_change_requested', $1,
                jsonb_build_object('vendor_id', $1))
        "#,
        vendor_id
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}
```

## 8.3 `crates/hygienic-api/src/vendor/orders.rs`

```rust
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    error::ApiError,
    vendor::dto::{VendorOrderDto, VendorOrderStatusRequest},
};

pub async fn list_orders(
    tx: &mut Transaction<'_, Postgres>,
    vendor_id: Uuid,
    status: Option<String>,
    limit: i64,
    offset: i64,
) -> Result<Vec<VendorOrderDto>, ApiError> {
    let rows = sqlx::query_as!(
        VendorOrderDto,
        r#"
        SELECT id, order_number, status, payment_method, total_ugx,
               vendor_net_ugx, placed_at, version, discreet_packaging
        FROM app.orders
        WHERE vendor_id = $1
          AND ($2::text IS NULL OR status = $2)
        ORDER BY placed_at DESC
        LIMIT $3 OFFSET $4
        "#,
        vendor_id,
        status,
        limit,
        offset
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn set_status(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    vendor_id: Uuid,
    order_id: Uuid,
    payload: VendorOrderStatusRequest,
) -> Result<VendorOrderDto, ApiError> {
    let allowed = ["packing", "out_for_delivery", "cancelled"];
    if !allowed.contains(&payload.status.as_str()) {
        return Err(ApiError::Validation(
            "a shop can only move an order to packing, out_for_delivery or cancelled".to_string(),
        ));
    }

    let before = sqlx::query!(
        r#"
        SELECT status, version FROM app.orders
        WHERE id = $1 AND vendor_id = $2
        FOR UPDATE
        "#,
        order_id,
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if before.version != payload.expected_version {
        return Err(ApiError::Conflict(
            "this order changed while you were viewing it. Refresh and try again.".to_string(),
        ));
    }

    let updated = sqlx::query_as!(
        VendorOrderDto,
        r#"
        UPDATE app.orders
           SET status = $3,
               cancel_reason = COALESCE($4, cancel_reason)
         WHERE id = $1 AND vendor_id = $2 AND version = $5
         RETURNING id, order_number, status, payment_method, total_ugx,
                   vendor_net_ugx, placed_at, version, discreet_packaging
        "#,
        order_id,
        vendor_id,
        payload.status,
        payload.reason,
        payload.expected_version
    )
    .fetch_optional(&mut **tx)
    .await
    .map_err(map_transition_error)?
    .ok_or(ApiError::Conflict("order was modified concurrently".to_string()))?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log
          (actor_user_id, actor_role, vendor_id, action, entity_type, entity_id,
           before, after, request_id)
        VALUES ($1, app.current_role_name(), $2, 'order.status_changed', 'order', $3,
                jsonb_build_object('status', $4::text),
                jsonb_build_object('status', $5::text),
                current_setting('app.request_id', true))
        "#,
        ctx.user_id(),
        vendor_id,
        order_id,
        before.status,
        payload.status
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES ('order.status_changed', $1,
                jsonb_build_object('order_id', $1, 'status', $2::text))
        "#,
        order_id,
        payload.status
    )
    .execute(&mut **tx)
    .await?;

    Ok(updated)
}

fn map_transition_error(e: sqlx::Error) -> ApiError {
    match &e {
        sqlx::Error::Database(db) => match db.code().as_deref() {
            Some("23514") => ApiError::Validation(
                "that status change is not allowed for this order".to_string(),
            ),
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(e),
        },
        _ => ApiError::Database(e),
    }
}
```

## 8.4 `crates/hygienic-api/src/vendor/mod.rs`

```rust
use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    db::rls::{enrich_user_context, resolve_vendor_actor},
    error::ApiError,
    http::{
        extract::{Authenticated, VendorSelection},
        response::ApiOk,
    },
    pagination::PageQuery,
    vendor::{dto::*, orders as vendor_orders, repo},
};

pub mod dto;
pub mod orders;
pub mod repo;

#[derive(Debug, Deserialize)]
pub struct OrderFilter {
    pub status: Option<String>,
    #[serde(flatten)]
    pub page: PageQuery,
}

macro_rules! vendor_tx {
    ($state:expr, $ctx:expr, $sel:expr) => {{
        let mut tx = $state.pool.begin().await?;
        let ctx = enrich_user_context(&mut tx, &$ctx).await?;
        let actor = resolve_vendor_actor(&mut tx, &ctx, $sel).await?;
        (tx, actor)
    }};
}

pub async fn register_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateVendorRequest>,
) -> Result<Json<ApiOk<VendorDto>>, ApiError> {
    payload.validate()?;

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    crate::db::rls::set_request_context(&mut tx, &ctx).await?;

    let vendor = repo::create_vendor(&mut tx, &ctx, payload).await?;
    tx.commit().await?;

    Ok(Json(ApiOk::new(vendor)))
}

pub async fn my_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
) -> Result<Json<ApiOk<VendorDashboardDto>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let dashboard = repo::dashboard(&mut tx, actor.vendor_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(dashboard)))
}

pub async fn update_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<UpdateVendorRequest>,
) -> Result<Json<ApiOk<VendorDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let vendor = repo::update_vendor(&mut tx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(vendor)))
}

pub async fn create_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<UpsertProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product = repo::create_product(&mut tx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn update_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<UpsertProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product = repo::update_product(&mut tx, actor.vendor_id, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn set_product_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<PublishProductRequest>,
) -> Result<Json<ApiOk<ProductAdminDto>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let product = repo::set_product_status(&mut tx, actor.vendor_id, product_id, &payload.status).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(product)))
}

pub async fn create_variant(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<UpsertVariantRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant = repo::upsert_variant(&mut tx, actor.vendor_id, product_id, None, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn update_variant(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path((product_id, variant_id)): Path<(Uuid, Uuid)>,
    Json(payload): Json<UpsertVariantRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant =
        repo::upsert_variant(&mut tx, actor.vendor_id, product_id, Some(variant_id), payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn adjust_stock(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(variant_id): Path<Uuid>,
    Json(payload): Json<AdjustStockRequest>,
) -> Result<Json<ApiOk<VariantAdminDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let variant = repo::adjust_stock(&mut tx, &actor.ctx, actor.vendor_id, variant_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(variant)))
}

pub async fn register_image(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<RegisterImageRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    repo::register_image(&mut tx, actor.vendor_id, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "registered": true }))))
}

pub async fn list_orders(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Query(filter): Query<OrderFilter>,
) -> Result<Json<ApiOk<Vec<VendorOrderDto>>>, ApiError> {
    let page = filter.page.normalised();
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let orders =
        vendor_orders::list_orders(&mut tx, actor.vendor_id, filter.status, page.limit, page.offset)
            .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(orders)))
}

pub async fn set_order_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Path(order_id): Path<Uuid>,
    Json(payload): Json<VendorOrderStatusRequest>,
) -> Result<Json<ApiOk<VendorOrderDto>>, ApiError> {
    payload.validate()?;
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    let order =
        vendor_orders::set_status(&mut tx, &actor.ctx, actor.vendor_id, order_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(order)))
}

pub async fn request_payout_destination(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    VendorSelection(selected): VendorSelection,
    Json(payload): Json<PayoutDestinationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let (mut tx, actor) = vendor_tx!(state, ctx, selected);
    repo::request_payout_destination(&mut tx, &actor.ctx, actor.vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({
        "status": "pending_approval",
        "message": "An administrator must approve this change before the next payout."
    }))))
}
```

# 9. Specialist module

## 9.1 `crates/hygienic-api/src/specialists/dto.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ApplyAsSpecialistRequest {
    #[validate(length(min = 2, max = 100))]
    pub display_name: String,
    #[validate(length(min = 3, max = 50))]
    pub slug: String,
    pub specialist_type: String,
    #[validate(length(max = 160))]
    pub headline: Option<String>,
    #[validate(length(max = 3000))]
    pub bio: Option<String>,
    pub languages: Vec<String>,
    pub consult_modes: Vec<String>,
    pub register_name: Option<String>,
    pub register_number: Option<String>,
    pub register_expires_on: Option<chrono::NaiveDate>,
    pub licence_doc_key: Option<String>,
    pub id_doc_key: Option<String>,
    pub indemnity_doc_key: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateSpecialistRequest {
    #[validate(length(min = 2, max = 100))]
    pub display_name: Option<String>,
    #[validate(length(max = 160))]
    pub headline: Option<String>,
    #[validate(length(max = 3000))]
    pub bio: Option<String>,
    pub languages: Option<Vec<String>>,
    pub consult_modes: Option<Vec<String>>,
    #[validate(length(max = 300))]
    pub in_person_address: Option<String>,
    pub agent_visible: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct SpecialistDto {
    pub id: Uuid,
    pub slug: String,
    pub display_name: String,
    pub specialist_type: String,
    pub scope_flag: String,
    pub status: String,
    pub headline: Option<String>,
    pub bio: Option<String>,
    pub languages: Vec<String>,
    pub commission_bps: i32,
}

#[derive(Debug, Serialize)]
pub struct SpecialistDashboardDto {
    pub specialist_id: Uuid,
    pub display_name: String,
    pub status: String,
    pub upcoming_bookings: i64,
    pub active_consultations: i64,
    pub completed_consultations: i64,
    pub average_rating: f64,
    pub payable_balance_ugx: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpsertServiceRequest {
    #[validate(length(min = 2, max = 120))]
    pub title: String,
    pub mode: String,
    #[validate(range(min = 10, max = 120))]
    pub duration_min: i32,
    #[validate(range(min = 0, max = 50_000_000))]
    pub price_ugx: i64,
    #[serde(default)]
    pub is_free: bool,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct ServiceDto {
    pub id: Uuid,
    pub title: String,
    pub mode: String,
    pub duration_min: i32,
    pub price_ugx: i64,
    pub is_free: bool,
    pub description: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AvailabilityRuleRequest {
    #[validate(range(min = 0, max = 6))]
    pub weekday: i16,
    #[validate(range(min = 0, max = 1439))]
    pub start_minute: i16,
    #[validate(range(min = 1, max = 1440))]
    pub end_minute: i16,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AvailabilityExceptionRequest {
    pub on_date: chrono::NaiveDate,
    pub is_available: bool,
    pub start_minute: Option<i16>,
    pub end_minute: Option<i16>,
    #[validate(length(max = 200))]
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AvailabilityRuleDto {
    pub id: Uuid,
    pub weekday: i16,
    pub start_minute: i16,
    pub end_minute: i16,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CompleteConsultRequest {
    #[validate(length(min = 10, max = 5000))]
    pub summary: String,
    #[validate(length(max = 5000))]
    pub self_care_plan: Option<String>,
    #[validate(length(max = 300))]
    pub referral_note: Option<String>,
    #[serde(default)]
    pub escalated: bool,
    #[serde(default)]
    pub product_suggestions: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct SpecialistBookingDto {
    pub id: Uuid,
    pub booking_number: String,
    pub status: String,
    pub mode: String,
    pub scheduled_start: Option<chrono::DateTime<chrono::Utc>>,
    pub scheduled_end: Option<chrono::DateTime<chrono::Utc>>,
    pub price_ugx: i64,
    pub specialist_net_ugx: i64,
    pub sensitivity: String,
    pub version: i32,
}
```

## 9.2 `crates/hygienic-api/src/specialists/repo.rs`

```rust
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    crypto::ContentCipher,
    error::ApiError,
    specialists::dto::*,
};

pub async fn apply(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: ApplyAsSpecialistRequest,
) -> Result<SpecialistDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let slug = payload.slug.to_lowercase();

    let scope_flag = scope_flag = match payload.specialist_type.as_str() {
        "dentist" | "dental_hygienist" | "gynaecologist" | "midwife" | "nurse"
        | "dermatologist" | "optometrist" | "audiologist" | "ent_nurse"
        | "pharmacist" | "nutritionist" | "physiotherapist"
        | "occupational_therapist" => "clinical",
        "trichologist" | "continence_advisor" => "clinical_adjacent",
        "menstrual_health_educator" | "sexual_health_educator" => "educator",
        "wellbeing_counsellor" => "counsellor",
        "hygiene_advisor" => "advisor",
        _ => {
            return Err(ApiError::Validation(
                "unsupported specialist type".to_string(),
            ))
        }
    };

    let modes: Vec<String> = payload
        .consult_modes
        .iter()
        .filter(|mode| matches!(mode.as_str(), "chat" | "voice" | "video" | "in_person"))
        .cloned()
        .collect();

    if modes.is_empty() {
        return Err(ApiError::Validation(
            "select at least one supported consultation mode".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        INSERT INTO app.specialists (
          user_id, slug, display_name, specialist_type, scope_flag,
          headline, bio, languages, consult_modes, register_name,
          register_number, register_expires_on, licence_doc_key,
          id_doc_key, indemnity_doc_key
        )
        VALUES (
          $1,$2,$3,$4,$5,$6,$7,$8,
          $9::text[]::app.consult_mode[],$10,$11,$12,$13,$14,$15
        )
        RETURNING id, slug::text AS slug, display_name, specialist_type,
                  scope_flag, status::text AS status, headline, bio,
                  languages, commission_bps
        "#,
        user_id,
        slug,
        payload.display_name,
        payload.specialist_type,
        scope_flag,
        payload.headline,
        payload.bio,
        &payload.languages,
        &modes,
        payload.register_name,
        payload.register_number,
        payload.register_expires_on,
        payload.licence_doc_key,
        payload.id_doc_key,
        payload.indemnity_doc_key
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("specialists_user_id_key") =>
        {
            ApiError::Conflict("this account already has a specialist application".to_string())
        }
        sqlx::Error::Database(database)
            if database.constraint() == Some("specialists_slug_key") =>
        {
            ApiError::Conflict("that specialist address is already taken".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'specialist.applied',
          'specialist', $2,
          jsonb_build_object('specialist_type', $3::text),
          current_setting('app.request_id', true)
        )
        "#,
        user_id,
        row.id,
        payload.specialist_type
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'specialist.applied', $1,
          jsonb_build_object('specialist_id', $1)
        )
        "#,
        row.id
    )
    .execute(&mut **tx)
    .await?;

    Ok(SpecialistDto {
        id: row.id,
        slug: row.slug,
        display_name: row.display_name,
        specialist_type: row.specialist_type,
        scope_flag: row.scope_flag,
        status: row.status,
        headline: row.headline,
        bio: row.bio,
        languages: row.languages,
        commission_bps: row.commission_bps,
    })
}

pub async fn update_profile(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    payload: UpdateSpecialistRequest,
) -> Result<SpecialistDto, ApiError> {
    let modes = payload.consult_modes.map(|values| {
        values
            .into_iter()
            .filter(|mode| matches!(mode.as_str(), "chat" | "voice" | "video" | "in_person"))
            .collect::<Vec<_>>()
    });

    if modes.as_ref().is_some_and(Vec::is_empty) {
        return Err(ApiError::Validation(
            "select at least one supported consultation mode".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        UPDATE app.specialists
           SET display_name = COALESCE($2, display_name),
               headline = COALESCE($3, headline),
               bio = COALESCE($4, bio),
               languages = COALESCE($5, languages),
               consult_modes = COALESCE($6::text[]::app.consult_mode[], consult_modes),
               in_person_address = COALESCE($7, in_person_address),
               agent_visible = COALESCE($8, agent_visible)
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id, slug::text AS slug, display_name, specialist_type,
                   scope_flag, status::text AS status, headline, bio,
                   languages, commission_bps
        "#,
        specialist_id,
        payload.display_name,
        payload.headline,
        payload.bio,
        payload.languages.as_deref(),
        modes.as_deref(),
        payload.in_person_address,
        payload.agent_visible
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(SpecialistDto {
        id: row.id,
        slug: row.slug,
        display_name: row.display_name,
        specialist_type: row.specialist_type,
        scope_flag: row.scope_flag,
        status: row.status,
        headline: row.headline,
        bio: row.bio,
        languages: row.languages,
        commission_bps: row.commission_bps,
    })
}

pub async fn dashboard(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
) -> Result<SpecialistDashboardDto, ApiError> {
    let row = sqlx::query!(
        r#"
        SELECT specialist_id, display_name, status::text AS status,
               upcoming_bookings, active_consultations,
               completed_consultations, average_rating,
               payable_balance_ugx
        FROM app.specialist_dashboard
        WHERE specialist_id = $1
        "#,
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(SpecialistDashboardDto {
        specialist_id: row.specialist_id,
        display_name: row.display_name,
        status: row.status,
        upcoming_bookings: row.upcoming_bookings.unwrap_or(0),
        active_consultations: row.active_consultations.unwrap_or(0),
        completed_consultations: row.completed_consultations.unwrap_or(0),
        average_rating: row
            .average_rating
            .unwrap_or_default()
            .to_string()
            .parse()
            .unwrap_or(0.0),
        payable_balance_ugx: row.payable_balance_ugx.unwrap_or(0),
    })
}

pub async fn upsert_service(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    service_id: Option<Uuid>,
    payload: UpsertServiceRequest,
) -> Result<ServiceDto, ApiError> {
    if payload.is_free && payload.price_ugx != 0 {
        return Err(ApiError::Validation(
            "a free consultation must have a zero price".to_string(),
        ));
    }
    if !payload.is_free && payload.price_ugx < 1_000 {
        return Err(ApiError::Validation(
            "a paid consultation must cost at least UGX 1,000".to_string(),
        ));
    }
    if !matches!(payload.mode.as_str(), "chat" | "voice" | "video" | "in_person") {
        return Err(ApiError::Validation(
            "unsupported consultation mode".to_string(),
        ));
    }

    let row = match service_id {
        Some(id) => {
            sqlx::query!(
                r#"
                UPDATE app.consult_services
                   SET title = $3,
                       mode = $4::app.consult_mode,
                       duration_min = $5,
                       price_ugx = $6,
                       is_free = $7,
                       description = $8,
                       is_active = $9
                 WHERE id = $2 AND specialist_id = $1
                 RETURNING id, title, mode::text AS mode, duration_min,
                           price_ugx, is_free, description, is_active
                "#,
                specialist_id,
                id,
                payload.title,
                payload.mode,
                payload.duration_min,
                payload.price_ugx,
                payload.is_free,
                payload.description,
                payload.is_active
            )
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(ApiError::NotFound)?
        }
        None => {
            sqlx::query!(
                r#"
                INSERT INTO app.consult_services (
                  specialist_id, title, mode, duration_min, price_ugx,
                  is_free, description, is_active
                )
                VALUES ($1,$2,$3::app.consult_mode,$4,$5,$6,$7,$8)
                RETURNING id, title, mode::text AS mode, duration_min,
                          price_ugx, is_free, description, is_active
                "#,
                specialist_id,
                payload.title,
                payload.mode,
                payload.duration_min,
                payload.price_ugx,
                payload.is_free,
                payload.description,
                payload.is_active
            )
            .fetch_one(&mut **tx)
            .await?
        }
    };

    Ok(ServiceDto {
        id: row.id,
        title: row.title,
        mode: row.mode,
        duration_min: row.duration_min,
        price_ugx: row.price_ugx,
        is_free: row.is_free,
        description: row.description,
        is_active: row.is_active,
    })
}

pub async fn replace_availability(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    rules: Vec<AvailabilityRuleRequest>,
) -> Result<Vec<AvailabilityRuleDto>, ApiError> {
    for rule in &rules {
        if rule.end_minute <= rule.start_minute {
            return Err(ApiError::Validation(
                "availability end time must be after start time".to_string(),
            ));
        }
    }

    sqlx::query!(
        "DELETE FROM app.availability_rules WHERE specialist_id = $1",
        specialist_id
    )
    .execute(&mut **tx)
    .await?;

    for rule in rules {
        sqlx::query!(
            r#"
            INSERT INTO app.availability_rules (
              specialist_id, weekday, start_minute, end_minute
            )
            VALUES ($1,$2,$3,$4)
            "#,
            specialist_id,
            rule.weekday,
            rule.start_minute,
            rule.end_minute
        )
        .execute(&mut **tx)
        .await?;
    }

    let rows = sqlx::query_as!(
        AvailabilityRuleDto,
        r#"
        SELECT id, weekday, start_minute, end_minute
        FROM app.availability_rules
        WHERE specialist_id = $1
        ORDER BY weekday, start_minute
        "#,
        specialist_id
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn add_exception(
    tx: &mut Transaction<'_, Postgres>,
    specialist_id: Uuid,
    payload: AvailabilityExceptionRequest,
) -> Result<Uuid, ApiError> {
    if payload.start_minute.is_some() != payload.end_minute.is_some() {
        return Err(ApiError::Validation(
            "both start and end time are required for a partial-day exception".to_string(),
        ));
    }
    if payload
        .start_minute
        .zip(payload.end_minute)
        .is_some_and(|(start, end)| end <= start)
    {
        return Err(ApiError::Validation(
            "exception end time must be after start time".to_string(),
        ));
    }

    let row = sqlx::query!(
        r#"
        INSERT INTO app.availability_exceptions (
          specialist_id, on_date, is_available,
          start_minute, end_minute, reason
        )
        VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id
        "#,
        specialist_id,
        payload.on_date,
        payload.is_available,
        payload.start_minute,
        payload.end_minute,
        payload.reason
    )
    .fetch_one(&mut **tx)
    .await?;

    Ok(row.id)
}

pub async fn complete_consultation(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    specialist_id: Uuid,
    booking_id: Uuid,
    expected_version: i32,
    payload: CompleteConsultRequest,
) -> Result<(), ApiError> {
    let booking = sqlx::query!(
        r#"
        SELECT status::text AS status, version
        FROM app.bookings
        WHERE id = $1 AND specialist_id = $2
        FOR UPDATE
        "#,
        booking_id,
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if booking.status != "in_progress" {
        return Err(ApiError::Conflict(
            "only an active consultation can be completed".to_string(),
        ));
    }
    if booking.version != expected_version {
        return Err(ApiError::Conflict(
            "this consultation changed. Refresh and try again.".to_string(),
        ));
    }

    let (summary, version) = cipher.encrypt(&payload.summary)?;
    let self_care = payload
        .self_care_plan
        .as_deref()
        .map(|value| cipher.encrypt(value).map(|(blob, _)| blob))
        .transpose()?;

    sqlx::query!(
        r#"
        INSERT INTO app.consult_outcomes (
          booking_id, summary_cipher, self_care_plan_cipher,
          cipher_key_version, referral_note, escalated, product_suggestions
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7)
        ON CONFLICT (booking_id) DO UPDATE SET
          summary_cipher = EXCLUDED.summary_cipher,
          self_care_plan_cipher = EXCLUDED.self_care_plan_cipher,
          cipher_key_version = EXCLUDED.cipher_key_version,
          referral_note = EXCLUDED.referral_note,
          escalated = EXCLUDED.escalated,
          product_suggestions = EXCLUDED.product_suggestions
        "#,
        booking_id,
        summary,
        self_care,
        version,
        payload.referral_note,
        payload.escalated,
        &payload.product_suggestions
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        UPDATE app.bookings
           SET status = 'completed'
         WHERE id = $1 AND specialist_id = $2 AND version = $3
        "#,
        booking_id,
        specialist_id,
        expected_version
    )
    .execute(&mut **tx)
    .await
    .map_err(map_transition_error)?;

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'consult.completed',
          'booking', $3,
          jsonb_build_object('escalated', $4::boolean),
          current_setting('app.request_id', true)
        )
        "#,
        ctx.user_id(),
        specialist_id,
        booking_id,
        payload.escalated
    )
    .execute(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'consult.completed', $1,
          jsonb_build_object('booking_id', $1, 'specialist_id', $2)
        )
        "#,
        booking_id,
        specialist_id
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

fn map_transition_error(error: sqlx::Error) -> ApiError {
    match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23514") => ApiError::Validation(
                "that consultation status change is not allowed".to_string(),
            ),
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(error),
        },
        _ => ApiError::Database(error),
    }
}
```

## 9.3 `crates/hygienic-api/src/specialists/mod.rs`

```rust
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    db::rls::{
        enrich_user_context, resolve_specialist_actor, set_request_context,
    },
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
    specialists::{dto::*, repo},
};

pub mod dto;
pub mod repo;

pub async fn apply(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<ApplyAsSpecialistRequest>,
) -> Result<Json<ApiOk<SpecialistDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let specialist = repo::apply(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(specialist)))
}

pub async fn dashboard(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<SpecialistDashboardDto>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let dashboard = repo::dashboard(&mut tx, actor.specialist_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(dashboard)))
}

pub async fn update_profile(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<UpdateSpecialistRequest>,
) -> Result<Json<ApiOk<SpecialistDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let specialist =
        repo::update_profile(&mut tx, actor.specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(specialist)))
}

pub async fn create_service(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<UpsertServiceRequest>,
) -> Result<Json<ApiOk<ServiceDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let service =
        repo::upsert_service(&mut tx, actor.specialist_id, None, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(service)))
}

pub async fn update_service(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(service_id): Path<Uuid>,
    Json(payload): Json<UpsertServiceRequest>,
) -> Result<Json<ApiOk<ServiceDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let service = repo::upsert_service(
        &mut tx,
        actor.specialist_id,
        Some(service_id),
        payload,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(service)))
}

pub async fn replace_availability(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(rules): Json<Vec<AvailabilityRuleRequest>>,
) -> Result<Json<ApiOk<Vec<AvailabilityRuleDto>>>, ApiError> {
    for rule in &rules {
        rule.validate()?;
    }
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let rows =
        repo::replace_availability(&mut tx, actor.specialist_id, rules).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn add_exception(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<AvailabilityExceptionRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;
    let id = repo::add_exception(&mut tx, actor.specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "id": id }))))
}

pub async fn complete_consultation(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(input): Json<CompleteConsultEnvelope>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    input.outcome.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_specialist_actor(&mut tx, &ctx).await?;

    repo::complete_consultation(
        &mut tx,
        &state.cipher,
        &actor.ctx,
        actor.specialist_id,
        booking_id,
        input.expected_version,
        input.outcome,
    )
    .await?;

    tx.commit().await?;
    Ok(Json(ApiOk::new(
        serde_json::json!({ "status": "completed" }),
    )))
}

#[derive(Debug, serde::Deserialize)]
pub struct CompleteConsultEnvelope {
    pub expected_version: i32,
    #[serde(flatten)]
    pub outcome: CompleteConsultRequest,
}
```

# 10. Consultations

## 10.1 `crates/hygienic-api/src/consultations/dto.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize)]
pub struct SpecialistSearch {
    pub specialist_type: Option<String>,
    pub mode: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: i64,
}

fn default_limit() -> i64 {
    20
}

#[derive(Debug, Serialize)]
pub struct PublicSpecialistDto {
    pub id: Uuid,
    pub slug: String,
    pub display_name: String,
    pub specialist_type: String,
    pub scope_flag: String,
    pub headline: Option<String>,
    pub languages: Vec<String>,
    pub average_rating: f64,
}

#[derive(Debug, Deserialize)]
pub struct SlotQuery {
    pub service_id: Uuid,
    pub from: chrono::NaiveDate,
    pub to: chrono::NaiveDate,
}

#[derive(Debug, Serialize)]
pub struct SlotDto {
    pub slot_start: chrono::DateTime<chrono::Utc>,
    pub slot_end: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct CreateBookingRequest {
    pub specialist_id: Uuid,
    pub service_id: Uuid,
    pub category_id: Option<Uuid>,
    pub scheduled_start: chrono::DateTime<chrono::Utc>,
    pub payment_method: String,
    #[validate(length(min = 5, max = 3000))]
    pub reason: String,
    #[serde(default)]
    pub age_confirmed: bool,
    pub guardian_user_id: Option<Uuid>,
    pub payer_phone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BookingCreatedDto {
    pub booking_id: Uuid,
    pub booking_number: String,
    pub status: String,
    pub scheduled_start: chrono::DateTime<chrono::Utc>,
    pub scheduled_end: chrono::DateTime<chrono::Utc>,
    pub price_ugx: i64,
    pub payment_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SendMessageRequest {
    #[validate(length(min = 1, max = 5000))]
    pub body: String,
    #[validate(length(max = 400))]
    pub attachment_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MessageDto {
    pub id: Uuid,
    pub sender_role: String,
    pub body: String,
    pub attachment_key: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub read_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Serialize)]
pub struct BookingDto {
    pub id: Uuid,
    pub booking_number: String,
    pub specialist_id: Uuid,
    pub specialist_name: String,
    pub service_title: String,
    pub mode: String,
    pub status: String,
    pub scheduled_start: Option<chrono::DateTime<chrono::Utc>>,
    pub scheduled_end: Option<chrono::DateTime<chrono::Utc>>,
    pub price_ugx: i64,
    pub version: i32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct BookingStatusRequest {
    pub status: String,
    pub expected_version: i32,
    #[validate(length(max = 300))]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ConsultReviewRequest {
    #[validate(range(min = 1, max = 5))]
    pub rating: i16,
    #[validate(length(max = 1000))]
    pub body: Option<String>,
}
```

## 10.2 `crates/hygienic-api/src/consultations/service.rs`

```rust
use chrono::Duration;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    auth::context::RequestContext,
    consultations::dto::*,
    crypto::ContentCipher,
    error::ApiError,
    ids,
    phone,
};

pub async fn search_specialists(
    pool: &sqlx::PgPool,
    query: SpecialistSearch,
) -> Result<Vec<PublicSpecialistDto>, ApiError> {
    let limit = query.limit.clamp(1, 50);
    let offset = query.offset.max(0);

    let rows = sqlx::query!(
        r#"
        SELECT s.id, s.slug::text AS slug, s.display_name,
               s.specialist_type, s.scope_flag, s.headline, s.languages,
               COALESCE(AVG(r.rating) FILTER (WHERE r.status = 'published'), 0)::numeric(3,2)
                 AS average_rating
        FROM app.specialists s
        LEFT JOIN app.consult_reviews r ON r.specialist_id = s.id
        WHERE s.status = 'approved'
          AND s.deleted_at IS NULL
          AND ($1::text IS NULL OR s.specialist_type = $1)
          AND ($2::text IS NULL OR $2::app.consult_mode = ANY(s.consult_modes))
        GROUP BY s.id
        ORDER BY average_rating DESC, s.display_name
        LIMIT $3 OFFSET $4
        "#,
        query.specialist_type,
        query.mode,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| PublicSpecialistDto {
            id: row.id,
            slug: row.slug,
            display_name: row.display_name,
            specialist_type: row.specialist_type,
            scope_flag: row.scope_flag,
            headline: row.headline,
            languages: row.languages,
            average_rating: row
                .average_rating
                .unwrap_or_default()
                .to_string()
                .parse()
                .unwrap_or(0.0),
        })
        .collect())
}

pub async fn slots(
    pool: &sqlx::PgPool,
    specialist_id: Uuid,
    query: SlotQuery,
) -> Result<Vec<SlotDto>, ApiError> {
    if query.to < query.from || query.to - query.from > chrono::Duration::days(30) {
        return Err(ApiError::Validation(
            "slot range must be between 1 and 30 days".to_string(),
        ));
    }

    let rows = sqlx::query_as!(
        SlotDto,
        r#"
        SELECT slot_start, slot_end
        FROM app.available_slots($1,$2,$3,$4)
        "#,
        specialist_id,
        query.service_id,
        query.from,
        query.to
    )
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn create_booking(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    payload: CreateBookingRequest,
) -> Result<BookingCreatedDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let service = sqlx::query!(
        r#"
        SELECT cs.id, cs.mode::text AS mode, cs.duration_min, cs.price_ugx,
               cs.is_free, s.commission_bps, s.status::text AS specialist_status
        FROM app.consult_services cs
        JOIN app.specialists s ON s.id = cs.specialist_id
        WHERE cs.id = $1 AND cs.specialist_id = $2 AND cs.is_active
        "#,
        payload.service_id,
        payload.specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if service.specialist_status != "approved" {
        return Err(ApiError::Conflict(
            "this specialist is not accepting bookings".to_string(),
        ));
    }

    let slot_end = payload.scheduled_start + Duration::minutes(i64::from(service.duration_min));

    let slot_exists = sqlx::query!(
        r#"
        SELECT 1 AS present
        FROM app.available_slots(
          $1, $2, $3::timestamptz::date, $3::timestamptz::date
        )
        WHERE slot_start = $3 AND slot_end = $4
        LIMIT 1
        "#,
        payload.specialist_id,
        payload.service_id,
        payload.scheduled_start,
        slot_end
    )
    .fetch_optional(&mut **tx)
    .await?;

    if slot_exists.is_none() {
        return Err(ApiError::Conflict(
            "that appointment time is no longer available".to_string(),
        ));
    }

    let category = match payload.category_id {
        Some(category_id) => {
            sqlx::query!(
                r#"
                SELECT sensitivity::text AS sensitivity, age_scope::text AS age_scope
                FROM app.categories
                WHERE id = $1 AND allows_consultation AND is_active
                "#,
                category_id
            )
            .fetch_optional(&mut **tx)
            .await?
        }
        None => None,
    };

    if category
        .as_ref()
        .is_some_and(|row| row.age_scope == "adult_only" && !payload.age_confirmed)
    {
        return Err(ApiError::Validation(
            "confirm that the client is at least 18 for this consultation".to_string(),
        ));
    }

    let sensitivity = category
        .as_ref()
        .map(|row| row.sensitivity.as_str())
        .unwrap_or("standard");

    let payment_method = if service.is_free {
        "free".to_string()
    } else {
        match payload.payment_method.as_str() {
            "mtn_momo" | "airtel_money" => payload.payment_method.clone(),
            _ => {
                return Err(ApiError::Validation(
                    "paid consultations require MTN MoMo or Airtel Money".to_string(),
                ))
            }
        }
    };

    let commission =
        (service.price_ugx * i64::from(service.commission_bps)) / 10_000;
    let specialist_net = service.price_ugx - commission;
    let status = if service.is_free {
        "confirmed"
    } else {
        "pending_payment"
    };

    let (reason_cipher, key_version) = cipher.encrypt(&payload.reason)?;
    let booking_id = Uuid::new_v4();
    let mut booking_number = ids::public_booking_number();

    loop {
        let result = sqlx::query!(
            r#"
            INSERT INTO app.bookings (
              id, booking_number, client_user_id, specialist_id, service_id,
              mode, status, category_id, sensitivity, scheduled_start,
              scheduled_end, price_ugx, commission_ugx, specialist_net_ugx,
              payment_method, client_reason_cipher, cipher_key_version,
              age_confirmed, guardian_user_id, confirmed_at
            )
            VALUES (
              $1,$2,$3,$4,$5,$6::app.consult_mode,$7::app.booking_status,
              $8,$9::app.sensitivity,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,
              CASE WHEN $7 = 'confirmed' THEN now() ELSE NULL END
            )
            "#,
            booking_id,
            booking_number,
            user_id,
            payload.specialist_id,
            payload.service_id,
            service.mode,
            status,
            payload.category_id,
            sensitivity,
            payload.scheduled_start,
            slot_end,
            service.price_ugx,
            commission,
            specialist_net,
            payment_method,
            reason_cipher,
            key_version,
            payload.age_confirmed,
            payload.guardian_user_id
        )
        .execute(&mut **tx)
        .await;

        match result {
            Ok(_) => break,
            Err(sqlx::Error::Database(database))
                if database.constraint() == Some("bookings_booking_number_key") =>
            {
                booking_number = ids::public_booking_number();
            }
            Err(sqlx::Error::Database(database))
                if database.constraint() == Some("bookings_no_overlap") =>
            {
                return Err(ApiError::Conflict(
                    "that appointment time was just booked".to_string(),
                ))
            }
            Err(error) => return Err(ApiError::Database(error)),
        }
    }

    let payment_id = if service.is_free {
        None
    } else {
        let payer = payload
            .payer_phone
            .as_deref()
            .ok_or_else(|| ApiError::Validation("payer phone is required".to_string()))
            .and_then(phone::normalise_ug)?;

        let id = Uuid::new_v4();
        let provider = if payment_method == "mtn_momo" {
            "mtn_momo"
        } else {
            "airtel_money"
        };

        sqlx::query!(
            r#"
            INSERT INTO app.payments (
              id, booking_id, provider, our_ref,
              payer_phone_e164, amount_ugx, status
            )
            VALUES ($1,$2,$3,$4,$5,$6,'initiated')
            "#,
            id,
            booking_id,
            provider,
            ids::payment_ref(),
            payer,
            service.price_ugx
        )
        .execute(&mut **tx)
        .await?;

        sqlx::query!(
            r#"
            INSERT INTO app.outbox (topic, aggregate_id, payload)
            VALUES (
              'payment.initiate', $1,
              jsonb_build_object(
                'payment_id', $1, 'booking_id', $2, 'provider', $3::text
              )
            )
            "#,
            id,
            booking_id,
            provider
        )
        .execute(&mut **tx)
        .await?;

        Some(id)
    };

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, 'booking.created',
          'booking', $3,
          jsonb_build_object('status', $4::text, 'price_ugx', $5::bigint),
          current_setting('app.request_id', true)
        )
        "#,
        user_id,
        payload.specialist_id,
        booking_id,
        status,
        service.price_ugx
    )
    .execute(&mut **tx)
    .await?;

    Ok(BookingCreatedDto {
        booking_id,
        booking_number,
        status: status.to_string(),
        scheduled_start: payload.scheduled_start,
        scheduled_end: slot_end,
        price_ugx: service.price_ugx,
        payment_id,
    })
}

pub async fn list_bookings(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<BookingDto>, ApiError> {
    let rows = sqlx::query_as!(
        BookingDto,
        r#"
        SELECT b.id, b.booking_number, b.specialist_id,
               s.display_name AS specialist_name, cs.title AS service_title,
               b.mode::text AS mode, b.status::text AS status,
               b.scheduled_start, b.scheduled_end, b.price_ugx, b.version
        FROM app.bookings b
        JOIN app.specialists s ON s.id = b.specialist_id
        JOIN app.consult_services cs ON cs.id = b.service_id
        ORDER BY b.created_at DESC
        LIMIT 100
        "#
    )
    .fetch_all(&mut **tx)
    .await?;

    Ok(rows)
}

pub async fn send_message(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    ctx: &RequestContext,
    booking_id: Uuid,
    payload: SendMessageRequest,
) -> Result<MessageDto, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let booking = sqlx::query!(
        r#"
        SELECT client_user_id, specialist_id, status::text AS status
        FROM app.bookings
        WHERE id = $1
        "#,
        booking_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if !matches!(booking.status.as_str(), "confirmed" | "in_progress") {
        return Err(ApiError::Conflict(
            "messages are available only during a confirmed consultation".to_string(),
        ));
    }

    let specialist_user = sqlx::query!(
        "SELECT user_id FROM app.specialists WHERE id = $1",
        booking.specialist_id
    )
    .fetch_one(&mut **tx)
    .await?
    .user_id;

    let sender_role = if user_id == booking.client_user_id {
        "client"
    } else if user_id == specialist_user {
        "specialist"
    } else {
        return Err(ApiError::Forbidden);
    };

    if let Some(key) = &payload.attachment_key {
        let expected = format!("bookings/{booking_id}/");
        if !key.starts_with(&expected) {
            return Err(ApiError::Forbidden);
        }
    }

    let (body_cipher, key_version) = cipher.encrypt(&payload.body)?;

    let row = sqlx::query!(
        r#"
        INSERT INTO app.consult_messages (
          booking_id, sender_user_id, sender_role,
          body_cipher, cipher_key_version, attachment_key
        )
        VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id, sender_role, attachment_key, created_at, read_at
        "#,
        booking_id,
        user_id,
        sender_role,
        body_cipher,
        key_version,
        payload.attachment_key
    )
    .fetch_one(&mut **tx)
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'consult.message_created', $1,
          jsonb_build_object('booking_id', $1, 'message_id', $2)
        )
        "#,
        booking_id,
        row.id
    )
    .execute(&mut **tx)
    .await?;

    Ok(MessageDto {
        id: row.id,
        sender_role: row.sender_role,
        body: payload.body,
        attachment_key: row.attachment_key,
        created_at: row.created_at,
        read_at: row.read_at,
    })
}

pub async fn list_messages(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    booking_id: Uuid,
) -> Result<Vec<MessageDto>, ApiError> {
    let rows = sqlx::query!(
        r#"
        SELECT id, sender_role, body_cipher, cipher_key_version,
               attachment_key, created_at, read_at
        FROM app.consult_messages
        WHERE booking_id = $1
        ORDER BY created_at, id
        LIMIT 500
        "#,
        booking_id
    )
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(MessageDto {
                id: row.id,
                sender_role: row.sender_role,
                body: cipher.decrypt(&row.body_cipher, row.cipher_key_version)?,
                attachment_key: row.attachment_key,
                created_at: row.created_at,
                read_at: row.read_at,
            })
        })
        .collect()
}

pub async fn change_status(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    booking_id: Uuid,
    payload: BookingStatusRequest,
) -> Result<(), ApiError> {
    let before = sqlx::query!(
        "SELECT status::text AS status, version FROM app.bookings WHERE id = $1 FOR UPDATE",
        booking_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if before.version != payload.expected_version {
        return Err(ApiError::Conflict(
            "this booking changed. Refresh and try again.".to_string(),
        ));
    }

    let changed = sqlx::query!(
        r#"
        UPDATE app.bookings
           SET status = $2::app.booking_status,
               cancel_reason = COALESCE($3, cancel_reason)
         WHERE id = $1 AND version = $4
        "#,
        booking_id,
        payload.status,
        payload.reason,
        payload.expected_version
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database) => match database.code().as_deref() {
            Some("23514") => ApiError::Validation(
                "that booking status change is not allowed".to_string(),
            ),
            Some("42501") => ApiError::Forbidden,
            _ => ApiError::Database(error),
        },
        _ => ApiError::Database(error),
    })?
    .rows_affected();

    if changed != 1 {
        return Err(ApiError::Conflict(
            "booking was modified concurrently".to_string(),
        ));
    }

    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, specialist_id, action,
          entity_type, entity_id, before, after, request_id
        )
        SELECT $1, app.current_role_name(), specialist_id,
               'booking.status_changed', 'booking', id,
               jsonb_build_object('status', $2::text),
               jsonb_build_object('status', $3::text),
               current_setting('app.request_id', true)
        FROM app.bookings WHERE id = $4
        "#,
        ctx.user_id(),
        before.status,
        payload.status,
        booking_id
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn review(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    booking_id: Uuid,
    payload: ConsultReviewRequest,
) -> Result<Uuid, ApiError> {
    let user_id = ctx.user_id().ok_or(ApiError::Unauthorized)?;

    let booking = sqlx::query!(
        r#"
        SELECT specialist_id
        FROM app.bookings
        WHERE id = $1 AND client_user_id = $2 AND status = 'completed'
        "#,
        booking_id,
        user_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::Forbidden)?;

    let row = sqlx::query!(
        r#"
        INSERT INTO app.consult_reviews (
          booking_id, specialist_id, client_user_id, rating, body
        )
        VALUES ($1,$2,$3,$4,$5)
        RETURNING id
        "#,
        booking_id,
        booking.specialist_id,
        user_id,
        payload.rating,
        payload.body
    )
    .fetch_one(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.constraint() == Some("consult_reviews_booking_id_key") =>
        {
            ApiError::Conflict("this consultation has already been reviewed".to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(row.id)
}
```

## 10.3 `crates/hygienic-api/src/consultations/mod.rs`

```rust
use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app::AppState,
    consultations::{dto::*, service},
    db::{
        idempotency,
        rls::{enrich_user_context, set_request_context},
    },
    error::ApiError,
    http::{
        extract::{Authenticated, IdempotencyKey},
        response::ApiOk,
    },
};

pub mod dto;
pub mod service;

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SpecialistSearch>,
) -> Result<Json<ApiOk<Vec<PublicSpecialistDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::search_specialists(&state.pool, query).await?,
    )))
}

pub async fn slots(
    State(state): State<AppState>,
    Path(specialist_id): Path<Uuid>,
    Query(query): Query<SlotQuery>,
) -> Result<Json<ApiOk<Vec<SlotDto>>>, ApiError> {
    Ok(Json(ApiOk::new(
        service::slots(&state.pool, specialist_id, query).await?,
    )))
}

pub async fn create_booking(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    IdempotencyKey(key): IdempotencyKey,
    Json(payload): Json<CreateBookingRequest>,
) -> Result<Json<ApiOk<BookingCreatedDto>>, ApiError> {
    payload.validate()?;
    let hash = idempotency::request_hash(
        &serde_json::to_vec(&payload).unwrap_or_default(),
    );

    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;

    if let Some(key) = &key {
        if let Some(saved) =
            idempotency::reserve(&mut tx, &ctx, key, &hash).await?
        {
            let response = serde_json::from_value(saved)
                .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?;
            tx.commit().await?;
            return Ok(Json(ApiOk::new(response)));
        }
    }

    let response =
        service::create_booking(&mut tx, &state.cipher, &ctx, payload).await?;

    if let Some(key) = &key {
        idempotency::store_response(
            &mut tx,
            &ctx,
            key,
            200,
            &serde_json::to_value(&response)
                .map_err(|error| ApiError::Internal(anyhow::anyhow!(error)))?,
        )
        .await?;
    }

    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn list_bookings(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<BookingDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let rows = service::list_bookings(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn send_message(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<SendMessageRequest>,
) -> Result<Json<ApiOk<MessageDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let message = service::send_message(
        &mut tx,
        &state.cipher,
        &ctx,
        booking_id,
        payload,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(message)))
}

pub async fn list_messages(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
) -> Result<Json<ApiOk<Vec<MessageDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let messages =
        service::list_messages(&mut tx, &state.cipher, booking_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(messages)))
}

pub async fn change_status(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<BookingStatusRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    service::change_status(&mut tx, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(
        serde_json::json!({ "updated": true }),
    )))
}

pub async fn review(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<ConsultReviewRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let id = service::review(&mut tx, &ctx, booking_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "id": id }))))
}
```

# 11. Agent API

## 11.1 `crates/hygienic-api/src/agentapi/dto.rs`

```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct CreateAgentRequest {
    #[validate(length(min = 2, max = 80))]
    pub name: String,
    pub scopes: Vec<String>,
    #[validate(range(min = 0, max = 50_000_000))]
    pub per_order_limit_ugx: i64,
    #[validate(range(min = 0, max = 250_000_000))]
    pub daily_limit_ugx: i64,
    #[serde(default = "default_confirmation")]
    pub requires_confirmation: bool,
    pub allowed_payment_methods: Vec<String>,
    #[validate(range(min = 1, max = 365))]
    pub expires_in_days: i64,
}

fn default_confirmation() -> bool {
    true
}

#[derive(Debug, Serialize)]
pub struct AgentCreatedDto {
    pub id: Uuid,
    pub client_id: String,
    pub token: String,
    pub scopes: Vec<String>,
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Serialize)]
pub struct AgentSummaryDto {
    pub id: Uuid,
    pub name: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub per_order_limit_ugx: i64,
    pub daily_limit_ugx: i64,
    pub requires_confirmation: bool,
    pub status: String,
    pub expires_at: chrono::DateTime<chrono::Utc>,
    pub last_used_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AgentCartItemRequest {
    pub variant_id: Uuid,
    #[validate(range(min = 1, max = 50))]
    pub qty: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AgentQuoteRequest {
    pub address_id: Uuid,
    pub payment_method: crate::quote::dto::PaymentMethod,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
pub struct AgentCheckoutRequest {
    pub quote_id: Uuid,
    pub payer_phone_e164: String,
    #[serde(default = "default_discreet")]
    pub discreet_packaging: bool,
    #[validate(length(max = 500))]
    pub customer_note: Option<String>,
}

fn default_discreet() -> bool {
    true
}
```

## 11.2 `crates/hygienic-api/src/agentapi/service.rs`

```rust
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use chrono::{Duration, Utc};
use rand::RngCore;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    agentapi::dto::*,
    auth::{agent::hash_token, context::RequestContext},
    cart,
    checkout,
    config::Settings,
    error::ApiError,
    http::extract::AgentAuthenticated,
    ids,
    quote,
};

pub async fn create_agent(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: CreateAgentRequest,
) -> Result<AgentCreatedDto, ApiError> {
    let owner = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let allowed_scopes = [
        "catalogue:read",
        "cart:write",
        "quote:read",
        "order:create",
        "order:read",
        "booking:create",
        "booking:read",
    ];

    if payload.scopes.is_empty()
        || payload
            .scopes
            .iter()
            .any(|scope| !allowed_scopes.contains(&scope.as_str()))
    {
        return Err(ApiError::Validation(
            "one or more agent scopes are invalid".to_string(),
        ));
    }

    if payload.allowed_payment_methods.iter().any(|method| {
        !matches!(
            method.as_str(),
            "mtn_momo" | "airtel_money" | "cash_on_delivery"
        )
    }) {
        return Err(ApiError::Validation(
            "agent payment method is invalid".to_string(),
        ));
    }

    let mut secret = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut secret);
    let token = format!("hyg_agent_{}", URL_SAFE_NO_PAD.encode(secret));
    let client_id = ids::agent_client_id();
    let id = Uuid::new_v4();
    let expires_at = Utc::now() + Duration::days(payload.expires_in_days);

    sqlx::query!(
        r#"
        INSERT INTO app.agents (
          id, owner_user_id, name, client_id, token_hash, scopes,
          per_order_limit_ugx, daily_limit_ugx, requires_confirmation,
          allowed_payment_methods, expires_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)
        "#,
        id,
        owner,
        payload.name,
        client_id,
        hash_token(&token),
        &payload.scopes,
        payload.per_order_limit_ugx,
        payload.daily_limit_ugx,
        payload.requires_confirmation,
        &payload.allowed_payment_methods,
        expires_at
    )
    .execute(&mut **tx)
    .await
    .map_err(|error| match &error {
        sqlx::Error::Database(database)
            if database.code().as_deref() == Some("23514") =>
        {
            ApiError::Validation(database.message().to_string())
        }
        _ => ApiError::Database(error),
    })?;

    Ok(AgentCreatedDto {
        id,
        client_id,
        token,
        scopes: payload.scopes,
        expires_at,
    })
}

pub async fn list_agents(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<AgentSummaryDto>, ApiError> {
    Ok(sqlx::query_as!(
        AgentSummaryDto,
        r#"
        SELECT id, name, client_id, scopes, per_order_limit_ugx,
               daily_limit_ugx, requires_confirmation, status,
               expires_at, last_used_at
        FROM app.agents
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(&mut **tx)
    .await?)
}

pub async fn revoke_agent(
    tx: &mut Transaction<'_, Postgres>,
    agent_id: Uuid,
) -> Result<(), ApiError> {
    let changed = sqlx::query!(
        r#"
        UPDATE app.agents
           SET status = 'revoked', revoked_at = now()
         WHERE id = $1 AND status <> 'revoked'
        "#,
        agent_id
    )
    .execute(&mut **tx)
    .await?
    .rows_affected();

    if changed != 1 {
        return Err(ApiError::NotFound);
    }
    Ok(())
}

pub async fn agent_cart(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
) -> Result<cart::dto::CartDto, ApiError> {
    let user = ctx.user_id().ok_or(ApiError::Unauthorized)?;
    let agent = ctx.agent_id().ok_or(ApiError::Unauthorized)?;

    let cart_id = sqlx::query!(
        r#"
        INSERT INTO app.carts (user_id, agent_id)
        VALUES ($1,$2)
        ON CONFLICT DO NOTHING
        RETURNING id
        "#,
        user,
        agent
    )
    .fetch_optional(&mut **tx)
    .await?
    .map(|row| row.id);

    let cart_id = match cart_id {
        Some(id) => id,
        None => {
            sqlx::query!(
                "SELECT id FROM app.carts WHERE user_id = $1 AND agent_id = $2 LIMIT 1",
                user,
                agent
            )
            .fetch_one(&mut **tx)
            .await?
            .id
        }
    };

    cart::repo::cart_detail(tx, cart_id).await
}

pub async fn upsert_agent_item(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &RequestContext,
    payload: AgentCartItemRequest,
) -> Result<cart::dto::CartDto, ApiError> {
    let cart = agent_cart(tx, ctx).await?;
    cart::repo::upsert_item(tx, cart.cart_id, payload.variant_id, payload.qty)
        .await?;
    cart::repo::cart_detail(tx, cart.cart_id).await
}

pub async fn create_agent_quote(
    tx: &mut Transaction<'_, Postgres>,
    settings: &Settings,
    actor: &AgentAuthenticated,
    payload: AgentQuoteRequest,
) -> Result<quote::dto::CreateQuoteResponse, ApiError> {
    actor.require_scope("quote:read")?;

    if !actor
        .allowed_payment_methods
        .iter()
        .any(|method| method == payload.payment_method.as_db())
    {
        return Err(ApiError::Forbidden);
    }

    let response = quote::service::create_quote(
        tx,
        settings,
        &actor.ctx,
        quote::dto::CreateQuoteRequest {
            address_id: payload.address_id,
            payment_method: payload.payment_method,
        },
    )
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'quote.create',
          'quote', $1, $2, 'ok', current_setting('app.request_id', true)
        )
        "#,
        response.quote_id,
        response.grand_total_ugx
    )
    .execute(&mut **tx)
    .await?;

    Ok(response)
}

pub async fn agent_checkout(
    tx: &mut Transaction<'_, Postgres>,
    settings: &Settings,
    actor: &AgentAuthenticated,
    payload: AgentCheckoutRequest,
) -> Result<checkout::dto::CheckoutResponse, ApiError> {
    actor.require_scope("order:create")?;

    let quote = sqlx::query!(
        r#"
        SELECT grand_total_ugx, status, confirmed_by_user_at,
               payment_method
        FROM app.quotes
        WHERE id = $1 AND agent_id = app.current_agent_id()
        FOR UPDATE
        "#,
        payload.quote_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if !actor
        .allowed_payment_methods
        .iter()
        .any(|method| method == &quote.payment_method)
    {
        return Err(ApiError::Forbidden);
    }

    if actor.requires_confirmation && quote.confirmed_by_user_at.is_none() {
        record_denied(
            tx,
            payload.quote_id,
            quote.grand_total_ugx,
            "needs_confirmation",
        )
        .await?;
        return Err(ApiError::Conflict(
            "the account owner must confirm this quote before checkout".to_string(),
        ));
    }

    if !actor.requires_confirmation {
        sqlx::query!(
            "SELECT app.agent_record_spend(app.current_agent_id(), $1)",
            quote.grand_total_ugx
        )
        .execute(&mut **tx)
        .await
        .map_err(|error| match &error {
            sqlx::Error::Database(database)
                if database.code().as_deref() == Some("42501") =>
            {
                ApiError::Forbidden
            }
            _ => ApiError::Database(error),
        })?;

        if quote.status == "open" {
            sqlx::query!(
                r#"
                UPDATE app.quotes
                   SET status = 'confirmed'
                 WHERE id = $1 AND status = 'open'
                "#,
                payload.quote_id
            )
            .execute(&mut **tx)
            .await?;
        }
    }

    let response = checkout::service::checkout(
        tx,
        settings,
        &actor.ctx,
        checkout::dto::CheckoutRequest {
            quote_id: payload.quote_id,
            customer_note: payload.customer_note,
            discreet_packaging: payload.discreet_packaging,
            payer_phone_e164: payload.payer_phone_e164,
        },
    )
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'order.place',
          'quote', $1, $2, 'ok', current_setting('app.request_id', true)
        )
        "#,
        payload.quote_id,
        quote.grand_total_ugx
    )
    .execute(&mut **tx)
    .await?;

    Ok(response)
}

async fn record_denied(
    tx: &mut Transaction<'_, Postgres>,
    quote_id: Uuid,
    amount: i64,
    outcome: &str,
) -> Result<(), ApiError> {
    sqlx::query!(
        r#"
        INSERT INTO app.agent_actions (
          agent_id, owner_user_id, action, entity_type, entity_id,
          amount_ugx, outcome, request_id
        )
        VALUES (
          app.current_agent_id(), app.current_user_id(), 'order.place',
          'quote', $1, $2, $3,
          current_setting('app.request_id', true)
        )
        "#,
        quote_id,
        amount,
        outcome
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
```

### Required schema correction for agent carts

The Part 1 schema has no uniqueness constraint covering `(user_id, agent_id)`. Add this statement to migration `20260101000015_part3_support.sql` before using the agent cart API:

```sql
CREATE UNIQUE INDEX IF NOT EXISTS carts_agent_unique
  ON app.carts(user_id, agent_id)
  WHERE user_id IS NOT NULL AND agent_id IS NOT NULL;
```

Then replace the insert in `agent_cart` with:

```rust
let cart_id = sqlx::query!(
    r#"
    INSERT INTO app.carts (user_id, agent_id)
    VALUES ($1,$2)
    ON CONFLICT (user_id, agent_id)
      WHERE user_id IS NOT NULL AND agent_id IS NOT NULL
    DO UPDATE SET updated_at = now()
    RETURNING id
    "#,
    user,
    agent
)
.fetch_one(&mut **tx)
.await?
.id;
```

Remove the fallback `match` block. This correction is mandatory.

## 11.3 `crates/hygienic-api/src/agentapi/mod.rs`

```rust
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    agentapi::{dto::*, service},
    app::AppState,
    db::rls::{enrich_user_context, set_request_context},
    error::ApiError,
    http::{
        extract::{AgentAuthenticated, Authenticated},
        response::ApiOk,
    },
};

pub mod dto;
pub mod service;

pub async fn create(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Json(payload): Json<CreateAgentRequest>,
) -> Result<Json<ApiOk<AgentCreatedDto>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let response = service::create_agent(&mut tx, &ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn list(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
) -> Result<Json<ApiOk<Vec<AgentSummaryDto>>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    let response = service::list_agents(&mut tx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn revoke(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(agent_id): Path<Uuid>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    set_request_context(&mut tx, &ctx).await?;
    service::revoke_agent(&mut tx, agent_id).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "revoked": true }))))
}

pub async fn get_cart(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
) -> Result<Json<ApiOk<crate::cart::dto::CartDto>>, ApiError> {
    actor.require_scope("cart:write")?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response = service::agent_cart(&mut tx, &actor.ctx).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn upsert_item(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentCartItemRequest>,
) -> Result<Json<ApiOk<crate::cart::dto::CartDto>>, ApiError> {
    actor.require_scope("cart:write")?;
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::upsert_agent_item(&mut tx, &actor.ctx, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn create_quote(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentQuoteRequest>,
) -> Result<Json<ApiOk<crate::quote::dto::CreateQuoteResponse>>, ApiError> {
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::create_agent_quote(&mut tx, &state.settings, &actor, payload)
            .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}

pub async fn checkout(
    State(state): State<AppState>,
    actor: AgentAuthenticated,
    Json(payload): Json<AgentCheckoutRequest>,
) -> Result<Json<ApiOk<crate::checkout::dto::CheckoutResponse>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    set_request_context(&mut tx, &actor.ctx).await?;
    let response =
        service::agent_checkout(&mut tx, &state.settings, &actor, payload)
            .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(response)))
}
```

# 12. Administration

## 12.1 `crates/hygienic-api/src/admin/dto.rs`

```rust
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ModerationRequest {
    pub decision: String,
    #[validate(length(min = 5, max = 1000))]
    pub note: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct SensitiveAccessRequest {
    #[validate(length(min = 10, max = 500))]
    pub reason: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct PayoutDecisionRequest {
    pub decision: String,
    #[validate(length(min = 5, max = 500))]
    pub note: String,
}
```

## 12.2 `crates/hygienic-api/src/admin/repo.rs`

```rust
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    admin::dto::*,
    crypto::ContentCipher,
    error::ApiError,
    http::extract::AdminActor,
    consultations::dto::MessageDto,
};

pub async fn moderate_vendor(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    vendor_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "suspend" => "suspended",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or suspend".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        "SELECT status FROM app.vendors WHERE id = $1 FOR UPDATE",
        vendor_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.vendors
           SET status = $2, reviewed_by = $3, reviewed_at = now(),
               review_note = $4
         WHERE id = $1
        "#,
        vendor_id,
        status,
        actor.ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        &actor.ctx,
        "vendor.moderated",
        "vendor",
        vendor_id,
        &before.status,
        status,
        &payload.note,
    )
    .await
}

pub async fn moderate_specialist(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    specialist_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        "suspend" => "suspended",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or suspend".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        "SELECT status::text AS status FROM app.specialists WHERE id = $1 FOR UPDATE",
        specialist_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.specialists
           SET status = $2::app.specialist_status,
               verified_by = $3,
               verified_at = CASE WHEN $2 = 'approved' THEN now() ELSE verified_at END,
               review_note = $4
         WHERE id = $1
        "#,
        specialist_id,
        status,
        actor.ctx.user_id(),
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        &actor.ctx,
        "specialist.moderated",
        "specialist",
        specialist_id,
        &before.status,
        status,
        &payload.note,
    )
    .await
}

pub async fn moderate_product(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    product_id: Uuid,
    payload: ModerationRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "active",
        "reject" => "rejected",
        "archive" => "archived",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve, reject or archive".to_string(),
            ))
        }
    };

    let before = sqlx::query!(
        "SELECT status, vendor_id FROM app.products WHERE id = $1 FOR UPDATE",
        product_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    sqlx::query!(
        r#"
        UPDATE app.products
           SET status = $2, review_note = $3
         WHERE id = $1
        "#,
        product_id,
        status,
        payload.note
    )
    .execute(&mut **tx)
    .await?;

    audit_decision(
        tx,
        &actor.ctx,
        "product.moderated",
        "product",
        product_id,
        &before.status,
        status,
        &payload.note,
    )
    .await?;

    sqlx::query!(
        r#"
        INSERT INTO app.outbox (topic, aggregate_id, payload)
        VALUES (
          'product.moderated', $1,
          jsonb_build_object(
            'product_id', $1, 'vendor_id', $2, 'status', $3::text
          )
        )
        "#,
        product_id,
        before.vendor_id,
        status
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

pub async fn read_sensitive_messages(
    tx: &mut Transaction<'_, Postgres>,
    cipher: &ContentCipher,
    booking_id: Uuid,
    reason: String,
) -> Result<Vec<MessageDto>, ApiError> {
    let rows = sqlx::query!(
        r#"
        SELECT id, sender_role, body_cipher, cipher_key_version,
               attachment_key, created_at, read_at
        FROM app.admin_read_consult_messages($1,$2)
        "#,
        booking_id,
        reason
    )
    .fetch_all(&mut **tx)
    .await?;

    rows.into_iter()
        .map(|row| {
            Ok(MessageDto {
                id: row.id,
                sender_role: row.sender_role,
                body: cipher.decrypt(&row.body_cipher, row.cipher_key_version)?,
                attachment_key: row.attachment_key,
                created_at: row.created_at,
                read_at: row.read_at,
            })
        })
        .collect()
}

pub async fn decide_payout_destination(
    tx: &mut Transaction<'_, Postgres>,
    actor: &AdminActor,
    change_id: i64,
    payload: PayoutDecisionRequest,
) -> Result<(), ApiError> {
    let status = match payload.decision.as_str() {
        "approve" => "approved",
        "reject" => "rejected",
        _ => {
            return Err(ApiError::Validation(
                "decision must be approve or reject".to_string(),
            ))
        }
    };

    let change = sqlx::query!(
        r#"
        SELECT vendor_id, specialist_id, new_phone_e164, new_network
        FROM app.payout_destination_changes
        WHERE id = $1 AND status = 'pending'
        FOR UPDATE
        "#,
        change_id
    )
    .fetch_optional(&mut **tx)
    .await?
    .ok_or(ApiError::NotFound)?;

    if status == "approved" {
        if let Some(vendor_id) = change.vendor_id {
            sqlx::query!(
                r#"
                UPDATE app.vendors
                   SET payout_phone_e164 = $2, payout_network = $3
                 WHERE id = $1
                "#,
                vendor_id,
                change.new_phone_e164,
                change.new_network
            )
            .execute(&mut **tx)
            .await?;
        } else if let Some(specialist_id) = change.specialist_id {
            sqlx::query!(
                r#"
                UPDATE app.specialists
                   SET payout_phone_e164 = $2, payout_network = $3
                 WHERE id = $1
                "#,
                specialist_id,
                change.new_phone_e164,
                change.new_network
            )
            .execute(&mut **tx)
            .await?;
        }
    }

    sqlx::query!(
        r#"
        UPDATE app.payout_destination_changes
           SET status = $2, approved_by = $3, decided_at = now()
         WHERE id = $1
        "#,
        change_id,
        status,
        actor.ctx.user_id()
    )
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn audit_decision(
    tx: &mut Transaction<'_, Postgres>,
    ctx: &crate::auth::context::RequestContext,
    action: &str,
    entity_type: &str,
    entity_id: Uuid,
    before: &str,
    after: &str,
    reason: &str,
) -> Result<(), ApiError> {
    sqlx::query!(
        r#"
        INSERT INTO app.audit_log (
          actor_user_id, actor_role, action, entity_type, entity_id,
          reason, before, after, request_id
        )
        VALUES (
          $1, app.current_role_name(), $2, $3, $4, $5,
          jsonb_build_object('status', $6::text),
          jsonb_build_object('status', $7::text),
          current_setting('app.request_id', true)
        )
        "#,
        ctx.user_id(),
        action,
        entity_type,
        entity_id,
        reason,
        before,
        after
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}
```

## 12.3 `crates/hygienic-api/src/admin/mod.rs`

```rust
use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    admin::{dto::*, repo},
    app::AppState,
    db::rls::{enrich_user_context, resolve_admin_actor},
    error::ApiError,
    http::{extract::Authenticated, response::ApiOk},
};

pub mod dto;
pub mod repo;

pub async fn moderate_vendor(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(vendor_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_vendor(&mut tx, &actor, vendor_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn moderate_specialist(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(specialist_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_specialist(&mut tx, &actor, specialist_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn moderate_product(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(product_id): Path<Uuid>,
    Json(payload): Json<ModerationRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::moderate_product(&mut tx, &actor, product_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}

pub async fn read_sensitive_messages(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(booking_id): Path<Uuid>,
    Json(payload): Json<SensitiveAccessRequest>,
) -> Result<Json<ApiOk<Vec<crate::consultations::dto::MessageDto>>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    resolve_admin_actor(&mut tx, &ctx).await?;
    let rows = repo::read_sensitive_messages(
        &mut tx,
        &state.cipher,
        booking_id,
        payload.reason,
    )
    .await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(rows)))
}

pub async fn decide_payout_destination(
    State(state): State<AppState>,
    Authenticated(ctx): Authenticated,
    Path(change_id): Path<i64>,
    Json(payload): Json<PayoutDecisionRequest>,
) -> Result<Json<ApiOk<serde_json::Value>>, ApiError> {
    payload.validate()?;
    let mut tx = state.pool.begin().await?;
    let ctx = enrich_user_context(&mut tx, &ctx).await?;
    let actor = resolve_admin_actor(&mut tx, &ctx).await?;
    repo::decide_payout_destination(&mut tx, &actor, change_id, payload).await?;
    tx.commit().await?;
    Ok(Json(ApiOk::new(serde_json::json!({ "updated": true }))))
}
```

# 13. Application state and routes

## 13.1 Replace `crates/hygienic-api/src/lib.rs`

```rust
pub mod admin;
pub mod agentapi;
pub mod app;
pub mod auth;
pub mod cart;
pub mod catalogue;
pub mod checkout;
pub mod config;
pub mod consultations;
pub mod crypto;
pub mod db;
pub mod error;
pub mod health;
pub mod http;
pub mod ids;
pub mod money;
pub mod orders;
pub mod pagination;
pub mod phone;
pub mod quote;
pub mod specialists;
pub mod vendor;
```

## 13.2 Replace `crates/hygienic-api/src/app.rs`

```rust
use std::{sync::Arc, time::Duration};

use axum::{
    http::{header, HeaderValue, Method},
    routing::{delete, get, patch, post, put},
    Router,
};
use sqlx::PgPool;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    sensitive_headers::SetSensitiveRequestHeadersLayer,
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

use crate::{
    admin, agentapi, cart, catalogue, checkout, config::Settings,
    consultations, crypto::ContentCipher, health, orders, quote, specialists,
    vendor,
};

#[derive(Clone)]
pub struct AppState {
    pub settings: Arc<Settings>,
    pub pool: PgPool,
    pub cipher: Arc<ContentCipher>,
}

pub fn build_router(settings: Settings, pool: PgPool) -> Router {
    let cipher = ContentCipher::from_env()
        .expect("consultation encryption keys must be configured");

    let origins: Vec<HeaderValue> = settings
        .app
        .allowed_origins
        .iter()
        .map(|origin| origin.parse().expect("invalid allowed origin"))
        .collect();

    let cors = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::HeaderName::from_static("idempotency-key"),
            header::HeaderName::from_static("x-hygienic-vendor-id"),
        ])
        .allow_origin(origins)
        .allow_credentials(false)
        .max_age(Duration::from_secs(600));

    let state = AppState {
        settings: Arc::new(settings),
        pool,
        cipher: Arc::new(cipher),
    };

    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/readyz", get(health::readyz))
        .route("/v1/catalogue/domains", get(catalogue::list_domains))
        .route("/v1/catalogue/categories", get(catalogue::list_categories))
        .route("/v1/catalogue/search", get(catalogue::search_products))
        .route("/v1/products/:product_id", get(catalogue::product_detail))
        .route("/v1/cart", get(cart::get_cart).post(cart::upsert_item).delete(cart::clear_cart))
        .route("/v1/cart/items/:variant_id", post(cart::upsert_item_by_path).delete(cart::delete_item))
        .route("/v1/quotes", post(quote::create_quote))
        .route("/v1/quotes/:quote_id/confirm", post(quote::confirm_quote))
        .route("/v1/checkout", post(checkout::checkout))
        .route("/v1/orders", get(orders::list_orders))
        .route("/v1/orders/:order_id", get(orders::get_order))
        .route("/v1/vendors/register", post(vendor::register_vendor))
        .route("/v1/vendor", get(vendor::my_vendor).patch(vendor::update_vendor))
        .route("/v1/vendor/products", post(vendor::create_product))
        .route("/v1/vendor/products/:product_id", put(vendor::update_product))
        .route("/v1/vendor/products/:product_id/status", patch(vendor::set_product_status))
        .route("/v1/vendor/products/:product_id/variants", post(vendor::create_variant))
        .route("/v1/vendor/products/:product_id/variants/:variant_id", put(vendor::update_variant))
        .route("/v1/vendor/variants/:variant_id/stock", post(vendor::adjust_stock))
        .route("/v1/vendor/products/:product_id/images", post(vendor::register_image))
        .route("/v1/vendor/orders", get(vendor::list_orders))
        .route("/v1/vendor/orders/:order_id/status", patch(vendor::set_order_status))
        .route("/v1/vendor/payout-destination", post(vendor::request_payout_destination))
        .route("/v1/specialists", get(consultations::search))
        .route("/v1/specialists/apply", post(specialists::apply))
        .route("/v1/specialist", get(specialists::dashboard).patch(specialists::update_profile))
        .route("/v1/specialist/services", post(specialists::create_service))
        .route("/v1/specialist/services/:service_id", put(specialists::update_service))
        .route("/v1/specialist/availability", put(specialists::replace_availability))
        .route("/v1/specialist/availability/exceptions", post(specialists::add_exception))
        .route("/v1/specialist/bookings/:booking_id/complete", post(specialists::complete_consultation))
        .route("/v1/specialists/:specialist_id/slots", get(consultations::slots))
        .route("/v1/bookings", get(consultations::list_bookings).post(consultations::create_booking))
        .route("/v1/bookings/:booking_id/status", patch(consultations::change_status))
        .route("/v1/bookings/:booking_id/messages", get(consultations::list_messages).post(consultations::send_message))
        .route("/v1/bookings/:booking_id/review", post(consultations::review))
        .route("/v1/agents", get(agentapi::list).post(agentapi::create))
        .route("/v1/agents/:agent_id", delete(agentapi::revoke))
        .route("/agent/v1/cart", get(agentapi::get_cart).post(agentapi::upsert_item))
        .route("/agent/v1/quotes", post(agentapi::create_quote))
        .route("/agent/v1/checkout", post(agentapi::checkout))
        .route("/v1/admin/vendors/:vendor_id/moderate", post(admin::moderate_vendor))
        .route("/v1/admin/specialists/:specialist_id/moderate", post(admin::moderate_specialist))
        .route("/v1/admin/products/:product_id/moderate", post(admin::moderate_product))
        .route("/v1/admin/bookings/:booking_id/messages", post(admin::read_sensitive_messages))
        .route("/v1/admin/payout-destination-changes/:change_id", post(admin::decide_payout_destination))
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(SetSensitiveRequestHeadersLayer::new([header::AUTHORIZATION]))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TimeoutLayer::new(Duration::from_secs(15)))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}
```

# 14. Tests

## 14.1 `crates/hygienic-api/tests/crypto.rs`

```rust
use base64::{engine::general_purpose::STANDARD, Engine};
use hygienic_api::crypto::ContentCipher;

#[test]
fn encrypted_content_round_trips_and_uses_random_nonces() {
    std::env::set_var(
        "CONTENT_ENCRYPTION_KEY_V1",
        STANDARD.encode([7u8; 32]),
    );

    let cipher = ContentCipher::from_env().unwrap();
    let (first, version) = cipher.encrypt("private consultation").unwrap();
    let (second, _) = cipher.encrypt("private consultation").unwrap();

    assert_ne!(first, second);
    assert_eq!(
        cipher.decrypt(&first, version).unwrap(),
        "private consultation"
    );
}

#[test]
fn altered_ciphertext_is_rejected() {
    std::env::set_var(
        "CONTENT_ENCRYPTION_KEY_V1",
        STANDARD.encode([8u8; 32]),
    );

    let cipher = ContentCipher::from_env().unwrap();
    let (mut blob, version) = cipher.encrypt("sensitive").unwrap();
    let last = blob.len() - 1;
    blob[last] ^= 1;

    assert!(cipher.decrypt(&blob, version).is_err());
}
```

## 14.2 `crates/hygienic-api/tests/phone.rs`

```rust
use hygienic_api::phone::{network_for, normalise_ug};

#[test]
fn normalises_ugandan_numbers() {
    assert_eq!(
        normalise_ug("0700 000 001").unwrap(),
        "+256700000001"
    );
    assert_eq!(
        normalise_ug("256 770 000 001").unwrap(),
        "+256770000001"
    );
    assert!(normalise_ug("123").is_err());
}

#[test]
fn detects_common_mobile_money_networks() {
    assert_eq!(network_for("+256770000001"), Some("mtn"));
    assert_eq!(network_for("+256700000001"), Some("airtel"));
}
```

## 14.3 `crates/hygienic-api/tests/agent_limits.rs`

```rust
use hygienic_api::auth::agent::hash_token;

#[test]
fn token_hash_is_deterministic_and_does_not_store_plaintext() {
    let token = "hyg_agent_example-secret";
    let first = hash_token(token);
    let second = hash_token(token);

    assert_eq!(first, second);
    assert_eq!(first.len(), 32);
    assert_ne!(first, token.as_bytes());
}
```

## 14.4 Required integration tests

The engineering agent must add database-backed integration tests covering:

1. A vendor cannot update another vendor’s product, variant, order or stock.
2. A specialist cannot read another specialist’s booking or message.
3. A shopper cannot read another shopper’s booking.
4. A booking cannot overlap another confirmed booking for the same specialist.
5. An invalid order transition fails in PostgreSQL.
6. Cancelling an order releases its reservation exactly once.
7. Delivering an order decrements stock and reservation exactly once.
8. A consultation message is ciphertext at rest and plaintext only through the API.
9. Direct administrator selection from `app.consult_messages` returns no rows.
10. Audited administrator access inserts `app.sensitive_access_log`.
11. A revoked agent token is rejected.
12. An agent lacking `order:create` cannot check out.
13. An unconfirmed agent quote cannot check out when confirmation is required.
14. Autonomous agent spend cannot exceed per-order or daily limits.
15. Replaying an idempotent booking request does not create a second booking.

Each test must execute application queries as `hygienic_app`, not `postgres`.

# 15. Important corrections the agent must make during compilation

The following are explicit implementation checks, not permission to skip validation:

1. **SQLx enum casts:** PostgreSQL enum arrays may require `query_as` with manually defined row structs if `query!` cannot infer `app.consult_mode[]`. Preserve the SQL casts and API behaviour.
2. **Numeric rating conversion:** `numeric(3,2)` may map to `rust_decimal::Decimal`. If SQLx rejects the inferred type, add `rust_decimal` to the crate dependencies and convert with `to_f64`, or cast ratings to `double precision` in SQL.
3. **Agent cart uniqueness:** apply the mandatory `carts_agent_unique` index and simplified upsert described in section 11.2.
4. **ContentCipher construction in tests:** `build_router` now requires `CONTENT_ENCRYPTION_KEY_V1`. Add a deterministic test key before constructing the router.
5. **Admin sensitive access:** the database function returns ciphertext. Decryption remains in Rust; logs must never record decrypted bodies.
6. **Role protection trigger:** specialist approval updates require the admin context to be set before the update. `resolve_admin_actor` does this.
7. **Free booking transition:** free bookings are inserted directly as `confirmed`; the transition trigger runs only on updates, so this is valid.
8. **Mobile-money bookings:** payment workers must move `pending_payment` to `confirmed` only after a verified successful provider result.
9. **Order reservation accounting:** Part 2 writes a negative inventory movement at reservation. Part 3 writes a positive release movement on cancellation. Delivery changes physical `stock_qty` without adding another negative movement. Do not add a second sale movement at delivery.
10. **Agent autonomous confirmation:** the Part 1 checkout service requires `confirmed_by_user_at`. For autonomous agents, adjust that check to permit a quote with `agent_id` and an authenticated agent context after `app.agent_record_spend` succeeds. Do not forge `confirmed_by_user_at`.

Replace this Part 2 checkout condition:

```rust
if quote.confirmed_by_user_at.is_none() {
    return Err(ApiError::Conflict(
        "quote requires human confirmation".to_string(),
    ));
}
```

with:

```rust
if quote.confirmed_by_user_at.is_none() && ctx.agent_id().is_none() {
    return Err(ApiError::Conflict(
        "quote requires human confirmation".to_string(),
    ));
}
```

The agent endpoint remains responsible for checking `requires_confirmation` and recording spend before invoking checkout.

# 16. Environment and secret handling

No new plaintext secret may be committed. Generate a development key:

```bash
python3 - <<'PY'
import base64, secrets
print(base64.b64encode(secrets.token_bytes(32)).decode())
PY
```

Put it in the local `.env` as:

```text
CONTENT_ENCRYPTION_KEY_V1=<generated-base64-value>
```

Production requirements:

- Store encryption keys in the deployment secret manager.
- Keep old key versions loaded while data encrypted with them remains.
- Rotate by adding `CONTENT_ENCRYPTION_KEY_V2`, changing `CURRENT_KEY_VERSION`, deploying read support first, then running a bounded re-encryption job.
- Never log plaintext, ciphertext, keys, consultation reasons, consultation messages or outcomes.
- Back up encryption keys separately from the database. Losing all key copies makes consultation content unrecoverable.

# 17. API documentation

Create `docs/API_PART3.md` documenting these route groups:

| Group | Prefix | Authentication |
|---|---|---|
| Vendor registration | `/v1/vendors/register` | Supabase user |
| Vendor portal | `/v1/vendor/*` | Supabase user plus verified membership |
| Specialist discovery | `/v1/specialists*` | Public |
| Specialist portal | `/v1/specialist/*` | Supabase user plus specialist ownership |
| Client bookings | `/v1/bookings/*` | Supabase user |
| Agent management | `/v1/agents/*` | Supabase user |
| Delegated agent API | `/agent/v1/*` | `hyg_agent_` bearer token |
| Administration | `/v1/admin/*` | Supabase user with administrator role |

The documentation must state:

- Vendor routes accept optional `X-Hygienic-Vendor-Id`.
- State-changing routes accept `Idempotency-Key` where implemented.
- Agent tokens are displayed once and cannot be recovered.
- Human confirmation is required by default.
- Consultation content is encrypted at rest.
- Administrative consultation access requires a reason and creates an immutable access log.
- API responses must not reveal verification document keys to public users.
- `pending_payment` does not mean paid.
- `confirmed` booking status is created only for free bookings or verified provider success.

# 18. Acceptance criteria

Part 3 is accepted only when:

- Migration 0015 applies twice through clean resets without manual repair.
- All Part 1 and Part 2 tests still pass.
- Vendor membership is verified before any vendor context is set.
- A vendor cannot publish a restricted product directly.
- A vendor cannot approve itself or change commission.
- Order transitions are enforced in PostgreSQL.
- Reservations release once on cancellation and become physical stock decrements once on delivery.
- Specialist verification fields remain administrator-controlled.
- Overlapping confirmed specialist bookings are rejected.
- Consultation reasons, messages and outcomes are encrypted before insertion.
- Ordinary administrators cannot query consultation ciphertext directly.
- Audited admin access requires a reason and writes an immutable access row.
- Agent tokens are random, hashed, expiring and revocable.
- Agent scopes, payment methods, per-order limits and daily limits are enforced.
- Agent actions are immutable and attributable to an owner.
- Payout destination changes require approval and block payouts while pending.
- No provider payment is marked successful by an API handler.
- `cargo fmt`, `cargo clippy`, tests, SQLx preparation and database lint pass.
- Logs contain no consultation plaintext, token, payout number or verification document content.

# 19. Execution and verification

Run:

```bash
git checkout build/hygienic-marketplace
git status --short

supabase db reset
supabase db lint --level warning
./scripts/db-test.sh

cargo fmt --all
cargo sqlx prepare --workspace
cargo fmt --all --check
cargo build --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace -- --ignored

supabase db reset
supabase db lint --level warning
supabase db diff --local --schema app,storage
```

Create `docs/PART_3_VERIFICATION.md`:

```markdown
# Part 3 Verification

- Source commit: FULL_SHA
- Rust: VERSION
- Cargo: VERSION
- Supabase CLI: VERSION
- PostgreSQL: VERSION
- Started: UTC_TIMESTAMP
- Finished: UTC_TIMESTAMP

| Check | Command | Result | Evidence |
|---|---|---|---|
| Clean migration | `supabase db reset` | PASS/FAIL | log path |
| Database lint | `supabase db lint --level warning` | PASS/FAIL | log path |
| Database tests | `./scripts/db-test.sh` | PASS/FAIL | log path |
| SQLx metadata | `cargo sqlx prepare --workspace` | PASS/FAIL | log path |
| Format | `cargo fmt --all --check` | PASS/FAIL | log path |
| Build | `cargo build --workspace --all-targets` | PASS/FAIL | log path |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | PASS/FAIL | log path |
| Unit tests | `cargo test --workspace` | PASS/FAIL | log path |
| Integration tests | `cargo test --workspace -- --ignored` | PASS/FAIL | log path |
| Vendor isolation | named test | PASS/FAIL | log path |
| Specialist isolation | named test | PASS/FAIL | log path |
| Transition guards | named test | PASS/FAIL | log path |
| Reservation accounting | named test | PASS/FAIL | log path |
| Ciphertext at rest | named test | PASS/FAIL | log path |
| Audited admin access | named test | PASS/FAIL | log path |
| Agent scope enforcement | named test | PASS/FAIL | log path |
| Agent spend limits | named test | PASS/FAIL | log path |
| Schema drift | `supabase db diff --local --schema app,storage` | PASS/FAIL | output |

## Corrections made during compilation

List every change from this specification, why it was necessary and the test that
proves equivalent behaviour.

## Limitations

Use:

NOT VERIFIED: specific reason.

Include the exact command and environment required.
```

Current status:

- Migration 0015: **NOT VERIFIED: no PostgreSQL runtime was available in this chat.**
- Rust compilation: **NOT VERIFIED: the repository and compiler were not available in this chat.**
- SQLx metadata: **NOT VERIFIED: must be generated against the migrated local schema.**
- Encryption tests: **NOT VERIFIED: must run with a deterministic non-production key.**
- Cross-tenant integration tests: **NOT VERIFIED: the engineering agent must implement and execute the named tests.**
- Agent limits: **NOT VERIFIED: must be exercised concurrently against PostgreSQL.**
- Production payment, notification and payout execution: **not implemented in Part 3; deferred to Part 4.**

# 20. Part 4 dependency contract

Part 4 must add Python 3.12 workers for:

- transactional outbox claiming with `FOR UPDATE SKIP LOCKED`;
- MTN MoMo initiation and reconciliation;
- Airtel Money initiation and reconciliation;
- verified, idempotent webhook ingestion;
- booking confirmation after verified payment;
- order payment transitions after verified payment;
- bounded retries with exponential backoff and jitter;
- dead-letter movement after the configured attempt ceiling;
- SMS and WhatsApp notifications with privacy-safe templates;
- payout submission and reconciliation;
- stale quote, pending-payment, cart and idempotency cleanup;
- encrypted-content retention jobs without decrypting content;
- health metrics and structured logs with sensitive-field redaction.

Part 4 must use `hygienic_worker`, set `app.role=system` transaction-locally, and never use a superuser or `BYPASSRLS` role.

# 21. Next steps

1. Apply migration 0015, including the mandatory agent-cart uniqueness index.
2. Apply the Part 2 checkout correction for autonomous agents.
3. Materialise the Rust modules and routes.
4. Resolve SQLx type inference without weakening database constraints.
5. Add all 15 required database-backed integration tests.
6. Run the complete Part 1 to Part 3 verification sequence.
7. Commit generated `.sqlx` metadata and `Cargo.lock`.
8. Record every compiler-driven correction in `docs/PART_3_VERIFICATION.md`.
9. Do not connect production payment credentials.
10. Proceed to Part 4 only after database, Rust and isolation checks pass.