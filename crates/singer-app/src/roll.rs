use gpui::{IntoElement, ParentElement, Styled, div, prelude::*, px};
use singer_score::{BEAT_PX, LYRIC_H, PITCH_GUTTER_PX, PITCH_PX, PlacedNote, ScoreLayout};

use crate::theme::Theme;

const TOKEN_LABEL_MIN_WIDTH: f32 = 40.0;
const NOTE_GAP_PX: f32 = 2.0;

pub fn score_roll(layout: &ScoreLayout, theme: Theme) -> impl IntoElement {
    let (min_pitch, max_pitch) = layout.visible_pitch_range();
    let roll_w = beats_to_px(layout.total_beats);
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
                            layout, min_pitch, max_pitch, roll_w, roll_h, theme,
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

fn piano_grid(
    layout: &ScoreLayout,
    min_pitch: u8,
    max_pitch: u8,
    roll_w: f32,
    roll_h: f32,
    theme: Theme,
) -> impl IntoElement {
    let last_beat = layout.total_beats.ceil() as i32;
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
        .relative()
        .w(px(roll_w))
        .h(px(roll_h))
        .min_w(px(roll_w))
        .min_h(px(roll_h))
        .bg(theme.bg_panel)
        .children(pitch_lines)
        .children(beat_lines)
        .children(
            layout
                .notes
                .iter()
                .map(|note| placed_note(note, max_pitch, theme)),
        )
}

fn placed_note(note: &PlacedNote, max_pitch: u8, theme: Theme) -> impl IntoElement {
    let width = (beats_to_px(note.duration_beats) - NOTE_GAP_PX).max(1.0);
    let height = (PITCH_PX - NOTE_GAP_PX).max(1.0);
    let mut block = div()
        .absolute()
        .left(px(beats_to_px(note.start_beats)))
        .top(px(midi_to_y(max_pitch, note.midi_pitch)))
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .px(px(4.))
        .overflow_hidden()
        .bg(theme.note_fill)
        .text_color(theme.text_muted)
        .text_xs();
    if width > TOKEN_LABEL_MIN_WIDTH {
        block = block.child(token_label(note.token).to_string());
    }
    block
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
