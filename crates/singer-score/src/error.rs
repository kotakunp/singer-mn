use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScoreError {
    #[error("item_name must not be empty")]
    EmptyItemName,
    #[error("item_name must not look like a filesystem path")]
    ItemNameLooksLikePath,
    #[error("bpm {0} is outside 1..=255")]
    BpmOutOfRange(u16),
    #[error("score must contain at least one unit")]
    EmptyUnits,
    #[error("unit text must not be empty")]
    EmptyUnitText,
    #[error("unit {unit} must contain at least one note")]
    EmptyNotes { unit: usize },
    #[error("unit index {unit} is out of range")]
    UnitIndexOutOfRange { unit: usize },
    #[error("note index {note} of unit {unit} is out of range")]
    NoteIndexOutOfRange { unit: usize, note: usize },
    #[error("unknown note token {0}")]
    UnknownNoteToken(String),
    #[allow(dead_code)]
    #[error("midi pitch {0} is outside 0..=127")]
    PitchOutOfRange(u8),
    #[error("silence unit {unit} requires midi pitch 0")]
    SilenceRequiresZeroPitch { unit: usize },
    #[error("spoken unit {unit} requires midi pitch != 0")]
    SpokenRequiresNonzeroPitch { unit: usize },
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
