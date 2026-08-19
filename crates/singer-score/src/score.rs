use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::ScoreError;
use crate::note::ScoreNote;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LyricUnit {
    pub text: String,
    pub notes: Vec<ScoreNote>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub item_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt_audio: Option<String>,
    pub bpm: u16,
    pub units: Vec<LyricUnit>,
    #[serde(default = "empty_json_object")]
    pub metadata: serde_json::Value,
}

fn empty_json_object() -> serde_json::Value {
    serde_json::json!({})
}

pub fn is_silence_marker(text: &str) -> bool {
    let text = text.trim();
    text.eq_ignore_ascii_case("AP")
        || text.eq_ignore_ascii_case("SP")
        || text.eq_ignore_ascii_case("<REST>")
}

pub fn normalize_unit_text(text: &str) -> Result<String, ScoreError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(ScoreError::EmptyUnitText);
    }
    if trimmed.eq_ignore_ascii_case("AP") {
        Ok("AP".to_string())
    } else if trimmed.eq_ignore_ascii_case("SP") {
        Ok("SP".to_string())
    } else if trimmed.eq_ignore_ascii_case("<REST>") {
        Ok("<REST>".to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn item_name_looks_like_path(name: &str) -> bool {
    let name = name.trim();
    name == "." || name == ".." || name.contains('/') || name.contains('\\')
}

impl Score {
    pub fn validate(&self) -> Result<(), ScoreError> {
        if self.item_name.trim().is_empty() {
            return Err(ScoreError::EmptyItemName);
        }
        if item_name_looks_like_path(&self.item_name) {
            return Err(ScoreError::ItemNameLooksLikePath);
        }
        if !(1..=255).contains(&self.bpm) {
            return Err(ScoreError::BpmOutOfRange(self.bpm));
        }
        if self.units.is_empty() {
            return Err(ScoreError::EmptyUnits);
        }
        for (unit, lyric) in self.units.iter().enumerate() {
            if lyric.text.trim().is_empty() {
                return Err(ScoreError::EmptyUnitText);
            }
            if lyric.notes.is_empty() {
                return Err(ScoreError::EmptyNotes { unit });
            }
            let silence = is_silence_marker(&lyric.text);
            for note in &lyric.notes {
                if silence && note.midi_pitch != 0 {
                    return Err(ScoreError::SilenceRequiresZeroPitch { unit });
                }
                if !silence && note.midi_pitch == 0 {
                    return Err(ScoreError::SpokenRequiresNonzeroPitch { unit });
                }
            }
        }
        Ok(())
    }

    pub fn from_json_str(s: &str) -> Result<Self, ScoreError> {
        let mut score: Self = serde_json::from_str(s)?;
        for unit in &mut score.units {
            unit.text = normalize_unit_text(&unit.text)?;
        }
        score.validate()?;
        Ok(score)
    }

    pub fn to_json_string(&self) -> Result<String, ScoreError> {
        self.validate()?;
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, ScoreError> {
        let json = std::fs::read_to_string(path)?;
        Self::from_json_str(&json)
    }

    pub fn to_path(&self, path: impl AsRef<Path>) -> Result<(), ScoreError> {
        std::fs::write(path, self.to_json_string()?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::{LyricUnit, Score};
    use crate::error::ScoreError;
    use crate::note::{NoteValue, ScoreNote};

    fn spoken_unit(text: &str, midi_pitch: u8, note_value: NoteValue) -> LyricUnit {
        LyricUnit {
            text: text.to_string(),
            notes: vec![ScoreNote {
                midi_pitch,
                note_value,
            }],
        }
    }

    fn valid_score() -> Score {
        Score {
            item_name: "mn_demo".to_string(),
            prompt_audio: None,
            bpm: 96,
            units: vec![spoken_unit("би", 60, NoteValue::Note8)],
            metadata: serde_json::json!({}),
        }
    }

    #[test]
    fn bpm_zero_and_256_error() {
        let mut score = valid_score();
        score.bpm = 0;
        assert!(matches!(
            score.validate(),
            Err(ScoreError::BpmOutOfRange(0))
        ));
        score.bpm = 256;
        assert!(matches!(
            score.validate(),
            Err(ScoreError::BpmOutOfRange(256))
        ));
    }

    #[test]
    fn empty_units_error() {
        let mut score = valid_score();
        score.units.clear();
        assert!(matches!(score.validate(), Err(ScoreError::EmptyUnits)));
    }

    #[test]
    fn silence_with_nonzero_pitch_errors() {
        let mut score = valid_score();
        score.units = vec![spoken_unit("AP", 60, NoteValue::Note4)];
        assert!(matches!(
            score.validate(),
            Err(ScoreError::SilenceRequiresZeroPitch { unit: 0 })
        ));
    }

    #[test]
    fn spoken_lyric_with_zero_pitch_errors() {
        let mut score = valid_score();
        score.units = vec![spoken_unit("би", 0, NoteValue::Note8)];
        assert!(matches!(
            score.validate(),
            Err(ScoreError::SpokenRequiresNonzeroPitch { unit: 0 })
        ));
    }

    #[test]
    fn mn_demo_flattens_to_vocalrender_arrays() {
        let score = Score {
            item_name: "mn_demo".to_string(),
            prompt_audio: Some("data/raw/native_speech/demo_prompt.wav".to_string()),
            bpm: 96,
            units: vec![
                LyricUnit {
                    text: "би".to_string(),
                    notes: vec![
                        ScoreNote {
                            midi_pitch: 60,
                            note_value: NoteValue::Note8,
                        },
                        ScoreNote {
                            midi_pitch: 64,
                            note_value: NoteValue::Note8,
                        },
                    ],
                },
                LyricUnit {
                    text: "хайр".to_string(),
                    notes: vec![ScoreNote {
                        midi_pitch: 67,
                        note_value: NoteValue::Note4,
                    }],
                },
            ],
            metadata: serde_json::json!({
                "research_note": "Orthographic lyrics are preserved; pronunciation remains unresolved."
            }),
        };
        let entry = score.to_vocalrender_entry().expect("valid demo score");
        assert_eq!(entry.word, ["би", "хайр"]);
        assert_eq!(entry.pitch, [60, 64, 67]);
        assert_eq!(entry.note, ["<NOTE_8>", "<NOTE_8>", "<NOTE_4>"]);
        assert_eq!(entry.pitch2word, [0, 0, 1]);
        assert_eq!(entry.bpm, 96);
    }
}
