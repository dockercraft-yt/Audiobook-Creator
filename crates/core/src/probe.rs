use crate::model::SourceFile;
use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::collections::HashMap;

pub fn ffprobe_bin() -> String {
    std::env::var("ABC_FFPROBE").unwrap_or_else(|_| "ffprobe".into())
}

fn run(path: &str) -> Result<Value> {
    tracing::debug!("ffprobe {path}");
    let out = crate::command(ffprobe_bin())
        .args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams", "-show_chapters", "--", path])
        .output()
        .context("ffprobe konnte nicht gestartet werden")?;
    if !out.status.success() {
        bail!("ffprobe fehlgeschlagen für {path}: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

fn tags(v: &Value) -> HashMap<String, String> {
    v.get("tags")
        .and_then(|t| t.as_object())
        .map(|o| o.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.to_lowercase(), s.to_string()))).collect())
        .unwrap_or_default()
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

pub fn probe_file(path: &str) -> Result<SourceFile> {
    let j = run(path)?;
    let audio = j["streams"]
        .as_array()
        .and_then(|s| s.iter().find(|s| s["codec_type"] == "audio"))
        .with_context(|| format!("Keine Audiospur in {path}"))?;
    let fmt = &j["format"];
    let duration = num(&fmt["duration"]).or_else(|| num(&audio["duration"])).unwrap_or(0.0);
    Ok(SourceFile {
        path: path.to_string(),
        duration,
        title: tags(fmt).get("title").filter(|t| !t.trim().is_empty()).cloned(),
        codec: audio["codec_name"].as_str().unwrap_or("").to_string(),
        bitrate: num(&audio["bit_rate"]).or_else(|| num(&fmt["bit_rate"])).map(|b| b as u64),
        channels: audio["channels"].as_u64().unwrap_or(0) as u32,
        sample_rate: num(&audio["sample_rate"]).unwrap_or(0.0) as u32,
    })
}

/// Vorhandene Kapitel einer Mediendatei (z. B. m4b): (Start in Sekunden, Titel).
pub fn probe_chapters(path: &str) -> Result<Vec<(f64, String)>> {
    let j = run(path)?;
    Ok(j["chapters"]
        .as_array()
        .map(|a| {
            a.iter()
                .enumerate()
                .map(|(i, c)| {
                    let title = tags(c).get("title").cloned().unwrap_or_else(|| format!("Kapitel {}", i + 1));
                    (num(&c["start_time"]).unwrap_or(0.0), title)
                })
                .collect()
        })
        .unwrap_or_default())
}
