use audiobook_core::{chapters, encode, model::*, probe};
use std::process::Command;
use std::sync::atomic::AtomicBool;

fn gen(dir: &std::path::Path, name: &str, secs: u32, rate: u32, ch: u32, ext: &str) -> String {
    let p = dir.join(format!("{name}.{ext}")).display().to_string();
    let ok = Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", &format!("sine=frequency=440:duration={secs}:sample_rate={rate}"), "-ac", &ch.to_string(), "-metadata", &format!("title=Titel {name}"), &p])
        .status().unwrap().success();
    assert!(ok);
    p
}

fn project(dir: &std::path::Path, files: Vec<SourceFile>, settings: EncodeSettings, out: &str) -> Project {
    let cover = dir.join("cover.png").display().to_string();
    assert!(Command::new("ffmpeg").args(["-v", "error", "-y", "-f", "lavfi", "-i", "color=red:s=64x64", "-frames:v", "1", &cover]).status().unwrap().success());
    Project {
        chapters: chapters::from_files(&files, true),
        files,
        metadata: Metadata { title: "Testbuch".into(), author: "Autor A".into(), narrator: "Sprecher S".into(), series: "Reihe".into(), series_part: "2".into(), series_total: Some(5), asin: "B0067JVXDG".into(), ..Default::default() },
        cover: Some(cover),
        settings,
        output: dir.join(out).display().to_string(),
    }
}

fn ffprobe_json(p: &str) -> serde_json::Value {
    let o = Command::new("ffprobe").args(["-v", "error", "-print_format", "json", "-show_format", "-show_streams", "-show_chapters", p]).output().unwrap();
    serde_json::from_slice(&o.stdout).unwrap()
}

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("abc-test-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn aac_mixed_inputs() {
    let d = tmp("aac");
    // unterschiedliche Samplerate/Kanäle -> filter_complex-Pfad
    let files = vec![probe::probe_file(&gen(&d, "a", 3, 44100, 2, "mp3")).unwrap(), probe::probe_file(&gen(&d, "b", 2, 22050, 1, "mp3")).unwrap()];
    let p = project(&d, files, EncodeSettings { codec: Codec::Aac, bitrate_kbps: 48, channels: Some(1), sample_rate: None }, "out.m4b");
    encode::encode(&p, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    let j = ffprobe_json(&p.output);
    assert_eq!(j["chapters"].as_array().unwrap().len(), 2);
    let tags = &j["format"]["tags"];
    assert_eq!(tags["title"], "Testbuch");
    assert_eq!(tags["artist"], "Autor A");
    assert_eq!(tags["composer"], "Sprecher S");
    assert_eq!(tags["series"], "Reihe");
    assert_eq!(tags["series-part"], "2");
    assert_eq!(tags["asin"], "B0067JVXDG");
    assert_eq!(tags["show"], "Reihe");
    assert_eq!(tags["grouping"], "Reihe #2");
    assert_eq!(j["format"]["tags"]["major_brand"], "M4B ");
    assert_eq!(tags["track"], "2/5");
    assert!(j["format"]["format_name"].as_str().unwrap().contains("mp4"));
    assert!(j["streams"].as_array().unwrap().iter().any(|s| s["codec_name"] == "png" || s["codec_name"] == "mjpeg"));
    assert!((j["format"]["duration"].as_str().unwrap().parse::<f64>().unwrap() - 5.0).abs() < 0.3);
    assert_eq!(j["streams"][0]["channels"], 1);
    // Nach dem Nachschreiben der Tags muss alles andere noch intakt sein.
    let t = mp4ameta::Tag::read_from_path(&p.output).unwrap();
    assert_eq!((t.movement(), t.movement_index(), t.movement_count(), t.show_movement()), (Some("Reihe"), Some(2), Some(5), true));
    assert!(t.artwork().is_some(), "Cover fehlt");
    let dec = Command::new("ffmpeg").args(["-v", "error", "-i", &p.output, "-f", "null", "-"]).output().unwrap();
    assert!(dec.status.success() && dec.stderr.is_empty(), "Audio nicht dekodierbar: {}", String::from_utf8_lossy(&dec.stderr));
}

#[test]
fn opus_and_copy() {
    let d = tmp("opus");
    let files = vec![probe::probe_file(&gen(&d, "a", 2, 48000, 1, "m4a")).unwrap(), probe::probe_file(&gen(&d, "b", 2, 48000, 1, "m4a")).unwrap()];
    assert_eq!(files[0].codec, "aac");
    let p = project(&d, files.clone(), EncodeSettings { codec: Codec::Copy, ..Default::default() }, "copy");
    encode::encode(&p, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    assert!(d.join("copy.m4b").exists());
    assert_eq!(ffprobe_json(&d.join("copy.m4b").display().to_string())["chapters"].as_array().unwrap().len(), 2);
    let p = project(&d, files, EncodeSettings { codec: Codec::Opus, bitrate_kbps: 32, ..Default::default() }, "opus.m4b");
    encode::encode(&p, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    let j = ffprobe_json(&p.output);
    assert_eq!(j["streams"][0]["codec_name"], "opus");
}

fn audio_md5(path: &str) -> String {
    let o = Command::new("ffmpeg").args(["-v", "error", "-i", path, "-map", "0:a", "-f", "md5", "-"]).output().unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

#[test]
fn series_tags_do_not_change_audio() {
    let d = tmp("md5");
    // 3 Minuten: Audiodaten liegen deutlich hinter dem moov-Atom und müssen beim Nachschreiben korrekt verschoben werden.
    let files = vec![probe::probe_file(&gen(&d, "a", 120, 44100, 2, "mp3")).unwrap(), probe::probe_file(&gen(&d, "b", 60, 44100, 2, "mp3")).unwrap()];
    let st = EncodeSettings { codec: Codec::Aac, bitrate_kbps: 64, channels: None, sample_rate: None };
    let with = project(&d, files.clone(), st.clone(), "with.m4b");
    let mut without = project(&d, files, st, "without.m4b");
    without.metadata.series = String::new();
    encode::encode(&with, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    encode::encode(&without, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    assert_eq!(ffprobe_json(&with.output)["format"]["tags"]["series"], "Reihe");
    assert!(ffprobe_json(&without.output)["format"]["tags"]["series"].is_null());
    assert_eq!(ffprobe_json(&without.output)["format"]["tags"]["asin"], "B0067JVXDG"); // ASIN auch ohne Serie
    assert_eq!(audio_md5(&with.output), audio_md5(&without.output));
    assert_eq!(ffprobe_json(&with.output)["chapters"].as_array().unwrap().len(), 2);
}
