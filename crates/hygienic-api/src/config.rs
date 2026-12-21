use secrecy::SecretString;
use url::Url;

#[derive(Clone, Debug)]
pub struct Settings {
    pub app: AppSettings,
    pub server: ServerSettings,
    pub database: DatabaseSettings,
    pub auth: AuthSettings,
    pub security: SecuritySettings,
}
#[derive(Clone, Debug)]
pub struct AppSettings {
    pub env: String,
    pub base_url: Url,
    pub allowed_origins: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct ServerSettings {
    pub port: u16,
}
#[derive(Clone, Debug)]
pub struct DatabaseSettings {
    pub url: SecretString,
    pub max_connections: u32,
    pub acquire_timeout_seconds: u64,
}
#[derive(Clone, Debug)]
pub struct AuthSettings {
    pub supabase_url: Url,
    pub jwt_secret: Option<SecretString>,
    pub jwt_audience: Option<String>,
    pub jwt_issuer: Option<String>,
}
#[derive(Clone, Debug)]
pub struct SecuritySettings {
    pub proxy_signing_key: Option<SecretString>,
    pub idempotency_ttl_hours: i64,
    pub quote_ttl_minutes: i64,
    pub pending_payment_expiry_minutes: i64,
    pub max_checkout_lines: usize,
    pub max_order_ugx_without_agent_confirmation: i64,
}

impl Settings {
    pub fn from_env() -> anyhow::Result<Self> {
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".into());
        let base_url = std::env::var("APP_BASE_URL")
            .unwrap_or_else(|_| "http://localhost:3000".into())
            .parse()?;
        let allowed_origins = std::env::var("APP_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:3000".into())
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();
        let port = read_env("PORT", 8080)?;

        let raw_database_url = std::env::var("DATABASE_URL")
            .map_err(|_| anyhow::anyhow!("DATABASE_URL is required"))?;
        let allow_remote_db = read_bool_env("HYGIENIC_ALLOW_REMOTE_DB", false)?;
        validate_database_url(&raw_database_url, allow_remote_db)?;
        let database_url = SecretString::new(raw_database_url.into());

        let supabase_url = std::env::var("SUPABASE_URL")
            .map_err(|_| anyhow::anyhow!("SUPABASE_URL is required"))?
            .parse()?;
        // Supabase projects using asymmetric signing keys do not expose a shared secret.
        // In that case, validate access tokens via the Supabase Auth user endpoint.
        // A legacy HS256 secret remains optional for local CI and older projects.
        let proxy_signing_key = parse_proxy_signing_key(
            &env,
            std::env::var("HYG_PROXY_SIGNING_KEY").ok(),
        )?;

        let jwt_secret = std::env::var("SUPABASE_JWT_SECRET")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(|value| SecretString::new(value.into()));

        Ok(Self {
            app: AppSettings {
                env,
                base_url,
                allowed_origins,
            },
            server: ServerSettings { port },
            database: DatabaseSettings {
                url: database_url,
                max_connections: read_env("DB_MAX_CONNECTIONS", 20)?,
                acquire_timeout_seconds: read_env("DB_ACQUIRE_TIMEOUT_SECONDS", 5)?,
            },
            auth: AuthSettings {
                supabase_url,
                jwt_secret,
                jwt_audience: std::env::var("SUPABASE_JWT_AUDIENCE")
                    .ok()
                    .filter(|value| !value.trim().is_empty()),
                jwt_issuer: std::env::var("SUPABASE_JWT_ISSUER")
                    .ok()
                    .filter(|value| !value.trim().is_empty()),
            },
            security: SecuritySettings {
                proxy_signing_key,
                idempotency_ttl_hours: read_env("IDEMPOTENCY_TTL_HOURS", 24)?,
                quote_ttl_minutes: read_env("QUOTE_TTL_MINUTES", 10)?,
                pending_payment_expiry_minutes: read_env("PENDING_PAYMENT_EXPIRY_MINUTES", 15)?,
                max_checkout_lines: read_env("MAX_CHECKOUT_LINES", 100)?,
                max_order_ugx_without_agent_confirmation: read_env(
                    "MAX_ORDER_UGX_WITHOUT_AGENT_CONFIRMATION",
                    0,
                )?,
            },
        })
    }
}


/// The Vercel-to-Render IP attestation key is shared only by server runtimes.
/// It must have at least 256 bits of high-entropy material.
fn parse_proxy_signing_key(
    app_env: &str,
    value: Option<String>,
) -> anyhow::Result<Option<SecretString>> {
    let key = value.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if let Some(key) = key {
        if key.len() < 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            anyhow::bail!("HYG_PROXY_SIGNING_KEY must be 64 hexadecimal characters");
        }
        return Ok(Some(SecretString::new(key.into())));
    }
    if app_env == "production" {
        anyhow::bail!("HYG_PROXY_SIGNING_KEY is required in production");
    }
    Ok(None)
}

