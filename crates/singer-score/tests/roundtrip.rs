use std::path::PathBuf;

use pretty_assertions::assert_eq;
use singer_score::{LyricUnit, NoteValue, Score, ScoreNote};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mn_score_input.json")
}

#[test]
fn fixture_parses_flattens_and_round_trips() {
    let score = Score::from_path(fixture_path()).expect("fixture should parse");
    let entry = score
        .to_vocalrender_entry()
        .expect("fixture should flatten");
    assert_eq!(entry.word, ["би", "хайр"]);
    assert_eq!(entry.pitch, [60, 64, 67]);
    assert_eq!(entry.note, ["<NOTE_8>", "<NOTE_8>", "<NOTE_4>"]);
    assert_eq!(entry.pitch2word, [0, 0, 1]);
    assert_eq!(entry.bpm, 96);

    let json = score.to_json_string().expect("serialize score");
    let again = Score::from_json_str(&json).expect("reparse serialized score");
    assert_eq!(again.item_name, score.item_name);
    assert_eq!(again.bpm, score.bpm);
    assert_eq!(again.units.len(), score.units.len());
    for (got, expected) in again.units.iter().zip(&score.units) {
        assert_eq!(got.text, expected.text);
        assert_eq!(got.notes.len(), expected.notes.len());
        for (got_note, expected_note) in got.notes.iter().zip(&expected.notes) {
            assert_eq!(got_note.midi_pitch, expected_note.midi_pitch);
            assert_eq!(got_note.note_value, expected_note.note_value);
            assert_eq!(
                got_note.note_value.as_token(),
                expected_note.note_value.as_token()
            );
        }
    }
}

#[test]
fn programmatic_score_matches_expected_core_shape() {
    let score = Score {
        item_name: "mn_fixture".to_string(),
        prompt_audio: None,
        bpm: 96,
        units: vec![
            LyricUnit {
                text: "би".to_string(),
                notes: vec![ScoreNote {
                    midi_pitch: 60,
                    note_value: NoteValue::Note8,
                }],
            },
            LyricUnit {
                text: "хайр".to_string(),
                notes: vec![
                    ScoreNote {
                        midi_pitch: 64,
                        note_value: NoteValue::Note8,
                    },
                    ScoreNote {
                        midi_pitch: 67,
                        note_value: NoteValue::Note8,
                    },
                ],
            },
            LyricUnit {
                text: "би".to_string(),
                notes: vec![ScoreNote {
                    midi_pitch: 69,
                    note_value: NoteValue::Note4,
                }],
            },
            LyricUnit {
                text: "AP".to_string(),
                notes: vec![ScoreNote {
                    midi_pitch: 0,
                    note_value: NoteValue::Note4,
                }],
            },
        ],
        metadata: Default::default(),
    };
    let entry = score
        .to_vocalrender_entry()
        .expect("programmatic expected_core score");
    assert_eq!(entry.item_name, "mn_fixture");
    assert_eq!(entry.word, ["би", "хайр", "би", "AP"]);
    assert_eq!(entry.pitch, [60, 64, 67, 69, 0]);
    assert_eq!(
        entry.note,
        ["<NOTE_8>", "<NOTE_8>", "<NOTE_8>", "<NOTE_4>", "<NOTE_4>"]
    );
    assert_eq!(entry.pitch2word, [0, 1, 1, 2, 3]);
    assert_eq!(entry.bpm, 96);
}
