use crate::chapters::{finalize, from_files, to_ffmetadata};
use crate::model::{Codec, Metadata, Project};
use anyhow::{bail, Context, Result};
use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn ffmpeg_bin() -> String {
    std::env::var("ABC_FFMPEG").unwrap_or_else(|_| "ffmpeg".into())
}

/// Tags for the target file. Series: show (tvsh) + grouping ("Series #N") + track (N/total).
pub fn tags(m: &Metadata) -> Vec<(String, String)> {
    let mut t: Vec<(String, String)> = Vec::new();
    let mut add = |k: &str, v: &str| {
        if !v.trim().is_empty() {
            t.push((k.to_string(), v.trim().to_string()));
        }
    };
    add("title", &m.title);
    add("album", &m.title);
    add("artist", &m.author);
    add("album_artist", &m.author);
    add("composer", &m.narrator);
    add("genre", if m.genre.trim().is_empty() { "Audiobook" } else { &m.genre });
    add("date", &m.year);
    add("comment", &m.description);
    add("media_type", "2");
    if !m.series.trim().is_empty() {
        add("show", &m.series);
        let g = if m.series_part.trim().is_empty() { m.series.clone() } else { format!("{} #{}", m.series.trim(), m.series_part.trim()) };
        add("grouping", &g);
        if let Ok(p) = m.series_part.trim().parse::<u32>() {
            let tr = match m.series_total {
                Some(n) => format!("{p}/{n}"),
                None => p.to_string(),
            };
            add("track", &tr);
        }
    }
    t
}

fn valid_opus_rate(r: u32) -> bool {
    matches!(r, 8000 | 12000 | 16000 | 24000 | 48000)
}

/// Builds the FFmpeg arguments. `list`/`meta` are the helper files already written.
pub fn build_args(p: &Project, list: &Path, meta: &Path, out: &Path) -> Result<Vec<String>> {
    if p.files.is_empty() {
        bail!("No source files");
    }
    let s = &p.settings;
    let first = &p.files[0];
    let same = p.files.iter().all(|f| f.codec == first.codec && f.sample_rate == first.sample_rate && f.channels == first.channels);
    if s.codec == Codec::Copy {
        if !same {
            bail!("Copy mode needs source files with the same codec, sample rate and channel count");
        }
        if first.codec != "aac" && first.codec != "opus" {
            bail!("Copy mode supports only AAC and Opus sources (source: {})", first.codec);
        }
    }
    let mut a: Vec<String> = ["-hide_banner", "-y", "-nostdin", "-progress", "pipe:1", "-nostats"].map(String::from).to_vec();
    let mut idx;
    if same {
        a.extend(["-f", "concat", "-safe", "0", "-i"].map(String::from));
        a.push(list.display().to_string());
        idx = 1;
    } else {
        for f in &p.files {
            a.extend(["-i".to_string(), f.path.clone()]);
        }
        idx = p.files.len();
    }
    a.extend(["-i".to_string(), meta.display().to_string()]);
    let meta_idx = idx;
    idx += 1;
    let cover_idx = idx;
    if let Some(c) = &p.cover {
        let ext = Path::new(c).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png") {
            bail!("Cover must be JPG or PNG");
        }
        a.extend(["-i".to_string(), c.clone()]);
    }

    let channels = s.channels.or_else(|| if p.files.iter().any(|f| f.channels >= 2) { Some(2) } else { Some(1) });
    let rate = match s.codec {
        Codec::Opus => Some(s.sample_rate.filter(|r| valid_opus_rate(*r)).unwrap_or(48000)),
        _ => s.sample_rate,
    };
    if same {
        a.extend(["-map", "0:a:0"].map(String::from));
    } else {
        let sr = rate.unwrap_or(first.sample_rate.max(8000));
        let layout = if channels == Some(1) { "mono" } else { "stereo" };
        let n = p.files.len();
        let mut f = String::new();
        for i in 0..n {
            f += &format!("[{i}:a:0]aresample={sr},aformat=channel_layouts={layout}[a{i}];");
        }
        for i in 0..n {
            f += &format!("[a{i}]");
        }
        f += &format!("concat=n={n}:v=0:a=1[a]");
        a.extend(["-filter_complex".to_string(), f, "-map".to_string(), "[a]".to_string()]);
    }
    if p.cover.is_some() {
        a.extend(["-map".to_string(), format!("{cover_idx}:v:0"), "-c:v".into(), "copy".into(), "-disposition:v:0".into(), "attached_pic".into()]);
    }
    a.extend(["-map_metadata".to_string(), meta_idx.to_string(), "-map_chapters".to_string(), meta_idx.to_string()]);
    match s.codec {
        Codec::Copy => a.extend(["-c:a", "copy"].map(String::from)),
        Codec::Aac => a.extend(["-c:a".to_string(), "aac".into(), "-b:a".into(), format!("{}k", s.bitrate_kbps)]),
        Codec::Opus => a.extend(["-c:a".to_string(), "libopus".into(), "-b:a".into(), format!("{}k", s.bitrate_kbps), "-vbr".into(), "on".into()]),
    }
    if s.codec != Codec::Copy {
        if let Some(c) = channels {
            a.extend(["-ac".to_string(), c.to_string()]);
        }
        if let Some(r) = rate {
            a.extend(["-ar".to_string(), r.to_string()]);
        }
    }
    // The ipod muxer creates real M4B files (brand "M4B "), but does not support Opus.
    let aac_out = s.codec == Codec::Aac || (s.codec == Codec::Copy && first.codec == "aac");
    // Note: "+use_metadata_tags" would allow freeform tags, but makes FFmpeg drop the cover;
    // series/series-part/asin are therefore written afterwards by write_extra_tags().
    a.extend(["-movflags", "+faststart", "-f", if aac_out { "ipod" } else { "mp4" }].map(String::from));
    if aac_out {
        a.extend(["-brand", "M4B "].map(String::from));
    }
    a.push(out.display().to_string());
    Ok(a)
}

