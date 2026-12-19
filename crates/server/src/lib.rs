//! Server shell: HTTP access (Docker) to the transport-independent dispatcher in `api.rs`.
mod api;
mod auth;
pub use api::Api;
pub use auth::Credentials;

use axum::extract::{Path as AxPath, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use audiobook_core::{encode, probe};

/// `POST /api/<command>` with a JSON body. (Requiring JSON also protects against form requests from other websites.)
async fn rpc(State(api): State<Api>, AxPath(cmd): AxPath<String>, Json(args): Json<Value>) -> Response {
    match api.call(&cmd, args).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": format!("{e:#}") }))).into_response(),
    }
}

/// Builds the router. `root` restricts file access to one folder (Docker); `None` = unrestricted.
pub fn router(root: Option<PathBuf>) -> anyhow::Result<Router> {
    router_with(root, None)
}

/// Like [`router`], optionally with access protection (login page with session, see `auth.rs`).
pub fn router_with(root: Option<PathBuf>, auth: Option<Credentials>) -> anyhow::Result<Router> {
    let api = Api::new(root)?;
    let router = match auth.filter(|c| !c.password.is_empty()) {
        Some(cred) => auth::protected(api, cred, post(rpc)),
        None => Router::new().route("/", get(|| async { Html(include_str!("../web/index.html")) })).route("/api/:cmd", post(rpc)).with_state(api),
    };
    Ok(router.layer(
        tower_http::trace::TraceLayer::new_for_http()
            .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::DEBUG))
            .on_response(tower_http::trace::DefaultOnResponse::new().level(tracing::Level::DEBUG)),
    ))
}

/// Evaluates `ABC_AUTH`: `off`, `false`, `no`, `0` (also German `aus`, `nein`) switch the login off (anything else = on).
pub fn auth_disabled(value: Option<&str>) -> bool {
    value.map_or(false, |v| matches!(v.trim().to_lowercase().as_str(), "off" | "false" | "no" | "0" | "aus" | "nein"))
}

#[cfg(test)]
mod switch_tests {
    use super::auth_disabled;

    #[test]
    fn auth_switch() {
        for v in ["off", "OFF", " false ", "no", "0", "aus", "Nein"] {
            assert!(auth_disabled(Some(v)), "{v}");
        }
        for v in ["on", "true", "1", "", "yes", "anything"] {
            assert!(!auth_disabled(Some(v)), "{v}");
        }
        assert!(!auth_disabled(None));
    }
}

pub async fn serve(listener: tokio::net::TcpListener, router: Router) -> anyhow::Result<()> {
    axum::serve(listener, router).await?;
    Ok(())
}

/// Sets up logging: stderr plus an optional log file. Level via `ABC_LOG` (e.g. `debug`, `audiobook_core=debug`).
/// A log file over 5 MB is moved to `<name>.old` at start.
pub fn init_logging(file: Option<&Path>) {
    use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};
    let filter = EnvFilter::try_from_env("ABC_LOG").unwrap_or_else(|_| EnvFilter::new("info"));
    let file_layer = file.and_then(|p| {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if std::fs::metadata(p).map_or(false, |m| m.len() > 5 << 20) {
            let _ = std::fs::rename(p, p.with_extension("log.old"));
        }
        match std::fs::OpenOptions::new().create(true).append(true).open(p) {
            Ok(f) => Some(tracing_subscriber::fmt::layer().with_ansi(false).with_writer(Arc::new(f))),
            Err(e) => {
                eprintln!("Log file {} not usable: {e}", p.display());
                None
            }
        }
    });
    let _ = tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
        .with(file_layer)
        .try_init();
    tracing::info!(
        "Audiobook Creator {} started (ffmpeg: {}, ffprobe: {})",
        env!("CARGO_PKG_VERSION"), encode::ffmpeg_bin(), probe::ffprobe_bin()
    );
}
