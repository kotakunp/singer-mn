use std::path::{Path, PathBuf};

use gpui::{
    Bounds, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent, MouseButton,
    MouseDownEvent, Pixels, Window, div, prelude::*, px,
};
use singer_score::{NoteValue, Score};

use crate::roll::{pointer_to_score, score_roll};
use crate::theme::Theme;

struct LyricEdit {
    unit: usize,
    draft: String,
}

pub struct Workspace {
    pub theme: Theme,
    pub status: String,
    pub score: Score,
    selected: Option<(usize, usize)>,
    lyric_edit: Option<LyricEdit>,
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
        let Some(bounds) = self.grid_bounds else {
            return;
        };
        let layout = self.score.layout();
        let (min_pitch, max_pitch) = layout.visible_pitch_range();
        let Some((beat, pitch)) =
            pointer_to_score(event.position, bounds.origin, min_pitch, max_pitch)
        else {
            return;
        };
        if event.button == MouseButton::Right {
            if let Some((unit, note)) = layout.hit_note(beat, pitch) {
                match self.score.remove_note(unit, note) {
                    Ok(()) => {
                        if self.selected == Some((unit, note)) {
                            self.selected = None;
                        }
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
        if let Some(hit) = layout.hit_note(beat, pitch) {
            self.selected = Some(hit);
            self.status = format!("selected unit {} note {}", hit.0, hit.1);
        } else {
            match self.score.add_unit("la", pitch, NoteValue::Note8) {
                Ok(()) => {
                    let unit = self.score.units.len() - 1;
                    self.selected = Some((unit, 0));
                    self.status = format!("added la @ {pitch}");
                }
                Err(err) => self.status = err.to_string(),
            }
        }
        cx.notify();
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