/// Writes the tags FFmpeg cannot write (together with a cover):
/// freeform tags `series`/`series-part`/`asin` (Audiobookshelf and others) and the movement atoms
/// (©mvn/©mvi/©mvc/shwm, Apple Books and others).
pub fn write_extra_tags(path: &Path, m: &Metadata) -> Result<()> {
    use mp4ameta::{Data, FreeformIdent, Tag};
    let series = m.series.trim();
    let asin = m.asin.trim();
    if series.is_empty() && asin.is_empty() {
        return Ok(());
    }
    let mut tag = Tag::read_from_path(path).context("Cannot read the tags of the created file")?;
    let mut free = |name: &'static str, v: &str| tag.set_data(FreeformIdent::new_static("com.apple.iTunes", name), Data::Utf8(v.to_string()));
    if !asin.is_empty() {
        free("asin", asin);
    }
    if !series.is_empty() {
        free("series", series);
        let part = m.series_part.trim();
        if !part.is_empty() {
            free("series-part", part);
        }
        tag.set_movement(series);
        tag.set_show_movement();
        if let Ok(n) = part.parse::<u16>() {
            tag.set_movement_index(n);
        }
        if let Some(t) = m.series_total.and_then(|t| u16::try_from(t).ok()) {
            tag.set_movement_count(t);
        }
    }
    tag.write_to_path(path).context("Cannot write the extra tags")?;
    Ok(())
}

fn concat_list(p: &Project) -> String {
    p.files.iter().map(|f| format!("file '{}'\n", f.path.replace('\'', "'\\''"))).collect()
}

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Encodes the project. `progress` receives values 0..1, `cancel` aborts.
pub fn encode(p: &Project, progress: &mut dyn FnMut(f64), cancel: &AtomicBool) -> Result<()> {
    if p.output.trim().is_empty() {
        bail!("No output path");
    }
    let mut out = PathBuf::from(p.output.trim());
    if out.extension().map_or(true, |e| !e.eq_ignore_ascii_case("m4b")) {
        out.set_extension("m4b");
    }
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        if !dir.is_dir() {
            bail!("Output folder does not exist: {}", dir.display());
        }
    }
    let total: f64 = p.files.iter().map(|f| f.duration).sum();
    let chapters = if p.chapters.is_empty() {
        from_files(&p.files, true, "Chapter")
    } else {
        finalize(p.chapters.iter().map(|c| (c.start, c.title.clone())).collect(), total)
    };

    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.subsec_nanos();
    let dir = TempDir(std::env::temp_dir().join(format!("abc-{}-{nanos}", std::process::id())));
    std::fs::create_dir_all(&dir.0)?;
    let (list, meta) = (dir.0.join("list.txt"), dir.0.join("meta.ffmeta"));
    std::fs::write(&list, concat_list(p))?;
    std::fs::write(&meta, to_ffmetadata(&tags(&p.metadata), &chapters))?;

    let part = PathBuf::from(format!("{}.part", out.display()));
    let args = build_args(p, &list, &meta, &part)?;
    tracing::info!(
        "Encode: {} file(s), {:.0} s, {} chapters, codec {:?} {}k -> {}",
        p.files.len(), total, chapters.len(), p.settings.codec, p.settings.bitrate_kbps, out.display()
    );
    tracing::debug!("ffmpeg {}", args.join(" "));
    let started = std::time::Instant::now();
    let mut child = crate::command(ffmpeg_bin())
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Could not start ffmpeg")?;
    let tail = Arc::new(Mutex::new(VecDeque::<String>::new()));
    let mut err = child.stderr.take().unwrap();
    let t2 = tail.clone();
    let reader = std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = err.read_to_string(&mut buf);
        let mut t = t2.lock().unwrap();
        for l in buf.lines().rev().take(4).collect::<Vec<_>>().into_iter().rev() {
            t.push_back(l.to_string());
        }
    });
    for line in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            let _ = std::fs::remove_file(&part);
            tracing::info!("Encode cancelled after {:.1} s", started.elapsed().as_secs_f64());
            bail!("Cancelled");
        }
        if let Some(us) = line.strip_prefix("out_time_us=").and_then(|v| v.trim().parse::<f64>().ok()) {
            if total > 0.0 {
                progress((us / 1e6 / total).clamp(0.0, 1.0));
            }
        }
    }
    let status = child.wait()?;
    let _ = reader.join();
    if !status.success() {
        let _ = std::fs::remove_file(&part);
        let msg = tail.lock().unwrap().iter().cloned().collect::<Vec<_>>().join("\n");
        bail!("ffmpeg failed:\n{msg}");
    }
    if let Err(e) = write_extra_tags(&part, &p.metadata) {
        // The file is still usable without these extra tags.
        tracing::warn!("Extra tags (series/series-part/asin/movement) not written: {e:#}");
    }
    std::fs::rename(&part, &out).with_context(|| format!("Could not create {}", out.display()))?;
    progress(1.0);
    tracing::info!("Encode done: {} ({:.1} s)", out.display(), started.elapsed().as_secs_f64());
    Ok(())
}
