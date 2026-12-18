//! VocalRender / Khalkha score document.

mod edit;
mod error;
mod export;
mod layout;
mod note;
mod score;

pub use error::ScoreError;
pub use export::VocalRenderEntry;
pub use layout::{
    BEAT_PX, DEFAULT_MAX_PITCH, DEFAULT_MIN_PITCH, GridHit, LYRIC_H, PITCH_GUTTER_PX, PITCH_PX,
    PlacedNote, PlacedUnit, ScoreLayout,
};
pub use note::{NoteValue, ScoreNote};
pub use score::{LyricUnit, Score, is_silence_marker, normalize_unit_text};
