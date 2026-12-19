//! Online-Abgleich: Suche über den Audible-Katalog, Details und Kapitel über Audnexus.
use crate::model::{Chapter, Metadata};
use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

const REGIONS: &[(&str, &str)] = &[("de", "de"), ("us", "com"), ("uk", "co.uk"), ("fr", "fr"), ("it", "it"), ("es", "es"), ("ca", "ca"), ("au", "com.au"), ("jp", "co.jp"), ("in", "in")];

#[derive(Serialize, Debug, Clone, PartialEq, Default)]
pub struct Hit {
    pub asin: String,
    pub title: String,
    pub subtitle: String,
    pub authors: String,
    pub narrators: String,
    pub series: String,
    pub series_part: String,
    pub year: String,
    pub runtime_min: u64,
    pub language: String,
    pub image: Option<String>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Book {
    pub asin: String,
    pub metadata: Metadata,
    pub cover_url: Option<String>,
    pub runtime_sec: f64,
    /// Leer, wenn Audnexus keine Kapitel kennt.
    pub chapters: Vec<Chapter>,
    pub intro_ms: u64,
    pub outro_ms: u64,
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).user_agent("audiobook-creator").build()
}

fn get_json(url: &str) -> Result<Option<Value>> {
    tracing::debug!("GET {url}");
    match agent().get(url).call() {
        Ok(r) => Ok(Some(r.into_json()?)),
        Err(ureq::Error::Status(c @ (404 | 400), _)) => {
            tracing::info!("Online: {url} -> HTTP {c} (nicht gefunden)");
            Ok(None)
        }
        Err(e) => Err(anyhow!("Online-Abfrage fehlgeschlagen: {e}")),
    }
}

fn tld(region: &str) -> Result<&'static str> {
    REGIONS.iter().find(|(r, _)| *r == region).map(|(_, t)| *t).with_context(|| format!("Unbekannte Region {region}"))
}

