use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct SourceFile {
    pub path: String,
    pub duration: f64,
    pub title: Option<String>,
    pub codec: String,
    pub bitrate: Option<u64>,
    pub channels: u32,
    pub sample_rate: u32,
}

/// Times in seconds. `end` is computed from the start of the following chapter when encoding.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Chapter {
    pub title: String,
    pub start: f64,
    pub end: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Metadata {
    pub title: String,
    pub author: String,
    pub narrator: String,
    pub series: String,
    /// Book number in the series, e.g. "2" or "2.5"
    pub series_part: String,
    pub series_total: Option<u32>,
    pub year: String,
    pub genre: String,
    pub description: String,
    /// Audible ASIN (optional), written as the freeform tag `asin`
    pub asin: String,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    #[default]
    Aac,
    Opus,
    Copy,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct EncodeSettings {
    pub codec: Codec,
    pub bitrate_kbps: u32,
    /// 1 = mono, 2 = stereo, None = as source
    pub channels: Option<u32>,
    pub sample_rate: Option<u32>,
}

impl Default for EncodeSettings {
    fn default() -> Self {
        Self { codec: Codec::Aac, bitrate_kbps: 64, channels: None, sample_rate: None }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Project {
    pub files: Vec<SourceFile>,
    pub chapters: Vec<Chapter>,
    pub metadata: Metadata,
    pub cover: Option<String>,
    pub settings: EncodeSettings,
    pub output: String,
}
