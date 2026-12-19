//! Access protection for HTTP operation (Docker): login page with session cookie and expiry.
//! Basic auth stays available for scripts (`curl -u`), but the browser never gets a dialog.
use crate::Api;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const COOKIE: &str = "abc_session";
const MAX_SESSIONS: usize = 100;

/// Credentials and lifetime of a sign-in.
#[derive(Clone)]
pub struct Credentials {
    pub user: String,
    pub password: String,
    /// Absolute lifetime of a session from sign-in (seconds).
    pub session_secs: u64,
}

pub(crate) struct Auth {
    cred: Credentials,
    sessions: Mutex<HashMap<String, Instant>>,
    api: Api,
}

type St = Arc<Auth>;

/// Comparison without early exit (no timing leak about length or position).
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    let mut d = a.len() ^ b.len();
    for i in 0..a.len().max(b.len()) {
        d |= (a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0)) as usize;
    }
    d == 0
}

impl Auth {
    fn check(&self, user: &str, pw: &str) -> bool {
        // Always run both comparisons (no hint whether the user name is right).
        let (u, p) = (ct_eq(user.as_bytes(), self.cred.user.as_bytes()), ct_eq(pw.as_bytes(), self.cred.password.as_bytes()));
        u & p
    }

    fn session_valid(&self, token: &str) -> bool {
        let mut s = self.sessions.lock().unwrap();
        match s.get(token) {
            Some(exp) if *exp > Instant::now() => true,
            Some(_) => {
                s.remove(token);
                false
            }
            None => false,
        }
    }

    fn new_session(&self) -> Option<String> {
        let mut raw = [0u8; 32];
        getrandom::getrandom(&mut raw).ok()?;
        let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();
        let mut s = self.sessions.lock().unwrap();
        let now = Instant::now();
        s.retain(|_, exp| *exp > now);
        if s.len() >= MAX_SESSIONS {
            // Evict the oldest session so the table cannot grow without limit.
            if let Some(oldest) = s.iter().min_by_key(|(_, e)| **e).map(|(k, _)| k.clone()) {
                s.remove(&oldest);
            }
        }
        s.insert(token.clone(), now + Duration::from_secs(self.cred.session_secs));
        Some(token)
    }
}

fn cookie_token(h: &HeaderMap) -> Option<String> {
    h.get(header::COOKIE)?.to_str().ok()?.split(';').find_map(|c| c.trim().strip_prefix(&format!("{COOKIE}=")).map(str::to_string))
}

fn basic_ok(a: &Auth, h: &HeaderMap) -> bool {
    h.get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Basic "))
        .and_then(|b| base64::engine::general_purpose::STANDARD.decode(b.trim()).ok())
        .and_then(|d| String::from_utf8(d).ok())
        .map_or(false, |g| {
            let (u, p) = g.split_once(':').unwrap_or(("", ""));
            a.check(u, p)
        })
}

fn authorized(a: &Auth, h: &HeaderMap) -> bool {
    cookie_token(h).map_or(false, |t| a.session_valid(&t)) || basic_ok(a, h)
}

fn secure(h: &HeaderMap) -> &'static str {
    // Behind an HTTPS reverse proxy the cookie must only be sent over HTTPS.
    if h.get("x-forwarded-proto").and_then(|v| v.to_str().ok()).map_or(false, |v| v.eq_ignore_ascii_case("https")) { "; Secure" } else { "" }
}

fn unauthorized(msg: &str) -> Response {
    (StatusCode::UNAUTHORIZED, Json(json!({ "error": msg }))).into_response()
}

async fn require_auth(State(a): State<St>, req: Request, next: Next) -> Response {
    if authorized(&a, req.headers()) {
        return next.run(req).await;
    }
    if req.headers().contains_key(header::AUTHORIZATION) {
        // Failed basic auth (scripts): slow down like the login.
        tracing::warn!("Sign-in rejected (basic): {} {}", req.method(), req.uri().path());
        tokio::time::sleep(Duration::from_millis(400)).await;
    }
    unauthorized("Not signed in or session expired")
}

async fn index(State(a): State<St>, headers: HeaderMap) -> Html<String> {
    if authorized(&a, &headers) {
        // Tells the UI that access protection is active (shows “Sign out”).
        Html(include_str!("../web/index.html").replacen("<body>", "<body>\n<script>window.ABC_AUTH = true;</script>", 1))
    } else {
        Html(include_str!("../web/login.html").to_string())
    }
}

#[derive(Deserialize)]
struct Login {
    user: String,
    password: String,
}

