use crate::error::ScoreError;
use crate::note::{NoteValue, ScoreNote};
use crate::score::{LyricUnit, Score, normalize_unit_text};

impl Score {
    fn apply_edit(
        &mut self,
        f: impl FnOnce(&mut Score) -> Result<(), ScoreError>,
    ) -> Result<(), ScoreError> {
        let mut next = self.clone();
        f(&mut next)?;
        next.validate()?;
        *self = next;
        Ok(())
    }

    fn unit_mut(score: &mut Score, unit: usize) -> Result<&mut LyricUnit, ScoreError> {
        score
            .units
            .get_mut(unit)
            .ok_or(ScoreError::UnitIndexOutOfRange { unit })
    }

    fn note_mut(score: &mut Score, unit: usize, note: usize) -> Result<&mut ScoreNote, ScoreError> {
        let lyric = Self::unit_mut(score, unit)?;
        lyric
            .notes
            .get_mut(note)
            .ok_or(ScoreError::NoteIndexOutOfRange { unit, note })
    }

    /// Append a new unit at the end with one note.
    pub fn add_unit(&mut self, text: &str, pitch: u8, value: NoteValue) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            let text = normalize_unit_text(text)?;
            score.units.push(LyricUnit {
                text,
                notes: vec![ScoreNote {
                    midi_pitch: pitch,
                    note_value: value,
                }],
            });
            Ok(())
        })
    }

    /// Add a note to an existing unit (melisma).
    pub fn add_note_to_unit(
        &mut self,
        unit: usize,
        pitch: u8,
        value: NoteValue,
    ) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            Self::unit_mut(score, unit)?.notes.push(ScoreNote {
                midi_pitch: pitch,
                note_value: value,
            });
            Ok(())
        })
    }

    /// Remove note; if the unit has no notes left, remove the unit.
    pub fn remove_note(&mut self, unit: usize, note: usize) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            let lyric = Self::unit_mut(score, unit)?;
            if note >= lyric.notes.len() {
                return Err(ScoreError::NoteIndexOutOfRange { unit, note });
            }
            lyric.notes.remove(note);
            if lyric.notes.is_empty() {
                score.units.remove(unit);
            }
            Ok(())
        })
    }

    pub fn set_unit_text(&mut self, unit: usize, text: &str) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            let text = normalize_unit_text(text)?;
            Self::unit_mut(score, unit)?.text = text;
            Ok(())
        })
    }

    pub fn set_note_value(
        &mut self,
        unit: usize,
        note: usize,
        value: NoteValue,
    ) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            Self::note_mut(score, unit, note)?.note_value = value;
            Ok(())
        })
    }

    pub fn set_note_pitch(
        &mut self,
        unit: usize,
        note: usize,
        pitch: u8,
    ) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            Self::note_mut(score, unit, note)?.midi_pitch = pitch;
            Ok(())
        })
    }

    pub fn set_bpm(&mut self, bpm: u16) -> Result<(), ScoreError> {
        self.apply_edit(|score| {
            score.bpm = bpm;
            Ok(())
        })
    }

    /// Move the flattened note at `from` so it sits at `to` (0..=len-1).
    /// Returns the new `(unit, note)` index of the moved note.
    pub fn move_linear_note(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(usize, usize), ScoreError> {
        self.apply_edit(|score| {
            let mut flats = flatten_notes(score)?;
            if from >= flats.len() {
                return Err(ScoreError::NoteIndexOutOfRange {
                    unit: 0,
                    note: from,
                });
            }
            let dest = to.min(flats.len() - 1);
            if from == dest {
                return Ok(());
            }
            let item = flats.remove(from);
            flats.insert(dest, item);
            rebuild_units(score, flats);
            Ok(())
        })?;
        let dest = {
            let total: usize = self.units.iter().map(|unit| unit.notes.len()).sum();
            to.min(total.saturating_sub(1))
        };
        linear_to_unit_note(self, dest)
    }
}

struct FlatNote {
    text: String,
    note: ScoreNote,
}

fn flatten_notes(score: &Score) -> Result<Vec<FlatNote>, ScoreError> {
    let mut flats = Vec::new();
    for (unit_index, unit) in score.units.iter().enumerate() {
        if unit.notes.is_empty() {
            return Err(ScoreError::EmptyNotes { unit: unit_index });
        }
        for note in &unit.notes {
            flats.push(FlatNote {
                text: unit.text.clone(),
                note: *note,
            });
        }
    }
    if flats.is_empty() {
        return Err(ScoreError::EmptyUnits);
    }
    Ok(flats)
}

fn rebuild_units(score: &mut Score, flats: Vec<FlatNote>) {
    let mut units: Vec<LyricUnit> = Vec::new();
    for flat in flats {
        if let Some(last) = units.last_mut()
            && last.text == flat.text
        {
            last.notes.push(flat.note);
            continue;
        }
        units.push(LyricUnit {
            text: flat.text,
            notes: vec![flat.note],
        });
    }
    score.units = units;
}

