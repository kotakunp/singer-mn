use gpui::{
    App, Bounds, IntoElement, MouseDownEvent, ParentElement, Pixels, Point, Styled, Window, canvas,
    div, prelude::*, px,
};
use singer_score::{BEAT_PX, LYRIC_H, PITCH_GUTTER_PX, PITCH_PX, PlacedNote, ScoreLayout};

use crate::theme::Theme;

const TOKEN_LABEL_MIN_WIDTH: f32 = 40.0;
const NOTE_GAP_PX: f32 = 2.0;
/// Extra empty quarter-note units so there is always an empty cell to click.
const EMPTY_TAIL_BEATS: f64 = 8.0;
/// Right-edge handle width in pixels. Must match workspace hit-testing.
pub const RESIZE_HANDLE_PX: f32 = 14.0;

/// Live ghost used while click-dragging a new note in the empty tail.
#[derive(Clone, Copy)]
pub struct NotePreview {
    pub start_beats: f64,
    pub duration_beats: f64,
    pub midi_pitch: u8,
    pub token: &'static str,
}

pub fn pointer_to_score(
    pos: Point<Pixels>,
    origin: Point<Pixels>,
    min_pitch: u8,
    max_pitch: u8,
) -> Option<(f64, u8)> {
    let local_x = f32::from(pos.x - origin.x);
    let local_y = f32::from(pos.y - origin.y);
    if local_x < 0.0 || local_y < 0.0 {
        return None;
    }
    let beat = f64::from(local_x / BEAT_PX);
    let row = (local_y / PITCH_PX).floor();
    if row < 0.0 {
        return None;
    }
    let pitch = i32::from(max_pitch) - row as i32;
    if pitch < i32::from(min_pitch) || pitch > i32::from(max_pitch) {
        return None;
    }
    Some((beat, pitch as u8))
}

pub fn score_roll(
    layout: &ScoreLayout,
    theme: Theme,
    selected: Option<(usize, usize)>,
    preview: Option<NotePreview>,
    insert_beats: Option<f64>,
    on_mouse_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_bounds: impl Fn(Bounds<Pixels>, &mut App) + 'static,
) -> impl IntoElement {
    let (min_pitch, max_pitch) = layout.visible_pitch_range();
    let roll_w = beats_to_px(layout.total_beats + EMPTY_TAIL_BEATS);
    let roll_h = pitch_span_px(min_pitch, max_pitch);

    div()
        .flex()
        .flex_row()
        .flex_1()
        .min_h_0()
        .child(pitch_gutter(min_pitch, max_pitch, roll_h, theme))
        .child(
            div()
                .id("score-roll")
                .flex_1()
                .min_w_0()
                .overflow_scroll()
                .child(
                    div()
                        .relative()
                        .w(px(roll_w))
                        .min_w(px(roll_w))
                        .flex()
                        .flex_col()
                        .child(lyric_lane(layout, roll_w, theme))
                        .child(piano_grid(
                            PianoGrid {
                                layout,
                                min_pitch,
                                max_pitch,
                                roll_w,
                                roll_h,
                                theme,
                                selected,
                                preview,
                                insert_beats,
                            },
                            on_mouse_down,
                            on_bounds,
                        )),
                ),
        )
}

fn pitch_gutter(min_pitch: u8, max_pitch: u8, roll_h: f32, theme: Theme) -> impl IntoElement {
    div()
        .w(px(PITCH_GUTTER_PX))
        .flex_none()
        .flex()
        .flex_col()
        .bg(theme.bg_raised)
        .border_r_1()
        .border_color(theme.border)
        .child(
            div()
                .h(px(LYRIC_H))
                .flex_none()
                .border_b_1()
                .border_color(theme.border),
        )
        .child(div().relative().h(px(roll_h)).min_h(px(roll_h)).children(
            c_pitch_labels(min_pitch, max_pitch).map(|(midi, name)| {
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(midi_to_y(max_pitch, midi)))
                    .w(px(PITCH_GUTTER_PX))
                    .h(px(PITCH_PX))
                    .flex()
                    .items_center()
                    .justify_end()
                    .pr(px(6.))
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(name)
            }),
        ))
}

fn lyric_lane(layout: &ScoreLayout, roll_w: f32, theme: Theme) -> impl IntoElement {
    div()
        .relative()
        .h(px(LYRIC_H))
        .w(px(roll_w))
        .min_w(px(roll_w))
        .flex_none()
        .border_b_1()
        .border_color(theme.border)
        .children(layout.units.iter().map(|unit| {
            div()
                .absolute()
                .left(px(beats_to_px(unit.start_beats)))
                .top(px(0.))
                .w(px(beats_to_px(unit.duration_beats)))
                .h(px(LYRIC_H))
                .flex()
                .items_center()
                .px(px(6.))
                .overflow_hidden()
                .bg(theme.lyric_fill)
                .text_color(theme.text)
                .text_sm()
                .child(unit.text.clone())
        }))
}

struct PianoGrid<'a> {
    layout: &'a ScoreLayout,
    min_pitch: u8,
    max_pitch: u8,
    roll_w: f32,
    roll_h: f32,
    theme: Theme,
    selected: Option<(usize, usize)>,
    preview: Option<NotePreview>,
    insert_beats: Option<f64>,
}

