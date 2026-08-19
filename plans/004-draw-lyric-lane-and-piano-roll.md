# Plan 004: Draw lyric lane + snap-grid piano roll from a score

> **Executor instructions**: Follow this plan step by step. Run every
> verification command and confirm the expected result before moving to the
> next step. If anything in the "STOP conditions" section occurs, stop and
> report — do not improvise. Do **not** update `plans/README.md`.
>
> **Drift check (run first)**: confirm `singer-score` has `Score` /
> `NoteValue` and `singer-app` has `Theme` + `Workspace` + gpui 0.2.2.
> If a piano roll module already exists, STOP.

## Status

- **Priority**: P1
- **Effort**: L
- **Risk**: MED
- **Depends on**: plans/002-implement-singer-score-contract.md, plans/003-open-gpui-shell-with-theme-tokens.md
- **Category**: direction
- **Planned at**: after 002 and 003, 2026-08-19

## Why this matters

This is the Synthesizer V–like surface: lyrics on top, notes on a pitch
grid whose widths are **exactly** VocalRender note tokens. One musical
coordinate model (Futureboard DESIGN: ruler, grid, notes, and hit-testing
share the same transform). v1 is read-only: load the bundled fixture and
draw it. Editing is plan 005.

## Current state

- `Score` + `NoteValue::quarter_units()` exist (002).
- `Workspace` is empty middle panel (003).
- Fixture to embed (copy into `crates/singer-app/src/fixtures/mn_demo.json`):
  the `mn_demo` JSON from plan 002 (би + хайр).

Coordinate model (implement in `singer-score` or a small `layout` module
in the app — prefer **singer-score** so it is testable without GPUI):

```
beat 0 at the left of the first note.
width_beats(note) = NoteValue::quarter_units()
x_beats(note) = sum of previous notes' quarter_units in score order
y = midi pitch (C4 = 60). Screen Y increases downward, so
    y_px = (max_pitch_shown - midi) * pitch_px
```

Constants (name them):

- `PITCH_PX: f32 = 16.0`
- `BEAT_PX: f32 = 80.0`  // pixels per quarter-note unit
- `LYRIC_H: f32 = 28.0`
- Visible pitch range for v1: MIDI 48..=84 (C3–C6). Notes outside still
  exist in the document; clamp or expand the range to include them.

Futureboard rules to honor:

- Bar lines lead, beats support, subdivisions recede (draw bar every 4
  quarter-units, beat every 1, no 16th grid required in v1).
- Headers (pitch names) and scrollable grid are separate columns: 48px
  pitch gutter on the left, roll on the right.
- Do not put `rgb` literals in the roll; use `Theme`.
- `render` must not read the filesystem. Load the fixture once at
  `Workspace::new` via `include_str!`.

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

- `crates/singer-score/src/layout.rs` (new) + re-export
- `crates/singer-score` tests for layout
- `crates/singer-app/src/fixtures/mn_demo.json`
- `crates/singer-app/src/roll.rs`
- `crates/singer-app/src/workspace.rs` (wire roll + lyric lane)
- `crates/singer-app/src/main.rs` only if constructor changes

**Out of scope**: mouse editing (005), scroll/zoom beyond a simple
`overflow_scroll` if needed, playhead, audio, inference.

## Git workflow

- Commit: `feat: draw lyric lane and token-snapped piano roll`
- Do not push.

## Steps

### Step 1: Layout math in singer-score (no GPUI)

`crates/singer-score/src/layout.rs`:

```rust
pub struct PlacedNote {
    pub unit_index: usize,
    pub note_index: usize,
    pub midi_pitch: u8,
    pub start_beats: f64,
    pub duration_beats: f64,
    pub token: &'static str,
}

pub struct PlacedUnit {
    pub unit_index: usize,
    pub text: String,
    pub start_beats: f64,
    pub duration_beats: f64,
}

pub struct ScoreLayout {
    pub notes: Vec<PlacedNote>,
    pub units: Vec<PlacedUnit>,
    pub total_beats: f64,
}

impl Score {
    pub fn layout(&self) -> ScoreLayout { ... }
}
```

