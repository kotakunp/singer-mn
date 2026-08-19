use serde::Serialize;

use crate::error::ScoreError;
use crate::score::Score;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VocalRenderEntry {
    pub item_name: String,
    pub word: Vec<String>,
    pub pitch: Vec<u8>,
    pub note: Vec<String>,
    pub pitch2word: Vec<usize>,
    pub bpm: u16,
}

impl Score {
    pub fn to_vocalrender_entry(&self) -> Result<VocalRenderEntry, ScoreError> {
        self.validate()?;
        let mut word = Vec::with_capacity(self.units.len());
        let mut pitch = Vec::new();
        let mut note = Vec::new();
        let mut pitch2word = Vec::new();
        for (unit, lyric) in self.units.iter().enumerate() {
            word.push(lyric.text.clone());
            for score_note in &lyric.notes {
                pitch.push(score_note.midi_pitch);
                note.push(score_note.note_value.as_token().to_string());
                pitch2word.push(unit);
            }
        }
        Ok(VocalRenderEntry {
            item_name: self.item_name.clone(),
            word,
            pitch,
            note,
            pitch2word,
            bpm: self.bpm,
        })
    }
}

impl VocalRenderEntry {
    pub fn to_json_string(&self) -> Result<String, ScoreError> {
        Ok(serde_json::to_string_pretty(self)?)
    }
}
