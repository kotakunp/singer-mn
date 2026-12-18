use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::ScoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoteValue {
    Note1,
    Note2,
    Note4,
    Note8,
    Note16,
    Note32,
    Dot1,
    Dot2,
    Dot4,
    Dot8,
    Dot16,
    Dot32,
}

impl NoteValue {
    pub const ALL: [NoteValue; 12] = [
        Self::Note32,
        Self::Dot32,
        Self::Note16,
        Self::Dot16,
        Self::Note8,
        Self::Dot8,
        Self::Note4,
        Self::Dot4,
        Self::Note2,
        Self::Dot2,
        Self::Note1,
        Self::Dot1,
    ];

    pub fn from_token(token: &str) -> Result<Self, ScoreError> {
        match token {
            "<NOTE_32>" => Ok(Self::Note32),
            "<NOTE_DOT_32>" => Ok(Self::Dot32),
            "<NOTE_16>" => Ok(Self::Note16),
            "<NOTE_DOT_16>" => Ok(Self::Dot16),
            "<NOTE_8>" => Ok(Self::Note8),
            "<NOTE_DOT_8>" => Ok(Self::Dot8),
            "<NOTE_4>" => Ok(Self::Note4),
            "<NOTE_DOT_4>" => Ok(Self::Dot4),
            "<NOTE_2>" => Ok(Self::Note2),
            "<NOTE_DOT_2>" => Ok(Self::Dot2),
            "<NOTE_1>" => Ok(Self::Note1),
            "<NOTE_DOT_1>" => Ok(Self::Dot1),
            other => Err(ScoreError::UnknownNoteToken(other.to_string())),
        }
    }

    pub fn as_token(self) -> &'static str {
        match self {
            Self::Note32 => "<NOTE_32>",
            Self::Dot32 => "<NOTE_DOT_32>",
            Self::Note16 => "<NOTE_16>",
            Self::Dot16 => "<NOTE_DOT_16>",
            Self::Note8 => "<NOTE_8>",
            Self::Dot8 => "<NOTE_DOT_8>",
            Self::Note4 => "<NOTE_4>",
            Self::Dot4 => "<NOTE_DOT_4>",
            Self::Note2 => "<NOTE_2>",
            Self::Dot2 => "<NOTE_DOT_2>",
            Self::Note1 => "<NOTE_1>",
            Self::Dot1 => "<NOTE_DOT_1>",
        }
    }

    pub fn is_dotted(self) -> bool {
        matches!(
            self,
            Self::Dot1 | Self::Dot2 | Self::Dot4 | Self::Dot8 | Self::Dot16 | Self::Dot32
        )
    }

    /// Toggle the dotted token of the same base duration.
    pub fn toggle_dotted(self) -> Self {
        match self {
            Self::Note1 => Self::Dot1,
            Self::Dot1 => Self::Note1,
            Self::Note2 => Self::Dot2,
            Self::Dot2 => Self::Note2,
            Self::Note4 => Self::Dot4,
            Self::Dot4 => Self::Note4,
            Self::Note8 => Self::Dot8,
            Self::Dot8 => Self::Note8,
            Self::Note16 => Self::Dot16,
            Self::Dot16 => Self::Note16,
            Self::Note32 => Self::Dot32,
            Self::Dot32 => Self::Note32,
        }
    }

    pub fn quarter_units(self) -> f64 {
        match self {
            Self::Note32 => 0.125,
            Self::Dot32 => 0.1875,
            Self::Note16 => 0.25,
            Self::Dot16 => 0.375,
            Self::Note8 => 0.5,
            Self::Dot8 => 0.75,
            Self::Note4 => 1.0,
            Self::Dot4 => 1.5,
            Self::Note2 => 2.0,
            Self::Dot2 => 3.0,
            Self::Note1 => 4.0,
            Self::Dot1 => 6.0,
        }
    }

    /// Snap a free drag length (quarter-note units) to the nearest VocalRender token.
    /// Never stores milliseconds; the shortest token is a 32nd.
    pub fn snap_beats(beats: f64) -> Self {
        let beats = if beats.is_finite() {
            beats.max(Self::Note32.quarter_units())
        } else {
            Self::Note32.quarter_units()
        };
        let mut best = Self::Note32;
        let mut best_dist = (best.quarter_units() - beats).abs();
        for value in Self::ALL {
            let dist = (value.quarter_units() - beats).abs();
            if dist < best_dist {
                best = value;
                best_dist = dist;
            }
        }
        best
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Note1 => "1",
            Self::Note2 => "2",
            Self::Note4 => "4",
            Self::Note8 => "8",
            Self::Note16 => "16",
            Self::Note32 => "32",
            Self::Dot1 => "1.",
            Self::Dot2 => "2.",
            Self::Dot4 => "4.",
            Self::Dot8 => "8.",
            Self::Dot16 => "16.",
            Self::Dot32 => "32.",
        }
    }
}

impl Serialize for NoteValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_token())
    }
}

impl<'de> Deserialize<'de> for NoteValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let token = String::deserialize(deserializer)?;
        Self::from_token(&token).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ScoreNote {
    pub midi_pitch: u8,
    pub note_value: NoteValue,
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::NoteValue;
    use crate::error::ScoreError;

    #[test]
    fn all_note_tokens_round_trip() {
        assert_eq!(NoteValue::ALL.len(), 12);
        for value in NoteValue::ALL {
            let token = value.as_token();
            let parsed = NoteValue::from_token(token).expect("token from ALL must parse");
            assert_eq!(parsed, value);
            assert_eq!(parsed.as_token(), token);
            let json = serde_json::to_string(&value).expect("serialize token");
            assert_eq!(json, format!("\"{token}\""));
            let back: NoteValue = serde_json::from_str(&json).expect("deserialize token");
            assert_eq!(back, value);
        }
    }

    #[test]
    fn toggle_dotted_swaps_same_base() {
        assert_eq!(NoteValue::Note8.toggle_dotted(), NoteValue::Dot8);
        assert_eq!(NoteValue::Dot8.toggle_dotted(), NoteValue::Note8);
        assert_eq!(NoteValue::Note1.toggle_dotted(), NoteValue::Dot1);
        assert!(NoteValue::Dot4.is_dotted());
        assert!(!NoteValue::Note4.is_dotted());
    }

    #[test]
    fn snap_beats_picks_nearest_token() {
        assert_eq!(NoteValue::snap_beats(0.5), NoteValue::Note8);
        assert_eq!(NoteValue::snap_beats(0.51), NoteValue::Note8);
        assert_eq!(NoteValue::snap_beats(0.74), NoteValue::Dot8);
        assert_eq!(NoteValue::snap_beats(1.0), NoteValue::Note4);
        assert_eq!(NoteValue::snap_beats(0.01), NoteValue::Note32);
        assert_eq!(NoteValue::snap_beats(5.9), NoteValue::Dot1);
        for value in NoteValue::ALL {
            assert_eq!(NoteValue::snap_beats(value.quarter_units()), value);
        }
    }

    #[test]
    fn unknown_token_without_brackets_errors() {
        let err = NoteValue::from_token("NOTE_8").expect_err("missing brackets");
        assert!(matches!(err, ScoreError::UnknownNoteToken(token) if token == "NOTE_8"));
    }
}
