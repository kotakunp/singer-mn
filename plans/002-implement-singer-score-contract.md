# Plan 002: Implement singer-score (VocalRender JSON contract)

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving to the
> next step. If anything in the "STOP conditions" section occurs, stop and
> report — do not improvise. Do **not** update `plans/README.md`.
>
> **Drift check (run first)**:
> `git diff --stat HEAD -- crates/singer-score Cargo.toml`
> Plan 001 must be DONE: `crates/singer-score/src/lib.rs` exists and
> exports `workspace_ok`. If that function is already gone and real score
> types exist, STOP (already implemented).

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: LOW
- **Depends on**: plans/001-create-workspace-and-verification-baseline.md
- **Category**: direction
- **Planned at**: after 001, 2026-08-19

## Why this matters

The workbench is a score editor. VocalRender will only accept a strict
document. If types live in the GPUI crate, tests need a window and the
model will rot. `singer-score` is the source of truth: 12 note tokens,
lyric units that own notes (melisma), flatten to
`word`/`pitch`/`note`/`pitch2word`/`bpm`.

## Current state

After plan 001, `crates/singer-score/src/lib.rs` only has `workspace_ok`.
Replace that module entirely.

Upstream contract (do not import Python). Authoring JSON
(`VocalRender-MN/examples/mn_score_input.json`):

```json
{
  "item_name": "mn_demo",
  "prompt_audio": "data/raw/native_speech/demo_prompt.wav",
  "bpm": 96,
  "units": [
    {
      "text": "би",
      "notes": [
        {"midi_pitch": 60, "note_value": "<NOTE_8>"},
        {"midi_pitch": 64, "note_value": "<NOTE_8>"}
      ]
    },
    {
      "text": "хайр",
      "notes": [
        {"midi_pitch": 67, "note_value": "<NOTE_4>"}
      ]
    }
  ],
  "metadata": {
    "research_note": "Orthographic lyrics are preserved; pronunciation remains unresolved."
  }
}
```

Flattened export (`VocalRender-MN/tests/fixtures/scores/mn_score_expected_core.json` shape):

```json
{
  "item_name": "mn_fixture",
  "word": ["би", "хайр", "би", "AP"],
  "pitch": [60, 64, 67, 69, 0],
  "note": ["<NOTE_8>", "<NOTE_8>", "<NOTE_8>", "<NOTE_4>", "<NOTE_4>"],
  "pitch2word": [0, 1, 1, 2, 3],
  "bpm": 96
}
```

Token map from `VocalRender-MN/src/vocalrender/model/svs_utils.py`:

| Token | Quarter-note units |
|-------|--------------------|
| `<NOTE_32>` | 0.125 |
| `<NOTE_DOT_32>` | 0.1875 |
| `<NOTE_16>` | 0.25 |
| `<NOTE_DOT_16>` | 0.375 |
| `<NOTE_8>` | 0.5 |
| `<NOTE_DOT_8>` | 0.75 |
| `<NOTE_4>` | 1.0 |
| `<NOTE_DOT_4>` | 1.5 |
| `<NOTE_2>` | 2.0 |
| `<NOTE_DOT_2>` | 3.0 |
| `<NOTE_1>` | 4.0 |
| `<NOTE_DOT_1>` | 6.0 |

BPM: integer 1..=255.
MIDI pitch: 0..=127. Pitch `0` is allowed only when the unit text is a
silence marker: `AP`, `SP`, or `<REST>` (case-insensitive; store `AP`/`SP`
uppercased, keep `<REST>` as `<REST>`).
Non-silence units must have pitch != 0.

Dependencies to add to `crates/singer-score/Cargo.toml`:

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"

