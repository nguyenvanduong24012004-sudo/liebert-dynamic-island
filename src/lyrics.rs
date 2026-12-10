//! Lyrics data types.
//!
//! The online lyrics lookup (LRCLIB / translation / romanization) was removed from this build:
//! the worker below does nothing, so no lyrics are ever loaded. The types stay because the
//! player UI code still refers to them.

use std::sync::{Arc, mpsc};

use serde::{Deserialize, Serialize};

use crate::platform::PlatformEvent;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricWord {
    pub time_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricLine {
    pub time_ms: u64,
    pub end_ms: Option<u64>,
    pub text: String,
    pub words: Vec<LyricWord>,
    pub romaji: Option<String>,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlainLyricLine {
    pub text: String,
    pub romaji: Option<String>,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LyricsData {
    Loading,
    Synced(Arc<[LyricLine]>),
    Plain(Arc<[PlainLyricLine]>),
    NotFound,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricsRequest {
    pub artist: String,
    pub title: String,
    pub duration_secs: Option<u64>,
    pub translate_lang: Option<String>,
    pub need_romaji: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveKaraoke<'a> {
    pub line_index: usize,
    pub text: &'a str,
    pub progress: f32,
    pub next_text: Option<&'a str>,
    pub romaji: Option<&'a str>,
    pub translation: Option<&'a str>,
    pub next_romaji: Option<&'a str>,
    pub next_translation: Option<&'a str>,
}

/// Always `None`: there are no lyrics to follow.
pub fn active_karaoke(_data: &LyricsData, _position_ms: u64) -> Option<ActiveKaraoke<'_>> {
    None
}

/// No-op: dropping the receiver makes every lyrics request from the UI fail silently.
pub fn spawn_lyrics_worker(
    _req_rx: mpsc::Receiver<LyricsRequest>,
    _event_tx: mpsc::Sender<PlatformEvent>,
    _on_wake: Arc<dyn Fn() + Send + Sync>,
) {
}
