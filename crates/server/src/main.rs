/// Password from `ABC_PASSWORD_FILE` (e.g. a Docker secret) or `ABC_PASSWORD`.
fn password() -> anyhow::Result<Option<String>> {
    if let Some(f) = std::env::var_os("ABC_PASSWORD_FILE") {
        let p = std::fs::read_to_string(&f).map_err(|e| anyhow::anyhow!("Cannot read ABC_PASSWORD_FILE: {e}"))?;
        return Ok(Some(p.trim().to_string()).filter(|p| !p.is_empty()));
    }
    Ok(std::env::var("ABC_PASSWORD").ok().filter(|p| !p.is_empty()))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    audiobook_server::init_logging(std::env::var_os("ABC_LOG_FILE").map(std::path::PathBuf::from).as_deref());
    let root = std::env::var("ABC_ROOT").ok().map(std::path::PathBuf::from);
    let bind = std::env::var("ABC_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let auth_off = audiobook_server::auth_disabled(std::env::var("ABC_AUTH").ok().as_deref());
    let password = if auth_off { None } else { password()? };
    let local = bind.starts_with("127.") || bind.starts_with("localhost") || bind.starts_with("[::1]");
    match (&password, local) {
        (Some(_), _) => tracing::info!("Access protection active (login page, sessions expire after ABC_SESSION_HOURS, default 12)"),
        (None, true) => tracing::info!("Login {} (reachable locally only)", if auth_off { "disabled (ABC_AUTH=off)" } else { "not set up, no password" }),
        (None, false) if auth_off => tracing::warn!("Login is disabled (ABC_AUTH=off) and the server is reachable over the network! Anyone on the network can read and write files."),
        (None, false) => tracing::warn!("No password set, but the server is reachable over the network! Set ABC_PASSWORD or ABC_PASSWORD_FILE (or ABC_AUTH=off on purpose)."),
    }
    let user = std::env::var("ABC_USER").ok().filter(|u| !u.is_empty()).unwrap_or_else(|| "admin".into());
    let hours: f64 = std::env::var("ABC_SESSION_HOURS").ok().and_then(|h| h.parse().ok()).filter(|h: &f64| *h > 0.0).unwrap_or(12.0);
    let session_secs = (hours * 3600.0) as u64;
    let credentials = password.map(|password| audiobook_server::Credentials { user: user.clone(), password, session_secs });
    let router = audiobook_server::router_with(root, credentials)?;
    tracing::info!("Server listening on http://{bind} (ABC_ROOT: {:?})", std::env::var("ABC_ROOT").ok());
    audiobook_server::serve(tokio::net::TcpListener::bind(&bind).await?, router).await
}
