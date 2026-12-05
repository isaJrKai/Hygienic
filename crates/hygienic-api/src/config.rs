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
    pub jwt_secret: SecretString,
    pub jwt_audience: Option<String>,
    pub jwt_issuer: Option<String>,
}
#[derive(Clone, Debug)]
pub struct SecuritySettings {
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
        let jwt_secret_raw = std::env::var("SUPABASE_JWT_SECRET")
            .map_err(|_| anyhow::anyhow!("SUPABASE_JWT_SECRET is required"))?;
        let jwt_secret = SecretString::new(jwt_secret_raw.into());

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

/// Validate the database trust boundary before creating a pool.
/// Production/remote connections require an explicit opt-in and always use hygienic_app.
pub fn validate_database_url(raw: &str, allow_remote: bool) -> anyhow::Result<Url> {
    let parsed = Url::parse(raw)
        .map_err(|_| anyhow::anyhow!("DATABASE_URL is not a valid PostgreSQL URL"))?;
    if !matches!(parsed.scheme(), "postgres" | "postgresql") {
        anyhow::bail!("DATABASE_URL must use the PostgreSQL protocol");
    }
    if parsed.username() != "hygienic_app" {
        anyhow::bail!("DATABASE_URL must authenticate as hygienic_app");
    }
    if raw.contains("service_role") || parsed.username().contains("service_role") {
        anyhow::bail!("DATABASE_URL must not contain a Supabase service-role credential");
    }

    let host = parsed.host_str().unwrap_or_default();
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
    use super::validate_database_url;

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
