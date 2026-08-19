# Plan 005: Edit notes and lyrics; write JSON back to disk

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving to the
> next step. If anything in the "STOP conditions" section occurs, stop and
> report — do not improvise. Do **not** update `plans/README.md`.
>
> **Drift check (run first)**: `Score::layout` exists and the app draws
> the roll from a `Score`. If click-to-add and lyric editing already
> exist, STOP.

## Status

- **Priority**: P1
- **Effort**: M
- **Risk**: MED
- **Depends on**: plans/004-draw-lyric-lane-and-piano-roll.md
- **Category**: direction
- **Planned at**: after 004, 2026-08-19

## Why this matters

A viewer is not a workbench. v1 editing is small and honest: add/remove
token-quantized notes, type lyrics on a unit, save authoring JSON, export
flattened VocalRender JSON. No free-length dragging.

## Current state

- Document is `Score` in `Workspace`.
- Drawing uses `Score::layout()`.
- Futureboard: gestures commit once; Escape cancels; UI must not lie;
  drawing and hit-testing share the transform.

## Commands you will need

```powershell
$env:Path = "C:\Users\kotak\.cargo\bin;" + $env:Path
Set-Location C:\Users\kotak\Desktop\singer-mn
cargo test --workspace
cargo build -p singer-app
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Scope

**In scope**:

- `crates/singer-score/src/edit.rs` (pure mutations + tests)
- `crates/singer-score/src/lib.rs` (re-export)
- `crates/singer-app/src/workspace.rs` / `roll.rs` (hit-test + keys)
- `crates/singer-app/src/actions.rs` if you register GPUI actions
- Optional: save to `C:\Users\kotak\Desktop\singer-mn\out\score.json`
  and `out/vocalrender.json` (create `out/` at save time). Add `out/` to
  `.gitignore`.

**Out of scope**: undo stack, MIDI import, inference, phoneme editor,
dragging note length in milliseconds, file-open dialog (hardcode save
path or a `scores/` folder in the repo).

## Git workflow

- Commit: `feat: edit token notes and lyrics; export vocalrender json`
- Do not push.

## Steps

### Step 1: Pure edits in singer-score

`edit.rs` functions (all validate after mutate):

```rust
impl Score {
    /// Append a new unit at the end with one note.
    pub fn add_unit(&mut self, text: &str, pitch: u8, value: NoteValue) -> Result<(), ScoreError>;

    /// Add a note to an existing unit (melisma).
    pub fn add_note_to_unit(&mut self, unit: usize, pitch: u8, value: NoteValue) -> Result<(), ScoreError>;

    /// Remove note; if the unit has no notes left, remove the unit.
    pub fn remove_note(&mut self, unit: usize, note: usize) -> Result<(), ScoreError>;

    pub fn set_unit_text(&mut self, unit: usize, text: &str) -> Result<(), ScoreError>;

    pub fn set_note_value(&mut self, unit: usize, note: usize, value: NoteValue) -> Result<(), ScoreError>;

    pub fn set_note_pitch(&mut self, unit: usize, note: usize, pitch: u8) -> Result<(), ScoreError>;

    pub fn set_bpm(&mut self, bpm: u16) -> Result<(), ScoreError>;
}
```

Hit-test helper (beats / midi, not pixels):

```rust
impl ScoreLayout {
    /// Nearest note whose [start, start+dur) contains `beat` and
    /// midi == pitch. None if empty cell.
    pub fn hit_note(&self, beat: f64, pitch: u8) -> Option<(usize, usize)>;
}
```

Tests: add unit, add melisma, remove last note drops unit, reject pitch 0
on `ла`, reject unknown empty text, hit_note on mn_demo at beat 0.25
pitch 60 → (0,0); beat 1.2 pitch 67 → (1,0).

### Step 2: Pixel → (beat, pitch)

In the app, one function using the same constants as 004
(`BEAT_PX`, `PITCH_PX`, gutter, max pitch 84):

```rust
fn pointer_to_score(pos: Point<Pixels>, /* origin of roll */) -> Option<(f64, u8)>
```

Put constants in one place (`roll.rs` or `coords.rs`) so draw and
hit-test cannot drift. If 004 already has them, move them to
`coords.rs` and import from both.

### Step 3: Interaction (honest, minimal)

Implement with GPUI 0.2.2 mouse/keyboard APIs (`on_mouse_down`,
`on_key_down`, or `cx.listener`). Adapt to the 0.2.2 names.

- **Left click empty cell**: `add_unit("la", pitch, NoteValue::Note8)`
  (ASCII `la` is fine; user can edit text).
- **Left click existing note**: select it (store `Option<(unit, note)>`).
  Selected note uses `theme.accent` fill. Only one selection.
- **Delete or Backspace** with a selection: `remove_note`.
- **Q W E R T Y** change selected note value:
  Q=`Note1`, W=`Note2`, E=`Note4`, R=`Note8`, T=`Note16`, Y=`Note32`.
- **Period `.`**: toggle dotted on the selected note (Note8 ↔ Dot8, etc.).
  If already dotted, go back to undotted of same base.
- **Up/Down**: `set_note_pitch` ±1, clamp 0..=127, still enforce silence
  rules.
- **Enter** on a selected note: start lyric edit for that unit. Simplest
  honest approach: a single-line field in the **top chrome** bound to the
  selected unit text (not an in-note IME unless 0.2.2 makes that easy).
  Commit on Enter, cancel on Escape, restore previous text.
- **S**: write `out/score.json` (authoring) and `out/vocalrender.json`
  (flattened `VocalRenderEntry` as JSON). Create `out/` if needed.
  Update status to `Saved out/score.json` or the error string. Never
  pretend save succeeded.

Do not implement click-drag length. Click-drag pitch (move note) is
optional; skip if it risks fighting selection.

While the lyric field is focused, ignore QWERTY note shortcuts
(Futureboard: never fire editor commands while typing).

### Step 4: Verify and commit

`cargo test --workspace` includes edit/hit tests.
`cargo build -p singer-app` exits 0.
Add `/out` to `.gitignore`.

Commit `feat: edit token notes and lyrics; export vocalrender json`.

## Test plan

All behavioral tests live in `singer-score` (Step 1). The app is
integration-by-hand. Do not add flaky window tests.

## Done criteria

- [ ] `cargo test --workspace` exits 0
- [ ] `cargo build -p singer-app` exits 0
- [ ] fmt + clippy `-D warnings` exit 0
- [ ] `/out` is gitignored
- [ ] Save writes both authoring and flattened JSON
- [ ] Note values can only be the 12 tokens
- [ ] No duration-in-milliseconds API

## STOP conditions

- 004 missing.
- You need an undo crate or a full command registry to finish v1. Skip
  undo; do not stall.
- GPUI 0.2.2 has no usable key handler after you search the crate docs —
  implement click add/remove only, put keybindings in NOTES as deferred,
  and still deliver save (e.g. a visible "Save" `div` with `on_mouse_down`).
  That fallback is allowed. Fake keybindings that do not work are not.

## Maintenance notes

Next (not this plan): file open, undo, call
`VocalRender-MN/scripts/mn/prepare_score.py` and infer. Keep `edit.rs`
free of GPUI so those stay testable.
