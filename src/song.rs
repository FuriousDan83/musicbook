use std::collections::HashMap;
use serde::{Deserialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub song_title: String,
    pub source_key: String,
    pub song_structure: Vec<String>,
    pub song_parts: HashMap<String, SongPart>
}

impl Song {
   pub fn lookup(&self, part_id: &str) -> Option<&SongPart> {
      self.song_parts.get(part_id)
   }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongPart {
    pub label: String,
    pub lines: Vec<String>
}

#[derive(Debug,serde::Serialize)]
pub enum LinePiece {
    Lyric(String),
    Chord(String)
}

pub type ChartLine = Vec<LinePiece>;

#[derive(Debug, Clone)]
pub enum ChordPiece {
    Root(String),
    Suffix(String),
    Bassnote(Option<String>)
}

pub type Chord = Vec<ChordPiece>;