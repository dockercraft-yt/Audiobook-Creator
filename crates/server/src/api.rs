//! Transport-independent program logic: one dispatcher `Api::call(command, args)`.
//! Docker uses it over HTTP (`lib.rs`), the desktop app directly through a Tauri command.
use anyhow::{anyhow, bail, Result};
use audiobook_core::{chapters, encode, model::*, online, probe};
use base64::Engine;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::cmp::Ordering as Ord_;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

const AUDIO: &[&str] = &["mp3", "m4a", "m4b", "mp4", "aac", "flac", "ogg", "opus", "wav", "wma"];
const IMAGE: &[&str] = &["jpg", "jpeg", "png"];

#[derive(Serialize, Clone)]
struct Job {
    state: &'static str, // running | done | error | cancelled
    progress: f64,
    error: Option<String>,
    output: String,
    #[serde(skip)]
    cancel: Arc<AtomicBool>,
}

#[derive(Default)]
struct App {
    jobs: Mutex<HashMap<u64, Job>>,
    next: AtomicU64,
    root: Option<PathBuf>,
    covers: PathBuf,
}

fn ext(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase()
}

/// Natural sort order: "2" < "10", ignoring case.
fn natural(a: &str, b: &str) -> Ord_ {
    let chunks = |s: &str| {
        let mut v: Vec<(bool, String)> = Vec::new();
        for c in s.to_lowercase().chars() {
            let d = c.is_ascii_digit();
            match v.last_mut() {
                Some((ld, t)) if *ld == d => t.push(c),
                _ => v.push((d, c.to_string())),
            }
        }
        v
    };
    let (x, y) = (chunks(a), chunks(b));
    for (p, q) in x.iter().zip(y.iter()) {
        let o = if p.0 && q.0 {
            let (n, m) = (p.1.trim_start_matches('0'), q.1.trim_start_matches('0'));
            n.len().cmp(&m.len()).then_with(|| n.cmp(m))
        } else {
            p.1.cmp(&q.1)
        };
        if o != Ord_::Equal {
            return o;
        }
    }
    x.len().cmp(&y.len())
}

fn check(app: &App, p: &str) -> anyhow::Result<PathBuf> {
    let path = PathBuf::from(p);
    // Downloaded covers are in the cache folder and are always allowed.
    if path.parent() == Some(app.covers.as_path()) && !p.contains("..") {
        return Ok(path);
    }
    if let Some(root) = &app.root {
        // Canonicalize the part that exists (output files do not exist yet).
        let base = if path.exists() { path.clone() } else { path.parent().map(Path::to_path_buf).unwrap_or_default() };
        let c = base.canonicalize()?;
        if !c.starts_with(root) {
            anyhow::bail!("Path is outside of {}", root.display());
        }
    }
    Ok(path)
}

fn collect_audio(p: &Path, out: &mut Vec<String>) {
    if p.is_dir() {
        if let Ok(rd) = std::fs::read_dir(p) {
            let mut v: Vec<_> = rd.filter_map(Result::ok).map(|e| e.path()).filter(|p| !p.file_name().map_or(false, |n| n.to_string_lossy().starts_with('.'))).collect();
            v.sort_by(|a, b| natural(&a.to_string_lossy(), &b.to_string_lossy()));
            v.iter().for_each(|c| collect_audio(c, out));
        }
    } else if AUDIO.contains(&ext(p).as_str()) {
        out.push(p.display().to_string());
    }
}


fn de<T: DeserializeOwned>(v: Value) -> Result<T> {
    serde_json::from_value(v).map_err(|e| anyhow!("Invalid parameters: {e}"))
}

#[derive(Clone)]
pub struct Api(Arc<App>);

impl Api {
    /// `root` restricts file access to one folder (Docker); `None` = unrestricted (desktop).
    pub fn new(root: Option<PathBuf>) -> Result<Api> {
        let root = root.map(|r| r.canonicalize()).transpose()?;
        let covers = std::env::temp_dir().join(format!("abc-covers-{}", std::process::id()));
        std::fs::create_dir_all(&covers)?;
        Ok(Api(Arc::new(App { root, covers, ..Default::default() })))
    }

    /// Cancels all running conversions (e.g. on sign-out). Returns how many.
    pub fn cancel_all(&self) -> usize {
        let jobs = self.0.jobs.lock().unwrap();
        let mut n = 0;
        for (id, j) in jobs.iter().filter(|(_, j)| j.state == "running") {
            j.cancel.store(true, Ordering::Relaxed);
            tracing::info!("Job {id}: cancel requested");
            n += 1;
        }
        n
    }