[dev-dependencies]
pretty_assertions = "1"
```

Do **not** add gpui.

## Commands you will need

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
Set-Location C:\Users\kotak\Desktop\singer-mn
cargo test -p singer-score
cargo test --workspace
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Scope

**In scope**:

- `crates/singer-score/Cargo.toml`
- `crates/singer-score/src/lib.rs`
- `crates/singer-score/src/note.rs`
- `crates/singer-score/src/score.rs`
- `crates/singer-score/src/export.rs`
- `crates/singer-score/src/error.rs`
- `crates/singer-score/tests/roundtrip.rs`
- `crates/singer-score/tests/fixtures/mn_score_input.json`
- `crates/singer-app/src/main.rs` — only if `workspace_ok` is removed; update
  the placeholder to call something that still compiles (e.g. parse a
  hardcoded empty check). Prefer updating `main.rs` to:

```rust
fn main() {
    println!("singer-mn {}", env!("CARGO_PKG_VERSION"));
}
```

**Out of scope**: GPUI, file picker UI, inference, phoneme types, Python.

## Git workflow

- Commit: `feat: add singer-score VocalRender JSON contract`
- Do not push.

## Steps

### Step 1: Modules

`src/error.rs` — `ScoreError` via `thiserror` with variants at least:

- `EmptyItemName`
- `ItemNameLooksLikePath`
- `BpmOutOfRange(u16)`
- `EmptyUnits`
- `EmptyUnitText`
- `EmptyNotes { unit: usize }`
- `UnknownNoteToken(String)`
- `PitchOutOfRange(u8)`
- `SilenceRequiresZeroPitch { unit: usize }`
- `SpokenRequiresNonzeroPitch { unit: usize }`
- `Json(#[from] serde_json::Error)`

`src/note.rs` — `NoteValue` enum (not strings in the rest of the crate):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum NoteValue {
    Note1, Note2, Note4, Note8, Note16, Note32,
    Dot1, Dot2, Dot4, Dot8, Dot16, Dot32,
}
```

Implement `NoteValue::from_token("&str") -> Result<Self, ScoreError>`
matching the exact tokens above (including angle brackets).
`NoteValue::as_token(&self) -> &'static str`.
`NoteValue::quarter_units(self) -> f64` using the table.
`NoteValue::ALL: [NoteValue; 12]`.

Serde: serialize/deserialize as the token string (`"<NOTE_8>"`), not as
externally tagged enum. Use `serialize_with` / `deserialize_with` or a
custom impl so JSON stays VocalRender-native.

`ScoreNote { midi_pitch: u8, note_value: NoteValue }` with serde names
`midi_pitch` and `note_value`.

`src/score.rs` — types:

```rust
pub struct LyricUnit {
    pub text: String,
    pub notes: Vec<ScoreNote>,
}

pub struct Score {
    pub item_name: String,
    pub prompt_audio: Option<String>,
    pub bpm: u16,
    pub units: Vec<LyricUnit>,
    pub metadata: serde_json::Value, // default {}
}
```

`Score::validate(&self) -> Result<(), ScoreError>` enforces the rules
above. `Score::from_json_str`, `Score::to_json_string` (pretty).
`Score::from_path` / `to_path` using `std::fs`.

`fn is_silence_marker(text: &str) -> bool`.
`fn normalize_unit_text(text: &str) -> Result<String, ScoreError>`:
trim; if silence, canonicalize; otherwise require nonempty after trim
(do **not** implement Khalkha Unicode normalization — leave text as
trimmed authoring text).

`src/export.rs`:

```rust
pub struct VocalRenderEntry {
    pub item_name: String,
    pub word: Vec<String>,
    pub pitch: Vec<u8>,
    pub note: Vec<String>,
    pub pitch2word: Vec<usize>,
    pub bpm: u16,
}

impl Score {
    pub fn to_vocalrender_entry(&self) -> Result<VocalRenderEntry, ScoreError>;
}
```

Flatten in unit order: for each unit index `i`, for each note, push
pitch, token, and `i` onto `pitch2word`. `word` is one string per unit.

`src/lib.rs` re-exports public types. Delete `workspace_ok`.

Copy the authoring JSON above into
`crates/singer-score/tests/fixtures/mn_score_input.json` (same bytes as
shown; `prompt_audio` may stay as the relative string).

### Step 2: Tests

In `src/note.rs` or `src/score.rs` unit tests:

1. every `NoteValue::ALL` token round-trips
2. unknown token `NOTE_8` (missing brackets) errors
3. bpm 0 and 256 error
4. empty units error
5. silence with pitch 60 errors
6. lyric `би` with pitch 0 errors
7. `mn_demo` flatten: words `["би","хайр"]`, pitches `[60,64,67]`,
   notes `["<NOTE_8>","<NOTE_8>","<NOTE_4>"]`, pitch2word `[0,0,1]`,
   bpm 96

Integration `tests/roundtrip.rs`:

- read `tests/fixtures/mn_score_input.json`
- parse `Score`
- `to_vocalrender_entry` matches the flatten above
- `to_json_string` then parse again equals original fields
  (`item_name`, `bpm`, unit texts, pitches, tokens)

Use `pretty_assertions::assert_eq`.

Also add a test that reconstructs the expected_core *shape* from a
programmatic `Score` with four units: `би` (60 NOTE_8), `хайр` (64
NOTE_8 + 67 NOTE_8), `би` (69 NOTE_4), `AP` (0 NOTE_4) → the arrays in
`mn_score_expected_core.json`.

### Step 3: Fix singer-app compile

`workspace_ok` is gone. Update `crates/singer-app/src/main.rs` as specified
in Scope.

### Step 4: Verify and commit

Run the command table. Commit
`feat: add singer-score VocalRender JSON contract`.

## Test plan

New tests listed in Step 2. Pattern: plain `#[test]` in the crate + one
integration file. No snapshots.

Verification: `cargo test -p singer-score` — all new tests pass.

## Done criteria

- [ ] `cargo test --workspace` exits 0
- [ ] `cargo fmt --all --check` and clippy `-D warnings` exit 0
- [ ] `rg "workspace_ok" crates` finds nothing
- [ ] Fixture file exists and parses
- [ ] No gpui dependency
- [ ] `Cargo.lock` updated is allowed

## STOP conditions

- Plan 001 files are missing.
- You believe you must call Python or load VocalRender token maps at
  runtime. Do not. Hardcode the 12 tokens.
- Serde cannot be added (network). STOP and report.
- You need to invent millisecond durations.

## Maintenance notes

UI (004/005) must store `Score`, not `VocalRenderEntry`. Export is one
function. If VocalRender adds tokens, extend `NoteValue::ALL` and the
table together.