async fn login(State(a): State<St>, headers: HeaderMap, Json(b): Json<Login>) -> Response {
    if !a.check(&b.user, &b.password) {
        tracing::warn!("Sign-in failed (user {:?})", b.user);
        tokio::time::sleep(Duration::from_millis(400)).await; // slows down guessing
        return unauthorized("Wrong user or password");
    }
    let Some(token) = a.new_session() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({ "error": "Could not create a session" }))).into_response();
    };
    tracing::info!("Signed in: {} (session valid for {} s)", b.user, a.cred.session_secs);
    let cookie = format!("{COOKIE}={token}; Path=/; HttpOnly; SameSite=Strict; Max-Age={}{}", a.cred.session_secs, secure(&headers));
    ([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response()
}

async fn logout(State(a): State<St>, headers: HeaderMap) -> Response {
    if let Some(t) = cookie_token(&headers) {
        // Only a valid session may sign out – and signing out cancels running conversions.
        let valid = a.session_valid(&t);
        a.sessions.lock().unwrap().remove(&t);
        if valid {
            let n = a.api.cancel_all();
            tracing::info!("Signed out{}", if n > 0 { format!(" ({n} running conversion(s) cancelled)") } else { String::new() });
        }
    }
    let cookie = format!("{COOKIE}=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0{}", secure(&headers));
    ([(header::SET_COOKIE, cookie)], Json(json!({ "ok": true }))).into_response()
}

/// Router with sign-in: `/` shows login or app, `/auth/*` signs in/out, `/api/*` needs a valid session.
pub(crate) fn protected(api: Api, cred: Credentials, rpc: axum::routing::MethodRouter<Api>) -> Router {
    let a: St = Arc::new(Auth { cred, sessions: Mutex::new(HashMap::new()), api: api.clone() });
    let private = Router::new()
        .route("/api/:cmd", rpc)
        .with_state(api)
        .route_layer(axum::middleware::from_fn_with_state(a.clone(), require_auth));
    let public = Router::new().route("/", get(index)).route("/auth/login", post(login)).route("/auth/logout", post(logout)).with_state(a);
    private.merge(public)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router_with;
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;

    fn app(secs: u64) -> Router {
        router_with(None, Some(Credentials { user: "admin".into(), password: "secret".into(), session_secs: secs })).unwrap()
    }
    async fn send(r: &Router, method: &str, uri: &str, body: &str, extra: &[(&str, String)]) -> (StatusCode, HeaderMap, String) {
        let mut b = Request::builder().method(method).uri(uri).header(header::CONTENT_TYPE, "application/json");
        for (k, v) in extra {
            b = b.header(*k, v);
        }
        let resp = r.clone().oneshot(b.body(Body::from(body.to_string())).unwrap()).await.unwrap();
        let (st, h) = (resp.status(), resp.headers().clone());
        (st, h, String::from_utf8_lossy(&axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap()).to_string())
    }
    fn basic(user: &str, pw: &str) -> String {
        format!("Basic {}", base64::engine::general_purpose::STANDARD.encode(format!("{user}:{pw}")))
    }
    async fn do_login(r: &Router, user: &str, pw: &str) -> (StatusCode, Option<String>) {
        let (st, h, _) = send(r, "POST", "/auth/login", &json!({ "user": user, "password": pw }).to_string(), &[]).await;
        (st, h.get(header::SET_COOKIE).map(|c| c.to_str().unwrap().split(';').next().unwrap().to_string()))
    }
    async fn api(r: &Router, cookie: Option<&str>) -> StatusCode {
        let extra: Vec<(&str, String)> = cookie.map(|c| vec![("cookie", c.to_string())]).unwrap_or_default();
        send(r, "POST", "/api/browse", r#"{"path":"/"}"#, &extra).await.0
    }

    #[tokio::test]
    async fn login_flow() {
        let r = app(3600);
        // without sign-in: API locked (no browser dialog), start page shows the login
        let (st, h, _) = send(&r, "POST", "/api/browse", "{}", &[]).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED);
        assert!(h.get(header::WWW_AUTHENTICATE).is_none());
        let (st, _, body) = send(&r, "GET", "/", "", &[]).await;
        assert!(st == StatusCode::OK && body.contains("Sign in") && !body.contains("ABC_AUTH = true"));
        // wrong credentials
        for (u, p) in [("admin", "wrong"), ("other", "secret"), ("", "secret"), ("Admin", "secret"), ("admin", "secret1")] {
            let (st, cookie) = do_login(&r, u, p).await;
            assert_eq!(st, StatusCode::UNAUTHORIZED, "{u}/{p}");
            assert!(cookie.is_none());
        }
        // correct: cookie, start page shows the app, API open
        let (st, cookie) = do_login(&r, "admin", "secret").await;
        let cookie = cookie.expect("Cookie");
        assert_eq!(st, StatusCode::OK);
        assert_eq!(api(&r, Some(&cookie)).await, StatusCode::OK);
        let (_, _, body) = send(&r, "GET", "/", "", &[("cookie", cookie.clone())]).await;
        assert!(body.contains("ABC_AUTH = true") && body.contains("Audiobook Creator"));
        // forged cookie
        assert_eq!(api(&r, Some("abc_session=0000")).await, StatusCode::UNAUTHORIZED);
        // signing out invalidates the cookie
        let (_, h, _) = send(&r, "POST", "/auth/logout", "{}", &[("cookie", cookie.clone())]).await;
        assert!(h.get(header::SET_COOKIE).unwrap().to_str().unwrap().contains("Max-Age=0"));
        assert_eq!(api(&r, Some(&cookie)).await, StatusCode::UNAUTHORIZED);
    }

    /// Signing out cancels running conversions; without a valid session nothing happens; a second conversion to the same file is rejected.
    #[tokio::test]
    async fn logout_cancels_running_encode() {
        let dir = std::env::temp_dir().join(format!("abc-auth-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mp3 = dir.join("long.mp3").display().to_string();
        let ok = std::process::Command::new("ffmpeg").args(["-v", "error", "-y", "-f", "lavfi", "-i", "sine=d=7200:sample_rate=44100", "-ac", "1", &mp3]).status().unwrap().success();
        assert!(ok, "this test needs ffmpeg");
        let r = app(3600);
        let (_, cookie) = do_login(&r, "admin", "secret").await;
        let c = vec![("cookie", cookie.unwrap())];
        let (st, _, body) = send(&r, "POST", "/api/probe", &json!({ "paths": [mp3] }).to_string(), &c).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let files: serde_json::Value = serde_json::from_str(&body).unwrap();
        let proj = json!({ "files": files, "output": dir.join("out").display().to_string(), "metadata": { "title": "T" }, "settings": { "codec": "aac", "bitrate_kbps": 64 } }).to_string();
        let (st, _, body) = send(&r, "POST", "/api/encode", &proj, &c).await;
        assert_eq!(st, StatusCode::OK, "{body}");
        let id = serde_json::from_str::<serde_json::Value>(&body).unwrap()["id"].as_u64().unwrap();
        let state = |r: Router| async move {
            let (_, _, b) = send(&r, "POST", "/api/job", &json!({ "id": id }).to_string(), &[("authorization", basic("admin", "secret"))]).await;
            serde_json::from_str::<serde_json::Value>(&b).unwrap()["state"].as_str().unwrap().to_string()
        };
        assert_eq!(state(r.clone()).await, "running");
        // second start on the same output file: rejected
        let (st, _, body) = send(&r, "POST", "/api/encode", &proj, &c).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(body.contains("already running"), "{body}");
        // signing out without a valid session (wrong cookie, none at all) cancels nothing
        send(&r, "POST", "/auth/logout", "{}", &[("cookie", "abc_session=wrong".to_string())]).await;
        send(&r, "POST", "/auth/logout", "{}", &[]).await;
        assert_eq!(state(r.clone()).await, "running");
        // real sign-out: the job is cancelled
        send(&r, "POST", "/auth/logout", "{}", &c).await;
        let mut last = String::new();
        for _ in 0..50 {
            last = state(r.clone()).await;
            if last != "running" { break; }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
        assert_eq!(last, "cancelled", "signing out must cancel the conversion");
        assert!(!dir.join("out.m4b.part").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn session_expires() {
        let r = app(1);
        let (_, cookie) = do_login(&r, "admin", "secret").await;
        let cookie = cookie.unwrap();
        assert_eq!(api(&r, Some(&cookie)).await, StatusCode::OK);
        tokio::time::sleep(Duration::from_millis(1300)).await;
        assert_eq!(api(&r, Some(&cookie)).await, StatusCode::UNAUTHORIZED, "session must have expired");
    }

    #[tokio::test]
    async fn basic_for_scripts_and_secure_cookie() {
        let r = app(3600);
        let ok = |a: String| async { send(&app(3600), "POST", "/api/browse", r#"{"path":"/"}"#, &[("authorization", a)]).await.0 };
        assert_eq!(ok(basic("admin", "secret")).await, StatusCode::OK);
        assert_eq!(ok(basic("admin", "wrong")).await, StatusCode::UNAUTHORIZED);
        assert_eq!(ok(basic("x", "secret")).await, StatusCode::UNAUTHORIZED);
        let (_, h, _) = send(&r, "POST", "/auth/login", r#"{"user":"admin","password":"secret"}"#, &[("x-forwarded-proto", "https".into())]).await;
        let c = h.get(header::SET_COOKIE).unwrap().to_str().unwrap().to_string();
        assert!(c.contains("HttpOnly") && c.contains("SameSite=Strict") && c.contains("Secure") && c.contains("Max-Age=3600"), "{c}");
    }

    #[tokio::test]
    async fn open_without_password() {
        for creds in [None, Some(Credentials { user: "admin".into(), password: String::new(), session_secs: 60 })] {
            let r = router_with(None, creds).unwrap();
            assert_eq!(api(&r, None).await, StatusCode::OK);
            let (_, _, body) = send(&r, "GET", "/", "", &[]).await;
            assert!(body.contains("Audiobook Creator") && !body.contains("ABC_AUTH = true"));
        }
    }
}
