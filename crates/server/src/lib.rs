//! Server-Hülle: HTTP-Zugriff (Docker) auf den transportunabhängigen Verteiler in `api.rs`.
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

/// `POST /api/<befehl>` mit JSON-Körper. (JSON-Pflicht schützt zusätzlich vor Formular-Anfragen fremder Webseiten.)
async fn rpc(State(api): State<Api>, AxPath(cmd): AxPath<String>, Json(args): Json<Value>) -> Response {
    match api.call(&cmd, args).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({ "error": format!("{e:#}") }))).into_response(),
    }
}

/// Baut den Router. `root` beschränkt Dateizugriffe auf einen Ordner (Docker); `None` = unbeschränkt.
pub fn router(root: Option<PathBuf>) -> anyhow::Result<Router> {
    router_with(root, None)
}

/// Wie [`router`], optional mit Zugangsschutz (Anmeldeseite mit Sitzung, siehe `auth.rs`).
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

/// Wertet `ABC_AUTH` aus: `off`, `false`, `no`, `0` oder `aus` schalten den Login komplett ab (alles andere = an).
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
        for v in ["on", "true", "1", "", "ja", "irgendwas"] {
            assert!(!auth_disabled(Some(v)), "{v}");
        }
        assert!(!auth_disabled(None));
    }
}

pub async fn serve(listener: tokio::net::TcpListener, router: Router) -> anyhow::Result<()> {
    axum::serve(listener, router).await?;
    Ok(())
}

/// Logging einrichten: stderr plus optional Logdatei. Pegel über `ABC_LOG` (z. B. `debug`, `audiobook_core=debug`).
/// Eine Logdatei über 5 MB wird beim Start nach `<name>.old` verschoben.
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
                eprintln!("Logdatei {} nicht nutzbar: {e}", p.display());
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
        "Audiobook Creator {} gestartet (ffmpeg: {}, ffprobe: {})",
        env!("CARGO_PKG_VERSION"), encode::ffmpeg_bin(), probe::ffprobe_bin()
    );
}
