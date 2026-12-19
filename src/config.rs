#[derive(Clone, Debug)]
pub struct Config {
    pub admin_password: String,
    pub database_path: String,
    pub bind_addr: String,
    pub default_country_code: Option<String>,
    pub public_origin: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let admin_password = std::env::var("ADMIN_PASSWORD")
            .ok()
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "ADMIN_PASSWORD environment variable must be set and non-empty".to_string())?;

        let database_path = std::env::var("DATABASE_PATH")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "golden_ticket.db".to_string());

        let bind_addr = std::env::var("BIND_ADDR")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "0.0.0.0:3000".to_string());

        let default_country_code = std::env::var("DEFAULT_COUNTRY_CODE")
            .ok()
            .map(|s| s.chars().filter(|c| c.is_ascii_digit()).collect::<String>())
            .filter(|s| !s.is_empty());

        let public_origin = std::env::var("PUBLIC_ORIGIN")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());

        Ok(Self {
            admin_password,
            database_path,
            bind_addr,
            default_country_code,
            public_origin,
        })
    }
}