fn piano_grid(
    grid: PianoGrid<'_>,
    on_mouse_down: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    on_bounds: impl Fn(Bounds<Pixels>, &mut App) + 'static,
) -> impl IntoElement {
    let PianoGrid {
        layout,
        min_pitch,
        max_pitch,
        roll_w,
        roll_h,
        theme,
        selected,
        preview,
        insert_beats,
    } = grid;
    let last_beat = (layout.total_beats + EMPTY_TAIL_BEATS).ceil() as i32;
    let beat_lines = (0..=last_beat).map(move |beat| {
        let is_bar = beat % 4 == 0;
        div()
            .absolute()
            .left(px(beat as f32 * BEAT_PX))
            .top(px(0.))
            .w(px(1.))
            .h(px(roll_h))
            .bg(if is_bar {
                theme.text_muted
            } else {
                theme.border
            })
    });
    let pitch_lines = (min_pitch..=max_pitch).map(move |midi| {
        div()
            .absolute()
            .left(px(0.))
            .top(px(midi_to_y(max_pitch, midi)))
            .w(px(roll_w))
            .h(px(1.))
            .bg(theme.border)
    });

    div()
        .id("piano-grid")
        .relative()
        .w(px(roll_w))
        .h(px(roll_h))
        .min_w(px(roll_w))
        .min_h(px(roll_h))
        .bg(theme.bg_panel)
        .on_any_mouse_down(on_mouse_down)
        .children(pitch_lines)
        .children(beat_lines)
        .children(
            layout
                .notes
                .iter()
                .map(|note| placed_note(note, max_pitch, theme, selected)),
        )
        .children(preview.map(|ghost| preview_note(ghost, max_pitch, theme)))
        .children(insert_beats.map(|beats| {
            div()
                .absolute()
                .left(px(beats_to_px(beats)))
                .top(px(0.))
                .w(px(2.))
                .h(px(roll_h))
                .bg(theme.accent)
        }))
        .child(
            canvas(
                move |bounds, _window, cx| on_bounds(bounds, cx),
                |_bounds, (), _window, _cx| {},
            )
            .absolute()
            .size_full(),
        )
}

fn placed_note(
    note: &PlacedNote,
    max_pitch: u8,
    theme: Theme,
    selected: Option<(usize, usize)>,
) -> impl IntoElement {
    let width = (beats_to_px(note.duration_beats) - NOTE_GAP_PX).max(1.0);
    let height = (PITCH_PX - NOTE_GAP_PX).max(1.0);
    let is_selected = selected == Some((note.unit_index, note.note_index));
    let grip_left = (beats_to_px(note.start_beats + note.duration_beats) - RESIZE_HANDLE_PX / 2.0)
        .max(beats_to_px(note.start_beats));
    let body = div()
        .absolute()
        .left(px(beats_to_px(note.start_beats)))
        .top(px(midi_to_y(max_pitch, note.midi_pitch)))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .px(px(4.))
        .overflow_hidden()
        .bg(if is_selected {
            theme.accent
        } else {
            theme.note_fill
        })
        .text_color(if is_selected {
            theme.bg_base
        } else {
            theme.text_muted
        })
        .text_xs()
        .child(if width > TOKEN_LABEL_MIN_WIDTH {
            token_label(note.token).to_string()
        } else {
            String::new()
        });
    let grip = stretch_grip(
        grip_left,
        midi_to_y(max_pitch, note.midi_pitch),
        height,
        is_selected,
        theme,
    );
    div().child(body).child(grip)
}

fn stretch_grip(
    left: f32,
    top: f32,
    height: f32,
    selected: bool,
    theme: Theme,
) -> impl IntoElement {
    let bar = theme.accent;
    let bg = if selected {
        theme.bg_base
    } else {
        theme.bg_raised
    };
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(RESIZE_HANDLE_PX))
        .h(px(height))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .rounded_sm()
        .border_1()
        .border_color(theme.accent)
        .bg(bg)
        .child(div().w(px(2.)).h(px((height - 4.).max(6.0))).bg(bar))
        .child(div().w(px(2.)).h(px((height - 4.).max(6.0))).bg(bar))
        .child(div().w(px(2.)).h(px((height - 4.).max(6.0))).bg(bar))
}

fn preview_note(ghost: NotePreview, max_pitch: u8, theme: Theme) -> impl IntoElement {
    let width = (beats_to_px(ghost.duration_beats) - NOTE_GAP_PX).max(1.0);
    let height = (PITCH_PX - NOTE_GAP_PX).max(1.0);
    div()
        .absolute()
        .left(px(beats_to_px(ghost.start_beats)))
        .top(px(midi_to_y(max_pitch, ghost.midi_pitch)))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .px(px(4.))
        .border_1()
        .border_color(theme.accent)
        .bg(theme.lyric_fill)
        .text_color(theme.accent)
        .text_xs()
        .child(token_label(ghost.token).to_string())
}

fn c_pitch_labels(min_pitch: u8, max_pitch: u8) -> impl Iterator<Item = (u8, String)> {
    (min_pitch..=max_pitch).filter_map(|midi| {
        if midi % 12 == 0 {
            let octave = i16::from(midi) / 12 - 1;
            Some((midi, format!("C{octave}")))
        } else {
            None
        }
    })
}

fn token_label(token: &str) -> &str {
    token.trim_start_matches('<').trim_end_matches('>')
}

fn beats_to_px(beats: f64) -> f32 {
    beats as f32 * BEAT_PX
}

fn midi_to_y(max_pitch: u8, midi: u8) -> f32 {
    f32::from(max_pitch.saturating_sub(midi)) * PITCH_PX
}

fn pitch_span_px(min_pitch: u8, max_pitch: u8) -> f32 {
    f32::from(max_pitch.saturating_sub(min_pitch) + 1) * PITCH_PX
}