    pub async fn call(&self, cmd: &str, args: Value) -> Result<Value> {
        let a = &self.0;
        let args = if args.is_null() { json!({}) } else { args };
        let r = match cmd {
            "browse" => browse(a, de(args)?),
            "probe" => probe_files(a, de(args)?).await,
            "chapters_files" => chapters_files(de(args)?),
            "chapters_import" => chapters_import(a, de(args)?).await,
            "cover_data" => cover_data(a, de(args)?),
            "online_search" => online_search(de(args)?).await,
            "online_book" => online_book(de(args)?).await,
            "online_cover" => online_cover(a, de(args)?).await,
            "encode" => start_encode(a, de(args)?).await,
            "job" => job(a, de(args)?),
            "cancel" => cancel(a, de(args)?),
            _ => Err(anyhow!("Unknown command {cmd}")),
        };
        if let Err(e) = &r {
            tracing::warn!("API error ({cmd}): {e:#}");
        }
        r
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PathArg {
    path: Option<String>,
}

fn browse(app: &App, q: PathArg) -> Result<Value> {
    let default = app.root.clone().unwrap_or_else(|| std::env::var("HOME").map(PathBuf::from).unwrap_or("/".into()));
    let dir = match q.path.filter(|p| !p.is_empty()) {
        Some(p) => check(app, &p)?,
        None => default,
    };
    let dir = dir.canonicalize()?;
    let mut entries: Vec<_> = std::fs::read_dir(&dir)?
        .filter_map(Result::ok)
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .map(|e| {
            let p = e.path();
            let is_dir = p.is_dir();
            let x = ext(&p);
            let kind = if is_dir { "dir" } else if AUDIO.contains(&x.as_str()) { "audio" } else if IMAGE.contains(&x.as_str()) { "image" } else if matches!(x.as_str(), "cue" | "txt") { "chapters" } else { "other" };
            (e.file_name().to_string_lossy().to_string(), p.display().to_string(), kind)
        })
        .collect();
    entries.sort_by(|a, b| (a.2 != "dir").cmp(&(b.2 != "dir")).then_with(|| natural(&a.0, &b.0)));
    let parent = dir.parent().filter(|p| app.root.as_ref().map_or(true, |r| p.starts_with(r))).map(|p| p.display().to_string());
    Ok(json!({
        "path": dir.display().to_string(),
        "parent": parent,
        "entries": entries.into_iter().map(|(n, p, k)| json!({"name": n, "path": p, "kind": k})).collect::<Vec<_>>(),
    }))
}

#[derive(Deserialize)]
struct Paths {
    paths: Vec<String>,
}

async fn probe_files(app: &App, b: Paths) -> Result<Value> {
    tracing::info!("Reading sources: {} path(s)", b.paths.len());
    let mut list = Vec::new();
    for p in &b.paths {
        collect_audio(&check(app, p)?, &mut list);
    }
    tracing::info!("{} audio file(s) found", list.len());
    let files = tokio::task::spawn_blocking(move || list.iter().map(|p| probe::probe_file(p)).collect::<Result<Vec<_>>>()).await??;
    Ok(serde_json::to_value(files)?)
}

#[derive(Deserialize)]
struct FromFiles {
    files: Vec<SourceFile>,
    #[serde(default)]
    use_tags: bool,
    /// Word for generated chapter titles in the language of the UI ("Chapter", "Kapitel").
    chapter_label: Option<String>,
}
/// Default word for generated chapter titles.
fn label(l: &Option<String>) -> &str {
    l.as_deref().filter(|l| !l.trim().is_empty()).unwrap_or("Chapter")
}

fn chapters_files(b: FromFiles) -> Result<Value> {
    Ok(serde_json::to_value(chapters::from_files(&b.files, b.use_tags, label(&b.chapter_label)))?)
}

#[derive(Deserialize)]
struct Import {
    /// "cue" | "text" | "media"
    kind: String,
    /// Content (cue/text) or path (media, or a cue/text file if `path` is set)
    content: Option<String>,
    path: Option<String>,
    total: f64,
    chapter_label: Option<String>,
}
async fn chapters_import(app: &App, b: Import) -> Result<Value> {
    let text = || -> Result<String> {
        match (&b.content, &b.path) {
            (Some(c), _) => Ok(c.clone()),
            (None, Some(p)) => Ok(String::from_utf8_lossy(&std::fs::read(check(app, p)?)?).to_string()),
            _ => bail!("Neither content nor path given"),
        }
    };
    let starts = match b.kind.as_str() {
        "cue" => chapters::parse_cue(&text()?, label(&b.chapter_label)),
        "text" => chapters::parse_text(&text()?, label(&b.chapter_label)),
        "media" => {
            let p = check(app, b.path.as_deref().unwrap_or(""))?.display().to_string();
            let word = label(&b.chapter_label).to_string();
            tokio::task::spawn_blocking(move || probe::probe_chapters(&p, &word)).await??
        }
        k => bail!("Unknown import type {k}"),
    };
    tracing::info!("Chapter import ({}): {} chapters", b.kind, starts.len());
    if starts.is_empty() {
        bail!("No chapters found");
    }
    Ok(serde_json::to_value(chapters::finalize(starts, b.total))?)
}

/// Image as a data URL for the preview (works in browser and Tauri without the webview reading files).
fn cover_data(app: &App, q: PathArg) -> Result<Value> {
    let p = check(app, q.path.as_deref().unwrap_or(""))?;
    let ct = match ext(&p).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        _ => bail!("Not an image"),
    };
    if std::fs::metadata(&p)?.len() > 20 << 20 {
        bail!("Image is larger than 20 MB");
    }
    Ok(json!({ "data_url": format!("data:{ct};base64,{}", base64::engine::general_purpose::STANDARD.encode(std::fs::read(p)?)) }))
}

#[derive(Deserialize)]
struct SearchQ {
    q: String,
    region: Option<String>,
}
async fn online_search(q: SearchQ) -> Result<Value> {
    let region = q.region.unwrap_or_else(|| "de".into());
    tracing::info!("Online search ({region}): {:?}", q.q);
    Ok(serde_json::to_value(tokio::task::spawn_blocking(move || online::search(&q.q, &region)).await??)?)
}

#[derive(Deserialize)]
struct BookQ {
    asin: String,
    region: Option<String>,
}
async fn online_book(q: BookQ) -> Result<Value> {
    let region = q.region.unwrap_or_else(|| "de".into());
    tracing::info!("Online book {} ({region})", q.asin);
    Ok(serde_json::to_value(tokio::task::spawn_blocking(move || online::book(&q.asin, &region)).await??)?)
}

#[derive(Deserialize)]
struct CoverDl {
    url: String,
}
async fn online_cover(app: &App, b: CoverDl) -> Result<Value> {
    tracing::info!("Loading cover: {}", b.url);
    let dir = app.covers.clone();
    let path = tokio::task::spawn_blocking(move || online::download_cover(&b.url, &dir)).await??;
    Ok(json!({ "path": path }))
}

async fn start_encode(app: &Arc<App>, mut p: Project) -> Result<Value> {
    let mut out = check(app, p.output.trim())?;
    if out.extension().map_or(true, |e| !e.eq_ignore_ascii_case("m4b")) {
        out.set_extension("m4b");
    }
    p.output = out.display().to_string();
    let cancel = Arc::new(AtomicBool::new(false));
    let id = {
        let mut jobs = app.jobs.lock().unwrap();
        // Two jobs writing the same file at once would fight over the .part file.
        if jobs.values().any(|j| j.state == "running" && j.output == p.output) {
            bail!("A job is already running for this output file");
        }
        let id = app.next.fetch_add(1, Ordering::Relaxed) + 1;
        jobs.insert(id, Job { state: "running", progress: 0.0, error: None, output: p.output.clone(), cancel: cancel.clone() });
        id
    };
    tracing::info!("Job {id} started: {}", p.output);
    let a = app.clone();
    tokio::task::spawn_blocking(move || {
        let res = encode::encode(&p, &mut |x| { if let Some(j) = a.jobs.lock().unwrap().get_mut(&id) { j.progress = x; } }, &cancel);
        let mut jobs = a.jobs.lock().unwrap();
        if let Some(j) = jobs.get_mut(&id) {
            match res {
                Ok(()) => { j.state = "done"; tracing::info!("Job {id} done"); }
                Err(e) if cancel.load(Ordering::Relaxed) => { j.state = "cancelled"; j.error = Some(e.to_string()); tracing::info!("Job {id} cancelled"); }
                Err(e) => { j.state = "error"; j.error = Some(format!("{e:#}")); tracing::error!("Job {id} failed: {e:#}"); }
            }
        }
    });
    Ok(json!({ "id": id }))
}

#[derive(Deserialize)]
struct IdArg {
    id: u64,
}
fn job(app: &App, a: IdArg) -> Result<Value> {
    let j = app.jobs.lock().unwrap().get(&a.id).cloned().ok_or_else(|| anyhow!("Unknown job {}", a.id))?;
    Ok(serde_json::to_value(j)?)
}
fn cancel(app: &App, a: IdArg) -> Result<Value> {
    tracing::info!("Job {}: cancel requested", a.id);
    app.jobs.lock().unwrap().get(&a.id).ok_or_else(|| anyhow!("Unknown job {}", a.id))?.cancel.store(true, Ordering::Relaxed);
    Ok(json!({}))
}