fn linear_to_unit_note(score: &Score, linear: usize) -> Result<(usize, usize), ScoreError> {
    let mut cursor = 0;
    for (unit_index, unit) in score.units.iter().enumerate() {
        if linear < cursor + unit.notes.len() {
            return Ok((unit_index, linear - cursor));
        }
        cursor += unit.notes.len();
    }
    Err(ScoreError::NoteIndexOutOfRange {
        unit: 0,
        note: linear,
    })
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use crate::error::ScoreError;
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
    fn add_unit_appends_spoken_token_note() {
        let mut score = mn_demo();
        score
            .add_unit("la", 72, NoteValue::Note8)
            .expect("add spoken unit");
        assert_eq!(score.units.len(), 3);
        assert_eq!(score.units[2].text, "la");
        assert_eq!(score.units[2].notes.len(), 1);
        assert_eq!(score.units[2].notes[0].midi_pitch, 72);
        assert_eq!(score.units[2].notes[0].note_value, NoteValue::Note8);
        score.validate().expect("valid after add_unit");
    }

    #[test]
    fn add_melisma_appends_note_on_existing_unit() {
        let mut score = mn_demo();
        score
            .add_note_to_unit(0, 62, NoteValue::Note16)
            .expect("add melisma");
        assert_eq!(score.units[0].notes.len(), 3);
        assert_eq!(score.units[0].notes[2].midi_pitch, 62);
        assert_eq!(score.units[0].notes[2].note_value, NoteValue::Note16);
        score.validate().expect("valid after melisma");
    }

    #[test]
    fn remove_last_note_drops_unit() {
        let mut score = mn_demo();
        score.remove_note(1, 0).expect("remove last note of unit 1");
        assert_eq!(score.units.len(), 1);
        assert_eq!(score.units[0].text, "би");
        score.validate().expect("valid after dropping unit");
    }

    #[test]
    fn reject_pitch_zero_on_spoken_la() {
        let mut score = mn_demo();
        score.add_unit("ла", 60, NoteValue::Note8).expect("add ла");
        let err = score.set_note_pitch(2, 0, 0).expect_err("pitch 0 on ла");
        assert!(matches!(
            err,
            ScoreError::SpokenRequiresNonzeroPitch { unit: 2 }
        ));
        assert_eq!(score.units[2].notes[0].midi_pitch, 60);

        let err = score
            .add_unit("ла", 0, NoteValue::Note8)
            .expect_err("add ла at pitch 0");
        assert!(matches!(
            err,
            ScoreError::SpokenRequiresNonzeroPitch { unit: 3 }
        ));
        assert_eq!(score.units.len(), 3);
    }

    #[test]
    fn reject_empty_unit_text() {
        let mut score = mn_demo();
        let err = score.set_unit_text(0, "").expect_err("empty text");
        assert!(matches!(err, ScoreError::EmptyUnitText));
        assert_eq!(score.units[0].text, "би");

        let err = score.set_unit_text(0, "   ").expect_err("whitespace text");
        assert!(matches!(err, ScoreError::EmptyUnitText));
        assert_eq!(score.units[0].text, "би");
    }

    #[test]
    fn hit_note_on_mn_demo() {
        let layout = mn_demo().layout();
        assert_eq!(layout.hit_note(0.25, 60), Some((0, 0)));
        assert_eq!(layout.hit_note(1.2, 67), Some((1, 0)));
        assert_eq!(layout.hit_note(0.25, 67), None);
        assert_eq!(layout.hit_note(0.5, 60), Some((0, 0)));
    }

    #[test]
    fn set_note_value_and_pitch_and_bpm() {
        let mut score = mn_demo();
        score
            .set_note_value(0, 0, NoteValue::Note4)
            .expect("set value");
        assert_eq!(score.units[0].notes[0].note_value, NoteValue::Note4);
        score.set_note_pitch(0, 0, 61).expect("set pitch");
        assert_eq!(score.units[0].notes[0].midi_pitch, 61);
        score.set_bpm(120).expect("set bpm");
        assert_eq!(score.bpm, 120);
        assert!(matches!(
            score.set_bpm(0),
            Err(ScoreError::BpmOutOfRange(0))
        ));
        assert_eq!(score.bpm, 120);
    }

    #[test]
    fn move_linear_note_reorders_and_keeps_lyrics() {
        let mut score = mn_demo();
        let moved = score.move_linear_note(0, 2).expect("move first to end");
        assert_eq!(moved, (2, 0));
        assert_eq!(score.units.len(), 3);
        assert_eq!(score.units[0].text, "би");
        assert_eq!(score.units[0].notes[0].midi_pitch, 64);
        assert_eq!(score.units[1].text, "хайр");
        assert_eq!(score.units[1].notes[0].midi_pitch, 67);
        assert_eq!(score.units[2].text, "би");
        assert_eq!(score.units[2].notes[0].midi_pitch, 60);
        score.validate().expect("valid after reorder");

        let back = score.move_linear_note(2, 0).expect("move back");
        assert_eq!(back, (0, 0));
        assert_eq!(score.units[0].notes[0].midi_pitch, 60);
        assert_eq!(score.units[0].notes[1].midi_pitch, 64);
        assert_eq!(score.units[0].text, "би");
    }

    #[test]
    fn out_of_range_indices_error() {
        let mut score = mn_demo();
        assert!(matches!(
            score.remove_note(9, 0),
            Err(ScoreError::UnitIndexOutOfRange { unit: 9 })
        ));
        assert!(matches!(
            score.remove_note(0, 9),
            Err(ScoreError::NoteIndexOutOfRange { unit: 0, note: 9 })
        ));
        assert_eq!(score.units.len(), 2);
    }
}