Walk units in order, notes in order (the same flatten order as export).
A unit's `start_beats` is its first note's start; `duration_beats` is the
sum of its notes.

Tests:

- `mn_demo`: first note start 0 dur 0.5; second start 0.5 dur 0.5;
  third start 1.0 dur 1.0; total 2.0
- unit 0 (би) start 0 dur 1.0; unit 1 start 1.0 dur 1.0

### Step 2: Embed fixture

Write `crates/singer-app/src/fixtures/mn_demo.json` identical to the
authoring JSON in plan 002.

In `Workspace::new` / constructor:

```rust
let score = singer_score::Score::from_json_str(include_str!("fixtures/mn_demo.json"))
    .expect("bundled fixture must parse");
```

Update status to `mn_demo · 96 BPM` (use the score's item_name and bpm).
Do not claim a file path unless you actually loaded from disk.

### Step 3: `roll.rs` GPUI view

A `ScoreRoll` struct holding `Score` and `Theme` (or `Entity<Workspace>`
read). `impl Render`:

1. Horizontal lyric lane (`LYRIC_H`): one child `div` per `PlacedUnit`,
   `absolute` / or flex-none with `w(px(duration_beats * BEAT_PX))`.
   Show `unit.text`. Background `theme.lyric_fill`, text `theme.text`.
2. Piano roll below:
   - left gutter: pitch labels every 12 semitones (C3, C4, C5, C6)
   - grid: vertical lines at each integer beat (muted) and every 4 beats
     (brighter border)
   - one `div` per `PlacedNote`:
     - left = `start_beats * BEAT_PX` (+ gutter)
     - top = `(84 - midi) * PITCH_PX` if 84 is max visible
     - width = `duration_beats * BEAT_PX - 2` (1px gap)
     - height = `PITCH_PX - 2`
     - fill `theme.note_fill`
     - optional tiny label of token without brackets (`NOTE_8`) in muted text
       only if width > 40px

Use GPUI 0.2.2 positioning: `.absolute().left(px(..)).top(px(..)).w(px(..)).h(px(..))`
inside a `.relative()` parent sized to
`width = total_beats * BEAT_PX + gutter`,
`height = (84-48+1) * PITCH_PX`.

If the API uses `left(Length)` differently, adapt. Do not pull
gpui-component.

If the roll is wider than the window, wrap the right pane in
`.overflow_scroll()` so it is usable.

### Step 4: Wire Workspace

Middle band of `Workspace::render` hosts `ScoreRoll` (as a child view via
`cx.new` in the constructor, stored as `Entity<ScoreRoll>`, and
`.child(self.roll.clone())` — **or** draw the roll inline from
`workspace.score.layout()` without a second entity). Inline is simpler;
prefer inline unless the file exceeds ~250 lines, then split.

Do not run layout math inside a loop more than once per render: call
`self.score.layout()` once at the top of `render`.

### Step 5: Verify and commit

`cargo test --workspace` must include the new layout tests.
`cargo build -p singer-app` exits 0.

Commit `feat: draw lyric lane and token-snapped piano roll`.

## Test plan

Layout tests in `singer-score` (Step 1). No GPU screenshot tests.

## Done criteria

- [ ] `cargo test --workspace` exits 0 including layout tests
- [ ] `cargo build -p singer-app` exits 0
- [ ] fmt + clippy `-D warnings` exit 0
- [ ] Fixture is `include_str!`, not a runtime path to VocalRender-MN
- [ ] Note widths come only from `NoteValue::quarter_units`
- [ ] No millisecond duration fields

## STOP conditions

- 002 or 003 missing.
- You start storing `start_ms` / pixel-dragged widths as document state.
- You add gpui-component or a Futureboard crate.
- `absolute` positioning is unavailable in 0.2.2 after you read docs —
  fall back to a horizontal `flex` of note divs (still using
  `w(px(duration * BEAT_PX))`) and report the fallback in NOTES. That
  fallback is allowed.

## Maintenance notes

Hit-testing in 005 must use `ScoreLayout` (beats × pitch), not raw
mouse-to-div guesses that disagree with drawing. If you add zoom later,
change `BEAT_PX` / `PITCH_PX` only; do not fork a second coordinate
system.
