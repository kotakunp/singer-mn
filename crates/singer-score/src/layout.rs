use crate::score::Score;

/// Pixels per pitch row. Shared by drawing and hit-testing.
pub const PITCH_PX: f32 = 16.0;
/// Pixels per quarter-note unit. Shared by drawing and hit-testing.
pub const BEAT_PX: f32 = 80.0;
/// Height of the lyric lane in pixels.
pub const LYRIC_H: f32 = 28.0;
/// Left pitch-name gutter width in pixels.
pub const PITCH_GUTTER_PX: f32 = 48.0;
/// Default lowest visible MIDI pitch (C3).
pub const DEFAULT_MIN_PITCH: u8 = 48;
/// Default highest visible MIDI pitch (C6).
pub const DEFAULT_MAX_PITCH: u8 = 84;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridHit {
    Resize {
        unit: usize,
        note: usize,
        linear: usize,
    },
    Body {
        unit: usize,
        note: usize,
        linear: usize,
    },
    Tail,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedNote {
    pub linear_index: usize,
    pub unit_index: usize,
    pub note_index: usize,
    pub midi_pitch: u8,
    pub start_beats: f64,
    pub duration_beats: f64,
    pub token: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlacedUnit {
    pub unit_index: usize,
    pub text: String,
    pub start_beats: f64,
    pub duration_beats: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreLayout {
    pub notes: Vec<PlacedNote>,
    pub units: Vec<PlacedUnit>,
    pub total_beats: f64,
}

impl ScoreLayout {
    /// Visible MIDI range: default C3–C6, expanded to include every note.
    pub fn visible_pitch_range(&self) -> (u8, u8) {
        let mut min_pitch = DEFAULT_MIN_PITCH;
        let mut max_pitch = DEFAULT_MAX_PITCH;
        for note in &self.notes {
            min_pitch = min_pitch.min(note.midi_pitch);
            max_pitch = max_pitch.max(note.midi_pitch);
        }
        (min_pitch, max_pitch)
    }

    /// Nearest note whose `[start, start+dur)` contains `beat` and
    /// `midi == pitch`. None if the cell is empty.
    pub fn hit_note(&self, beat: f64, pitch: u8) -> Option<(usize, usize)> {
        self.placed_at(beat, Some(pitch))
            .map(|note| (note.unit_index, note.note_index))
    }

    /// The note that owns this beat, any pitch. Sequential scores are monophonic.
    pub fn hit_note_at_beat(&self, beat: f64) -> Option<(usize, usize)> {
        self.placed_at(beat, None)
            .map(|note| (note.unit_index, note.note_index))
    }

    pub fn placed_note(&self, unit: usize, note: usize) -> Option<&PlacedNote> {
        self.notes
            .iter()
            .find(|placed| placed.unit_index == unit && placed.note_index == note)
    }

    fn placed_at(&self, beat: f64, pitch: Option<u8>) -> Option<&PlacedNote> {
        let mut best: Option<(f64, &PlacedNote)> = None;
        for note in &self.notes {
            if let Some(pitch) = pitch
                && note.midi_pitch != pitch
            {
                continue;
            }
            let end = note.start_beats + note.duration_beats;
            // Inclusive right edge: the stretch grip sits on `end`.
            if beat < note.start_beats || beat > end {
                continue;
            }
            let center = note.start_beats + note.duration_beats / 2.0;
            let dist = (beat - center).abs();
            match best {
                Some((best_dist, _)) if dist >= best_dist => {}
                _ => best = Some((dist, note)),
            }
        }
        best.map(|(_, note)| note)
    }

    /// True when `beat` is on the right-edge handle of the note at this pitch.
    /// The handle includes a slop *past* the note so it stays hittable after release.
    pub fn hit_resize_handle(&self, beat: f64, pitch: u8, handle_beats: f64) -> bool {
        matches!(
            self.hit_grid(beat, pitch, handle_beats),
            GridHit::Resize { .. }
        )
    }

    pub fn hit_grid(&self, beat: f64, pitch: u8, handle_beats: f64) -> GridHit {
        let handle = handle_beats.max(0.12);
        for note in self.notes.iter().rev() {
            if note.midi_pitch != pitch {
                continue;
            }
            let end = note.start_beats + note.duration_beats;
            if beat >= end - handle && beat <= end + handle {
                return GridHit::Resize {
                    unit: note.unit_index,
                    note: note.note_index,
                    linear: note.linear_index,
                };
            }
        }
        if let Some(note) = self.placed_at(beat, Some(pitch)) {
            return GridHit::Body {
                unit: note.unit_index,
                note: note.note_index,
                linear: note.linear_index,
            };
        }
        if let Some(note) = self.placed_at(beat, None) {
            return GridHit::Body {
                unit: note.unit_index,
                note: note.note_index,
                linear: note.linear_index,
            };
        }
        GridHit::Tail
    }

    /// Insertion index (0..=len) if a dragged note is dropped at `beat`.
    pub fn insert_index_at_beat(&self, beat: f64, exclude_linear: usize) -> usize {
        let mut index = 0;
        for note in &self.notes {
            if note.linear_index == exclude_linear {
                continue;
            }
            if beat >= note.start_beats + note.duration_beats / 2.0 {
                index += 1;
            }
        }
        index
    }

    pub fn insert_line_beats(&self, insert_index: usize, exclude_linear: usize) -> f64 {
        let mut seen = 0;
        for note in &self.notes {
            if note.linear_index == exclude_linear {
                continue;
            }
            if seen == insert_index {
                return note.start_beats;
            }
            seen += 1;
        }
        self.total_beats
    }
}

impl Score {
    pub fn layout(&self) -> ScoreLayout {
        let mut notes = Vec::new();
        let mut units = Vec::new();
        let mut cursor = 0.0;
        for (unit_index, unit) in self.units.iter().enumerate() {
            let start_beats = cursor;
            let mut duration_beats = 0.0;
            for (note_index, note) in unit.notes.iter().enumerate() {
                let duration = note.note_value.quarter_units();
                notes.push(PlacedNote {
                    linear_index: notes.len(),
                    unit_index,
                    note_index,
                    midi_pitch: note.midi_pitch,
                    start_beats: cursor,
                    duration_beats: duration,
                    token: note.note_value.as_token(),
                });
                cursor += duration;
                duration_beats += duration;
            }
            units.push(PlacedUnit {
                unit_index,
                text: unit.text.clone(),
                start_beats,
                duration_beats,
            });
        }
        ScoreLayout {
            notes,
            units,
            total_beats: cursor,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::{DEFAULT_MAX_PITCH, DEFAULT_MIN_PITCH};
    use crate::note::{NoteValue, ScoreNote};
    use crate::score::{LyricUnit, Score};

    fn mn_demo() -> Score {
        Score {
            item_name: "mn_demo".to_string(),
            prompt_audio: None,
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
            metadata: serde_json::json!({}),
        }
    }

    #[test]
    fn mn_demo_note_starts_and_durations() {
        let layout = mn_demo().layout();
        assert_eq!(layout.notes.len(), 3);
        assert_eq!(layout.notes[0].start_beats, 0.0);
        assert_eq!(
            layout.notes[0].duration_beats,
            NoteValue::Note8.quarter_units()
        );
        assert_eq!(layout.notes[0].duration_beats, 0.5);
        assert_eq!(layout.notes[1].start_beats, 0.5);
        assert_eq!(layout.notes[1].duration_beats, 0.5);
        assert_eq!(layout.notes[2].start_beats, 1.0);
        assert_eq!(
            layout.notes[2].duration_beats,
            NoteValue::Note4.quarter_units()
        );
        assert_eq!(layout.notes[2].duration_beats, 1.0);
        assert_eq!(layout.total_beats, 2.0);
        assert_eq!(layout.notes[0].token, "<NOTE_8>");
        assert_eq!(layout.notes[1].token, "<NOTE_8>");
        assert_eq!(layout.notes[2].token, "<NOTE_4>");
        assert_eq!(layout.notes[0].unit_index, 0);
        assert_eq!(layout.notes[0].note_index, 0);
        assert_eq!(layout.notes[1].unit_index, 0);
        assert_eq!(layout.notes[1].note_index, 1);
        assert_eq!(layout.notes[2].unit_index, 1);
        assert_eq!(layout.notes[2].note_index, 0);
    }

    #[test]
    fn mn_demo_unit_spans() {
        let layout = mn_demo().layout();
        assert_eq!(layout.units.len(), 2);
        assert_eq!(layout.units[0].text, "би");
        assert_eq!(layout.units[0].start_beats, 0.0);
        assert_eq!(layout.units[0].duration_beats, 1.0);
        assert_eq!(layout.units[1].text, "хайр");
        assert_eq!(layout.units[1].start_beats, 1.0);
        assert_eq!(layout.units[1].duration_beats, 1.0);
    }

    #[test]
    fn hit_note_at_beat_ignores_pitch() {
        let layout = mn_demo().layout();
        assert_eq!(layout.hit_note_at_beat(0.25), Some((0, 0)));
        assert_eq!(layout.hit_note_at_beat(0.75), Some((0, 1)));
        assert_eq!(layout.hit_note_at_beat(1.2), Some((1, 0)));
        assert_eq!(layout.hit_note_at_beat(2.1), None);
    }

    #[test]
    fn resize_handle_is_the_right_edge() {
        let layout = mn_demo().layout();
        assert!(layout.hit_resize_handle(0.48, 60, 0.1));
        assert!(layout.hit_resize_handle(0.5, 60, 0.1));
        assert!(layout.hit_resize_handle(0.58, 60, 0.1));
        assert!(!layout.hit_resize_handle(0.1, 60, 0.1));
        assert!(!layout.hit_resize_handle(0.48, 67, 0.1));
    }

    #[test]
    fn default_pitch_range_expands_to_include_notes() {
        let layout = mn_demo().layout();
        assert_eq!(
            layout.visible_pitch_range(),
            (DEFAULT_MIN_PITCH, DEFAULT_MAX_PITCH)
        );

        let mut high = mn_demo();
        high.units[1].notes[0].midi_pitch = 90;
        assert_eq!(high.layout().visible_pitch_range(), (DEFAULT_MIN_PITCH, 90));

        let mut low = mn_demo();
        low.units[0].notes[0].midi_pitch = 40;
        assert_eq!(low.layout().visible_pitch_range(), (40, DEFAULT_MAX_PITCH));
    }
}