/// Validate the database trust boundary before creating a pool.
/// Production/remote connections require an explicit opt-in and always use hygienic_app.
pub fn validate_database_url(raw: &str, allow_remote: bool) -> anyhow::Result<Url> {
    let parsed = Url::parse(raw)
        .map_err(|_| anyhow::anyhow!("DATABASE_URL is not a valid PostgreSQL URL"))?;
    if !matches!(parsed.scheme(), "postgres" | "postgresql") {
        anyhow::bail!("DATABASE_URL must use the PostgreSQL protocol");
    }
    let host = parsed.host_str().unwrap_or_default();
    let username = parsed.username();
    // Supavisor shared-pooler URLs use ROLE.PROJECT_REF as the username.
    // Restrict both forms to the dedicated hygienic_app runtime role.
    let valid_runtime_role = username == "hygienic_app"
        || (username
            .strip_prefix("hygienic_app.")
            .is_some_and(|project_ref| project_ref.len() == 20)
            && host.ends_with(".pooler.supabase.com"));
    if !valid_runtime_role {
        anyhow::bail!("DATABASE_URL must authenticate as hygienic_app (optionally with a Supabase pooler project suffix)");
    }
    if raw.contains("service_role") || username.contains("service_role") {
        anyhow::bail!("DATABASE_URL must not contain a Supabase service-role credential");
    }
    let local = matches!(host, "localhost" | "127.0.0.1" | "::1");
    if !local && !allow_remote {
        anyhow::bail!("remote DATABASE_URL is blocked; set HYGIENIC_ALLOW_REMOTE_DB=true only in a controlled deployment");
    }
    Ok(parsed)
}

fn read_bool_env(key: &str, default: bool) -> anyhow::Result<bool> {
    match std::env::var(key) {
        Ok(value) => match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            _ => anyhow::bail!("{key} must be true/false or 1/0"),
        },
        Err(_) => Ok(default),
    }
}

fn read_env<T>(key: &str, default: T) -> anyhow::Result<T>
where
    T: std::str::FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match std::env::var(key) {
        Ok(value) => Ok(value.parse()?),
        Err(_) => Ok(default),
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_proxy_signing_key, validate_database_url};

    #[test]
    fn production_requires_a_high_entropy_proxy_signing_key() {
        assert!(parse_proxy_signing_key("production", None).is_err());
        assert!(parse_proxy_signing_key("production", Some("too-short".into())).is_err());
        assert!(parse_proxy_signing_key(
            "production",
            Some("0123456789abcdef".repeat(4))
        ).is_ok());
        assert!(parse_proxy_signing_key("test", None).is_ok());
    }

    #[test]
    fn runtime_database_role_is_mandatory() {
        assert!(validate_database_url(
            "postgresql://postgres:secret@127.0.0.1:5432/postgres",
            true
        )
        .is_err());
        assert!(validate_database_url(
            "postgresql://service_role:secret@127.0.0.1:5432/postgres",
            true
        )
        .is_err());
        assert!(validate_database_url(
            "postgresql://hygienic_worker:secret@127.0.0.1:5432/postgres",
            true
        )
        .is_err());
    }

    #[test]
    fn remote_database_requires_explicit_opt_in() {
        let url = "postgresql://hygienic_app:secret@db.example.supabase.co:5432/postgres";
        assert!(validate_database_url(url, false).is_err());
        assert!(validate_database_url(url, true).is_ok());
    }

    #[test]
    fn supabase_session_pooler_accepts_only_the_runtime_role_with_project_suffix() {
        assert!(validate_database_url(
            "postgresql://hygienic_app.abcdefghijklmnopqrst:secret@aws-0-eu-west-2.pooler.supabase.com:5432/postgres",
            true
        )
        .is_ok());
        assert!(validate_database_url(
            "postgresql://postgres.abcdefghijklmnopqrst:secret@aws-0-eu-west-2.pooler.supabase.com:5432/postgres",
            true
        )
        .is_err());
        assert!(validate_database_url(
            "postgresql://hygienic_app.abcdefghijklmnopqrst:secret@db.example.com:5432/postgres",
            true
        )
        .is_err());
    }

    #[test]
    fn local_database_is_allowed_without_remote_opt_in() {
        assert!(validate_database_url(
            "postgresql://hygienic_app:secret@127.0.0.1:5432/postgres",
            false
        )
        .is_ok());
        assert!(validate_database_url(
            "postgresql://hygienic_app:secret@localhost:5432/postgres",
            false
        )
        .is_ok());
    }
}
