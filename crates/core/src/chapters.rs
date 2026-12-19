use crate::model::{Chapter, SourceFile};
use std::path::Path;

/// One chapter per source file. `label` is the word used for untitled chapters ("Chapter").
pub fn from_files(files: &[SourceFile], use_tags: bool, label: &str) -> Vec<Chapter> {
    let mut t = 0.0;
    files
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let stem = Path::new(&f.path).file_stem().and_then(|s| s.to_str()).map(str::to_string);
            let title = if use_tags { f.title.clone().or(stem) } else { stem }.unwrap_or_else(|| format!("{label} {}", i + 1));
            let c = Chapter { title, start: t, end: t + f.duration };
            t += f.duration;
            c
        })
        .collect()
}

/// Sorts by start, computes the ends and drops chapters beyond the end.
pub fn finalize(mut starts: Vec<(f64, String)>, total: f64) -> Vec<Chapter> {
    starts.sort_by(|a, b| a.0.total_cmp(&b.0));
    starts.retain(|(s, _)| *s >= 0.0 && (*s < total || total <= 0.0));
    let n = starts.len();
    (0..n)
        .map(|i| Chapter {
            title: starts[i].1.clone(),
            start: starts[i].0,
            end: if i + 1 < n { starts[i + 1].0 } else { total.max(starts[i].0) },
        })
        .collect()
}

/// "1:02:03.5", "02:03", "123.4" -> seconds
pub fn parse_timestamp(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let mut total = 0.0;
    for p in &parts {
        total = total * 60.0 + p.parse::<f64>().ok().filter(|v| *v >= 0.0)?;
    }
    Some(total)
}

pub fn format_timestamp(sec: f64) -> String {
    let ms = (sec * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// Lines such as "00:12:30 Chapter 2", "[1:02:03] Title", "12:30 - Title".
pub fn parse_text(text: &str, label: &str) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_start_matches('[');
        let (tok, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let Some(t) = parse_timestamp(tok.trim_end_matches(']')) else { continue };
        let title = rest.trim().trim_start_matches(|c: char| "-–—:|".contains(c) || c.is_whitespace()).trim();
        let title = if title.is_empty() { format!("{label} {}", out.len() + 1) } else { title.to_string() };
        out.push((t, title));
    }
    out
}

/// CUE sheet with one FILE entry (INDEX 01 mm:ss:ff, ff = 1/75 s).
pub fn parse_cue(text: &str, label: &str) -> Vec<(f64, String)> {
    let unquote = |s: &str| s.trim().trim_matches('"').to_string();
    let mut out = Vec::new();
    let (mut in_track, mut title, mut n) = (false, None::<String>, 0);
    for line in text.lines().map(str::trim) {
        let up = line.to_uppercase();
        if up.starts_with("TRACK ") {
            in_track = true;
            title = None;
            n += 1;
        } else if in_track && up.starts_with("TITLE ") {
            title = Some(unquote(&line[6..]));
        } else if in_track && up.starts_with("INDEX 01 ") {
            let p: Vec<f64> = line[9..].trim().split(':').filter_map(|x| x.parse().ok()).collect();
            if p.len() == 3 {
                out.push((p[0] * 60.0 + p[1] + p[2] / 75.0, title.take().unwrap_or_else(|| format!("{label} {n}"))));
            }
        }
    }
    out
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '=' | ';' | '#' | '\\' => {
                o.push('\\');
                o.push(c)
            }
            '\n' => o.push_str("\\\n"),
            '\r' => {}
            _ => o.push(c),
        }
    }
    o
}

/// FFMETADATA1 file with global tags and chapters (milliseconds).
pub fn to_ffmetadata(tags: &[(String, String)], chapters: &[Chapter]) -> String {
    let mut s = String::from(";FFMETADATA1\n");
    for (k, v) in tags {
        s += &format!("{}={}\n", esc(k), esc(v));
    }
    for c in chapters {
        s += &format!(
            "\n[CHAPTER]\nTIMEBASE=1/1000\nSTART={}\nEND={}\ntitle={}\n",
            (c.start * 1000.0).round() as i64,
            (c.end * 1000.0).round() as i64,
            esc(&c.title)
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps() {
        assert_eq!(parse_timestamp("1:02:03.5"), Some(3723.5));
        assert_eq!(parse_timestamp("02:03"), Some(123.0));
        assert_eq!(parse_timestamp("abc"), None);
        assert_eq!(format_timestamp(3723.5), "01:02:03.500");
    }

    #[test]
    fn text_import() {
        let c = parse_text("[00:00:00] Prologue\n00:12:30 - Chapter 1\nnonsense\n1:00:00\n", "Chapter");
        assert_eq!(c.len(), 3);
        assert_eq!(c[1], (750.0, "Chapter 1".to_string()));
        assert_eq!(c[2].1, "Chapter 3");
    }

    #[test]
    fn cue_import() {
        let cue = "FILE \"a.mp3\" MP3\n  TRACK 01 AUDIO\n    TITLE \"One\"\n    INDEX 01 00:00:00\n  TRACK 02 AUDIO\n    TITLE \"Two\"\n    INDEX 01 01:30:37\n";
        let c = parse_cue(cue, "Chapter");
        assert_eq!(c.len(), 2);
        assert!((c[1].0 - (90.0 + 37.0 / 75.0)).abs() < 1e-9);
        assert_eq!(c[1].1, "Two");
    }

    #[test]
    fn finalize_ends() {
        let c = finalize(vec![(10.0, "b".into()), (0.0, "a".into()), (99.0, "x".into())], 50.0);
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].end, c[1].end), (10.0, 50.0));
    }

    #[test]
    fn ffmeta_escaping() {
        let m = to_ffmetadata(&[("title".into(), "a=b;c".into())], &[Chapter { title: "x#".into(), start: 1.0, end: 2.5 }]);
        assert!(m.contains(r"title=a\=b\;c"));
        assert!(m.contains("START=1000\nEND=2500\ntitle=x\\#"));
    }
}
