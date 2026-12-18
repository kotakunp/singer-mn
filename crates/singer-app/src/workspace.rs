use std::path::{Path, PathBuf};

use gpui::{
    Bounds, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Window, div, prelude::*, px,
};
use singer_score::{BEAT_PX, GridHit, NoteValue, Score};

use crate::roll::{NotePreview, RESIZE_HANDLE_PX, pointer_to_score, score_roll};
use crate::theme::Theme;

struct LyricEdit {
    unit: usize,
    draft: String,
}

enum DragOp {
    Resize { unit: usize, note: usize },
    Move { linear: usize },
    Draw { start_beats: f64, pitch: u8 },
}

struct Drag {
    op: DragOp,
    moved: bool,
    preview: Option<NotePreview>,
    insert_at: Option<usize>,
}

pub struct Workspace {
    pub theme: Theme,
    pub status: String,
    pub score: Score,
    selected: Option<(usize, usize)>,
    lyric_edit: Option<LyricEdit>,
    drag: Option<Drag>,
    grid_bounds: Option<Bounds<Pixels>>,
    focus_handle: FocusHandle,
    lyric_focus: FocusHandle,
}

impl Workspace {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let score = Score::from_json_str(include_str!("fixtures/mn_demo.json"))
            .expect("bundled fixture must parse");
        let status = format!("{} · {} BPM", score.item_name, score.bpm);
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);
        Self {
            theme: Theme::default(),
            status,
            score,
            selected: None,
            lyric_edit: None,
            drag: None,
            grid_bounds: None,
            focus_handle,
            lyric_focus: cx.focus_handle(),
        }
    }

    fn out_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("out")
    }

    fn save_to_disk(&mut self) {
        let dir = Self::out_dir();
        if let Err(err) = std::fs::create_dir_all(&dir) {
            self.status = err.to_string();
            return;
        }
        let score_path = dir.join("score.json");
        if let Err(err) = self.score.to_path(&score_path) {
            self.status = err.to_string();
            return;
        }
        match self.score.to_vocalrender_entry() {
            Ok(entry) => match entry.to_json_string() {
                Ok(json) => {
                    if let Err(err) = std::fs::write(dir.join("vocalrender.json"), json) {
                        self.status = err.to_string();
                        return;
                    }
                    self.status = "Saved out/score.json".to_string();
                }
                Err(err) => self.status = err.to_string(),
            },
            Err(err) => self.status = err.to_string(),
        }
    }

    fn cancel_lyric_edit(&mut self, window: &mut Window) {
        if self.lyric_edit.take().is_some() {
            self.status = "lyric edit cancelled".to_string();
            window.focus(&self.focus_handle);
        }
    }

    fn commit_lyric_edit(&mut self, window: &mut Window) {
        let Some(edit) = self.lyric_edit.take() else {
            return;
        };
        match self.score.set_unit_text(edit.unit, &edit.draft) {
            Ok(()) => {
                self.status = format!("lyric: {}", edit.draft);
                window.focus(&self.focus_handle);
            }
            Err(err) => {
                self.lyric_edit = Some(edit);
                self.status = err.to_string();
            }
        }
    }

    fn start_lyric_edit(&mut self, window: &mut Window) {
        let Some((unit, _)) = self.selected else {
            return;
        };
        let Some(lyric) = self.score.units.get(unit) else {
            return;
        };
        self.lyric_edit = Some(LyricEdit {
            unit,
            draft: lyric.text.clone(),
        });
        self.status = "editing lyric · Enter commit · Esc cancel".to_string();
        window.focus(&self.lyric_focus);
    }

    fn remove_selected(&mut self) {
        let Some((unit, note)) = self.selected else {
            return;
        };
        match self.score.remove_note(unit, note) {
            Ok(()) => {
                self.selected = None;
                self.status = "removed note".to_string();
            }
            Err(err) => self.status = err.to_string(),
        }
    }

    fn set_selected_value(&mut self, value: NoteValue) {
        let Some((unit, note)) = self.selected else {
            return;
        };
        match self.score.set_note_value(unit, note, value) {
            Ok(()) => self.status = format!("value {}", value.as_token()),
            Err(err) => self.status = err.to_string(),
        }
    }

    fn toggle_selected_dotted(&mut self) {
        let Some((unit, note)) = self.selected else {
            return;
        };
        let Some(current) = self
            .score
            .units
            .get(unit)
            .and_then(|u| u.notes.get(note))
            .map(|n| n.note_value)
        else {
            return;
        };
        let value = current.toggle_dotted();
        match self.score.set_note_value(unit, note, value) {
            Ok(()) => self.status = format!("value {}", value.as_token()),
            Err(err) => self.status = err.to_string(),
        }
    }

    fn nudge_selected_pitch(&mut self, delta: i16) {
        let Some((unit, note)) = self.selected else {
            return;
        };
        let Some(current) = self
            .score
            .units
            .get(unit)
            .and_then(|u| u.notes.get(note))
            .map(|n| n.midi_pitch)
        else {
            return;
        };
        let next = (i16::from(current) + delta).clamp(0, 127) as u8;
        if next == current {
            return;
        }
        match self.score.set_note_pitch(unit, note, next) {
            Ok(()) => self.status = format!("pitch {next}"),
            Err(err) => self.status = err.to_string(),
        }
    }

    fn pointer_score(
        &self,
        position: gpui::Point<Pixels>,
    ) -> Option<(f64, u8, singer_score::ScoreLayout)> {
        let bounds = self.grid_bounds?;
        let layout = self.score.layout();
        let (min_pitch, max_pitch) = layout.visible_pitch_range();
        let (beat, pitch) = pointer_to_score(position, bounds.origin, min_pitch, max_pitch)?;
        Some((beat, pitch, layout))
    }

    fn handle_beats() -> f64 {
        f64::from(RESIZE_HANDLE_PX / BEAT_PX)
    }

    fn describe_selection(&mut self) {
        let Some((unit, note)) = self.selected else {
            return;
        };
        let Some(placed) = self.score.units.get(unit).and_then(|u| u.notes.get(note)) else {
            return;
        };
        self.status = format!(
            "{}  {}  grip = stretch · body = move/reorder",
            self.score.units[unit].text,
            placed.note_value.as_token()
        );
    }

    fn on_grid_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle);
        if self.lyric_edit.is_some() {
            self.cancel_lyric_edit(window);
        }
        let Some((beat, pitch, layout)) = self.pointer_score(event.position) else {
            return;
        };
        if event.button == MouseButton::Right {
            if let Some((unit, note)) = layout
                .hit_note(beat, pitch)
                .or_else(|| layout.hit_note_at_beat(beat))
            {
                match self.score.remove_note(unit, note) {
                    Ok(()) => {
                        self.selected = None;
                        self.status = "removed note".to_string();
                    }
                    Err(err) => self.status = err.to_string(),
                }
            }
            cx.notify();
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }
        if self.drag.is_some() {
            self.finish_drag(cx);
        }
        if event.click_count >= 2 {
            if let Some(hit) = layout
                .hit_note(beat, pitch)
                .or_else(|| layout.hit_note_at_beat(beat))
            {
                self.selected = Some(hit);
                self.start_lyric_edit(window);
            }
            cx.notify();
            return;
        }

        match layout.hit_grid(beat, pitch, Self::handle_beats()) {
            GridHit::Resize { unit, note, .. } => {
                self.selected = Some((unit, note));
                self.drag = Some(Drag {
                    op: DragOp::Resize { unit, note },
                    moved: false,
                    preview: None,
                    insert_at: None,
                });
                self.describe_selection();
            }
            GridHit::Body { unit, note, linear } => {
                self.selected = Some((unit, note));
                if layout
                    .placed_note(unit, note)
                    .is_some_and(|placed| placed.midi_pitch != pitch)
                    && let Err(err) = self.score.set_note_pitch(unit, note, pitch)
                {
                    self.status = err.to_string();
                }
                self.drag = Some(Drag {
                    op: DragOp::Move { linear },
                    moved: false,
                    preview: None,
                    insert_at: Some(linear),
                });
                self.describe_selection();
            }
            GridHit::Tail => {
                let start_beats = layout.total_beats;
                let value = NoteValue::Note8;
                self.drag = Some(Drag {
                    op: DragOp::Draw { start_beats, pitch },
                    moved: false,
                    preview: Some(NotePreview {
                        start_beats,
                        duration_beats: value.quarter_units(),
                        midi_pitch: pitch,
                        token: value.as_token(),
                    }),
                    insert_at: None,
                });
                self.status = "drag right to set length · release to place".to_string();
            }
        }
        cx.notify();
    }

    fn on_grid_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.dragging() && self.drag.is_none() {
            return;
        }
        let Some(mut drag) = self.drag.take() else {
            return;
        };
        let Some((beat, pitch, layout)) = self.pointer_score(event.position) else {
            self.drag = Some(drag);
            return;
        };
        match drag.op {
            DragOp::Resize { unit, note } => {
                let Some(placed) = layout.placed_note(unit, note) else {
                    self.drag = Some(drag);
                    return;
                };
                let value = NoteValue::snap_beats(beat - placed.start_beats);
                if self
                    .score
                    .units
                    .get(unit)
                    .and_then(|u| u.notes.get(note))
                    .is_some_and(|n| n.note_value != value)
                {
                    drag.moved = true;
                    if let Err(err) = self.score.set_note_value(unit, note, value) {
                        self.status = err.to_string();
                    } else {
                        self.status = format!("length {}", value.as_token());
                    }
                }
            }
            DragOp::Move { linear } => {
                drag.moved = true;
                let insert_at = layout.insert_index_at_beat(beat, linear);
                drag.insert_at = Some(insert_at);
                if let Some((unit, note)) = layout
                    .notes
                    .iter()
                    .find(|placed| placed.linear_index == linear)
                    .map(|placed| (placed.unit_index, placed.note_index))
                {
                    if self
                        .score
                        .units
                        .get(unit)
                        .and_then(|u| u.notes.get(note))
                        .is_some_and(|n| n.midi_pitch != pitch)
                        && let Err(err) = self.score.set_note_pitch(unit, note, pitch)
                    {
                        self.status = err.to_string();
                    }
                    self.status = format!("move to slot {insert_at} · pitch {pitch}");
                }
            }
            DragOp::Draw { start_beats, .. } => {
                drag.moved = true;
                let value = NoteValue::snap_beats(beat - start_beats);
                drag.preview = Some(NotePreview {
                    start_beats,
                    duration_beats: value.quarter_units(),
                    midi_pitch: pitch,
                    token: value.as_token(),
                });
                if let DragOp::Draw {
                    pitch: draw_pitch, ..
                } = &mut drag.op
                {
                    *draw_pitch = pitch;
                }
                self.status = format!("place {}", value.as_token());
            }
        }
        self.drag = Some(drag);
        cx.notify();
    }

    fn finish_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        match drag.op {
            DragOp::Draw { pitch, .. } => {
                let value = drag
                    .preview
                    .map(|preview| NoteValue::snap_beats(preview.duration_beats))
                    .unwrap_or(NoteValue::Note8);
                match self.score.add_unit("la", pitch, value) {
                    Ok(()) => {
                        let unit = self.score.units.len() - 1;
                        self.selected = Some((unit, 0));
                        self.status = format!("added la {}", value.as_token());
                    }
                    Err(err) => self.status = err.to_string(),
                }
            }
            DragOp::Move { linear } => {
                if let Some(insert_at) = drag.insert_at
                    && insert_at != linear
                {
                    match self.score.move_linear_note(linear, insert_at) {
                        Ok(new_sel) => {
                            self.selected = Some(new_sel);
                            self.describe_selection();
                        }
                        Err(err) => self.status = err.to_string(),
                    }
                } else if !drag.moved {
                    self.describe_selection();
                }
            }
            DragOp::Resize { .. } => {
                self.describe_selection();
            }
        }
        cx.notify();
    }

    fn on_grid_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.finish_drag(cx);
    }

    fn on_editor_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.lyric_edit.is_some() {
            return;
        }
        let mods = event.keystroke.modifiers;
        if mods.control || mods.alt || mods.platform || mods.function {
            return;
        }
        match event.keystroke.key.as_str() {
            "backspace" | "delete" => {
                self.remove_selected();
                cx.stop_propagation();
                cx.notify();
            }
            "q" => {
                self.set_selected_value(NoteValue::Note1);
                cx.stop_propagation();
                cx.notify();
            }
            "w" => {
                self.set_selected_value(NoteValue::Note2);
                cx.stop_propagation();
                cx.notify();
            }
            "e" => {
                self.set_selected_value(NoteValue::Note4);
                cx.stop_propagation();
                cx.notify();
            }
            "r" => {
                self.set_selected_value(NoteValue::Note8);
                cx.stop_propagation();
                cx.notify();
            }
            "t" => {
                self.set_selected_value(NoteValue::Note16);
                cx.stop_propagation();
                cx.notify();
            }
            "y" => {
                self.set_selected_value(NoteValue::Note32);
                cx.stop_propagation();
                cx.notify();
            }
            "." => {
                self.toggle_selected_dotted();
                cx.stop_propagation();
                cx.notify();
            }
            "up" => {
                self.nudge_selected_pitch(1);
                cx.stop_propagation();
                cx.notify();
            }
            "down" => {
                self.nudge_selected_pitch(-1);
                cx.stop_propagation();
                cx.notify();
            }
            "enter" => {
                self.start_lyric_edit(window);
                cx.stop_propagation();
                cx.notify();
            }
            "s" => {
                self.save_to_disk();
                cx.stop_propagation();
                cx.notify();
            }
            _ => {}
        }
    }

    fn on_lyric_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.lyric_edit.is_none() {
            return;
        }
        match event.keystroke.key.as_str() {
            "enter" => {
                self.commit_lyric_edit(window);
                cx.stop_propagation();
                cx.notify();
            }
            "escape" => {
                self.cancel_lyric_edit(window);
                cx.stop_propagation();
                cx.notify();
            }
            "backspace" => {
                if let Some(edit) = self.lyric_edit.as_mut() {
                    edit.draft.pop();
                }
                cx.stop_propagation();
                cx.notify();
            }
            _ => {
                if let Some(ch) = event.keystroke.key_char.as_deref()
                    && !ch.is_empty()
                    && !ch.chars().any(char::is_control)
                {
                    if let Some(edit) = self.lyric_edit.as_mut() {
                        edit.draft.push_str(ch);
                    }
                    cx.stop_propagation();
                    cx.notify();
                }
            }
        }
    }

    fn chrome_button(
        &self,
        id: &'static str,
        label: &'static str,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let theme = self.theme;
        div()
            .id(id)
            .px(px(8.))
            .py(px(2.))
            .rounded_sm()
            .bg(theme.bg_panel)
            .border_1()
            .border_color(theme.border)
            .text_color(theme.text)
            .cursor_pointer()
            .hover(move |style| style.bg(theme.accent).text_color(theme.bg_base))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| on_click(this, cx)),
            )
            .child(label)
    }
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme;
        let layout = self.score.layout();
        let selected = self.selected;
        let entity = cx.entity();
        let editing = self.lyric_edit.is_some();

        let mut chrome = div()
            .h(px(36.))
            .flex()
            .flex_row()
            .items_center()
            .px(px(12.))
            .gap(px(12.))
            .bg(theme.bg_raised)
            .border_b_1()
            .border_color(theme.border)
            .child(div().text_color(theme.text).child("singer-mn"));

        if let Some(edit) = &self.lyric_edit {
            chrome = chrome
                .child(div().text_color(theme.text_muted).child("lyric"))
                .child(
                    div()
                        .id("lyric-field")
                        .track_focus(&self.lyric_focus)
                        .flex_1()
                        .min_w(px(120.))
                        .px(px(8.))
                        .py(px(2.))
                        .bg(theme.bg_panel)
                        .border_1()
                        .border_color(theme.accent)
                        .text_color(theme.text)
                        .on_key_down(cx.listener(Self::on_lyric_key))
                        .child(edit.draft.clone()),
                );
        } else {
            chrome = chrome.child(
                div()
                    .flex_1()
                    .text_color(theme.text_muted)
                    .child(self.status.clone()),
            );
        }

        chrome = chrome.child(self.chrome_button("save", "Save", cx, |this, cx| {
            this.save_to_disk();
            cx.notify();
        }));
        if self.selected.is_some() && !editing {
            for (id, value) in [
                ("nv-1", NoteValue::Note1),
                ("nv-2", NoteValue::Note2),
                ("nv-4", NoteValue::Note4),
                ("nv-8", NoteValue::Note8),
                ("nv-16", NoteValue::Note16),
                ("nv-32", NoteValue::Note32),
            ] {
                chrome = chrome.child(self.chrome_button(
                    id,
                    value.short_label(),
                    cx,
                    move |this, cx| {
                        this.set_selected_value(value);
                        cx.notify();
                    },
                ));
            }
            chrome = chrome.child(self.chrome_button("dot", "·", cx, |this, cx| {
                this.toggle_selected_dotted();
                cx.notify();
            }));
            chrome = chrome.child(self.chrome_button("delete", "Delete", cx, |this, cx| {
                this.remove_selected();
                cx.notify();
            }));
        }

        div()
            .id("workspace")
            .track_focus(&self.focus_handle)
            .key_context("ScoreEditor")
            .on_key_down(cx.listener(Self::on_editor_key))
            .on_mouse_move(cx.listener(Self::on_grid_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_grid_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_grid_mouse_up))
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_base)
            .text_color(theme.text)
            .child(chrome)
            .child(score_roll(
                &layout,
                theme,
                selected,
                self.drag.as_ref().and_then(|drag| drag.preview),
                self.drag.as_ref().and_then(|drag| {
                    let insert_at = drag.insert_at?;
                    let linear = match drag.op {
                        DragOp::Move { linear } => linear,
                        _ => return None,
                    };
                    Some(layout.insert_line_beats(insert_at, linear))
                }),
                cx.listener(Self::on_grid_mouse_down),
                move |bounds, app| {
                    entity.update(app, |this, _cx| {
                        this.grid_bounds = Some(bounds);
                    });
                },
            ))
            .child(
                div()
                    .h(px(48.))
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(px(12.))
                    .bg(theme.bg_raised)
                    .border_t_1()
                    .border_color(theme.border)
                    .text_color(theme.text_muted)
                    .child("Render (not wired)"),
            )
    }
}