pub fn valid_asin(s: &str) -> bool {
    s.len() == 10 && s.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Namen ohne Rollenzusatz ("Name — Translator" wird verworfen), kommagetrennt.
fn names(v: &Value) -> String {
    v.as_array()
        .map(|a| a.iter().filter_map(|p| p["name"].as_str()).filter(|n| !n.contains(" — ")).map(str::trim).collect::<Vec<_>>().join(", "))
        .unwrap_or_default()
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

pub fn strip_html(t: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    for c in t.chars() {
        match c {
            '<' => { in_tag = true; tag.clear(); }
            '>' if in_tag => {
                in_tag = false;
                let tg = tag.trim_start_matches('/').to_lowercase();
                if tg.starts_with("br") || (tag.starts_with('/') && tg.starts_with('p')) {
                    out.push('\n');
                }
            }
            _ if in_tag => tag.push(c),
            _ => out.push(c),
        }
    }
    let out = out.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&nbsp;", " ");
    out.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

pub fn parse_search(v: &Value) -> Vec<Hit> {
    v["products"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|p| {
                    let asin = p["asin"].as_str()?.to_string();
                    let series = p["series"].as_array().and_then(|x| x.first());
                    Some(Hit {
                        asin,
                        title: s(&p["title"]),
                        subtitle: s(&p["subtitle"]),
                        authors: names(&p["authors"]),
                        narrators: names(&p["narrators"]),
                        series: series.map(|x| s(&x["title"])).unwrap_or_default(),
                        series_part: series.map(|x| s(&x["sequence"])).unwrap_or_default(),
                        year: s(&p["release_date"]).chars().take(4).collect(),
                        runtime_min: p["runtime_length_min"].as_u64().unwrap_or(0),
                        language: s(&p["language"]),
                        image: p["product_images"]["500"].as_str().map(String::from),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_book(b: &Value, ch: Option<&Value>) -> Result<Book> {
    let asin = b["asin"].as_str().context("Antwort ohne ASIN")?.to_string();
    let series = &b["seriesPrimary"];
    let genre = b["genres"].as_array().and_then(|g| g.iter().find(|x| x["type"] == "genre")).map(|x| s(&x["name"]));
    let _ = genre; // bewusst nicht uebernommen: Standardgenre bleibt "Audiobook"
    let metadata = Metadata {
        asin: asin.clone(),
        title: s(&b["title"]),
        author: names(&b["authors"]),
        narrator: names(&b["narrators"]),
        series: s(&series["name"]),
        series_part: s(&series["position"]),
        series_total: None,
        year: s(&b["releaseDate"]).chars().take(4).collect(),
        genre: String::new(),
        description: strip_html(b["summary"].as_str().or(b["description"].as_str()).unwrap_or("")),
    };
    let mut chapters = Vec::new();
    let (mut intro_ms, mut outro_ms, mut runtime_sec) = (0, 0, b["runtimeLengthMin"].as_f64().unwrap_or(0.0) * 60.0);
    if let Some(c) = ch {
        intro_ms = c["brandIntroDurationMs"].as_u64().unwrap_or(0);
        outro_ms = c["brandOutroDurationMs"].as_u64().unwrap_or(0);
        if let Some(r) = c["runtimeLengthMs"].as_f64() {
            runtime_sec = r / 1000.0;
        }
        for x in c["chapters"].as_array().into_iter().flatten() {
            let start = x["startOffsetMs"].as_f64().unwrap_or(0.0) / 1000.0;
            chapters.push(Chapter { title: s(&x["title"]), start, end: start + x["lengthMs"].as_f64().unwrap_or(0.0) / 1000.0 });
        }
    }
    Ok(Book { asin, metadata, cover_url: b["image"].as_str().map(String::from), runtime_sec, chapters, intro_ms, outro_ms })
}

fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Suche per Stichwort (Titel/Autor). Eine ASIN als Suchtext lädt direkt dieses Buch.
pub fn search(query: &str, region: &str) -> Result<Vec<Hit>> {
    let q = query.trim();
    if q.is_empty() {
        bail!("Leerer Suchbegriff");
    }
    let t = tld(region)?;
    let url = if valid_asin(q) && q.chars().any(|c| c.is_ascii_digit()) {
        format!("https://api.audible.{t}/1.0/catalog/products/{q}?response_groups=product_desc,contributors,media,series,product_attrs")
    } else {
        format!("https://api.audible.{t}/1.0/catalog/products?keywords={}&num_results=10&products_sort_by=Relevance&response_groups=product_desc,contributors,media,series,product_attrs", enc(q))
    };
    let v = get_json(&url)?.unwrap_or(Value::Null);
    Ok(if v["product"].is_object() { parse_search(&serde_json::json!({ "products": [v["product"].clone()] })) } else { parse_search(&v) })
}

pub fn book(asin: &str, region: &str) -> Result<Book> {
    if !valid_asin(asin) {
        bail!("Ungültige ASIN");
    }
    tld(region)?;
    let b = get_json(&format!("https://api.audnex.us/books/{asin}?region={region}"))?.context("Bei Audnexus nicht gefunden (evtl. andere Region wählen)")?;
    let ch = get_json(&format!("https://api.audnex.us/books/{asin}/chapters?region={region}")).ok().flatten();
    parse_book(&b, ch.as_ref())
}

fn cover_host_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split('/').next().unwrap_or("");
    !host.contains(['@', ':', '?', '#']) && (host.ends_with(".media-amazon.com") || host.ends_with(".ssl-images-amazon.com"))
}

/// Lädt ein Cover (nur Amazon-Bildserver, max. 15 MB) in `dir` und gibt den Dateipfad zurück.
pub fn download_cover(url: &str, dir: &std::path::Path) -> Result<String> {
    if !cover_host_ok(url) {
        bail!("Cover-URL nicht erlaubt");
    }
    let name = url.rsplit('/').next().unwrap_or("cover.jpg").split('?').next().unwrap_or("cover.jpg");
    let ext = if name.to_lowercase().ends_with(".png") { "png" } else { "jpg" };
    let stem: String = name.chars().take_while(|c| *c != '.').filter(|c| c.is_ascii_alphanumeric()).collect();
    let mut buf = Vec::new();
    agent().get(url).call().map_err(|e| anyhow!("Cover-Download fehlgeschlagen: {e}"))?.into_reader().take(15 << 20).read_to_end(&mut buf)?;
    if buf.len() < 100 {
        bail!("Cover-Download leer");
    }
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.{ext}", if stem.is_empty() { "cover" } else { &stem }));
    std::fs::write(&path, buf)?;
    Ok(path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn search_parsing() {
        let v = json!({"products":[{"asin":"B0067JVXDG","title":"Der Hobbit","authors":[{"name":"J.R.R. Tolkien"},{"name":"Wolfgang Krege — Translator"}],
            "narrators":[{"name":"Gert Heidenreich"}],"series":[{"title":"Herr der Ringe","sequence":"0.5"}],"release_date":"2011-12-01","runtime_length_min":653,
            "product_images":{"500":"https://m.media-amazon.com/x.jpg"},"language":"german"},{"title":"ohne asin"}]});
        let h = parse_search(&v);
        assert_eq!(h.len(), 1);
        assert_eq!((h[0].authors.as_str(), h[0].series_part.as_str(), h[0].year.as_str()), ("J.R.R. Tolkien", "0.5", "2011"));
    }

    #[test]
    fn book_parsing() {
        let b = json!({"asin":"B0067JVXDG","title":"Der Hobbit","authors":[{"name":"A"},{"name":"B — Translator"}],"narrators":[{"name":"N1"},{"name":"N2"}],
            "seriesPrimary":{"name":"HdR","position":"0.5"},"releaseDate":"2011-12-01T00:00:00.000Z","summary":"<p>Hallo &amp; Welt</p><p>Zwei</p>","image":"https://m.media-amazon.com/i.jpg"});
        let c = json!({"brandIntroDurationMs":4179,"brandOutroDurationMs":2693,"runtimeLengthMs":7000,"chapters":[{"lengthMs":3000,"startOffsetMs":0,"title":"A"},{"lengthMs":4000,"startOffsetMs":3000,"title":"B"}]});
        let k = parse_book(&b, Some(&c)).unwrap();
        assert_eq!(k.metadata.asin, "B0067JVXDG");
        assert_eq!(k.metadata.author, "A");
        assert_eq!(k.metadata.narrator, "N1, N2");
        assert_eq!(k.metadata.description, "Hallo & Welt\nZwei");
        assert_eq!(k.metadata.year, "2011");
        assert_eq!(k.chapters.len(), 2);
        assert_eq!((k.chapters[1].start, k.chapters[1].end, k.runtime_sec, k.intro_ms), (3.0, 7.0, 7.0, 4179));
        assert!(parse_book(&b, None).unwrap().chapters.is_empty());
    }

    #[test]
    fn guards() {
        assert!(cover_host_ok("https://m.media-amazon.com/images/I/x.jpg"));
        assert!(!cover_host_ok("https://m.media-amazon.com@evil.org/x.jpg"));
        assert!(!cover_host_ok("https://evil.org/m.media-amazon.com/x.jpg"));
        assert!(!cover_host_ok("http://m.media-amazon.com/x.jpg"));
        assert!(valid_asin("B0067JVXDG") && !valid_asin("../etc"));
        assert!(tld("xx").is_err());
        assert_eq!(enc("Der Hobbit&x"), "Der%20Hobbit%26x");
    }
}
