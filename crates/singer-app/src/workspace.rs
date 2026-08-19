use gpui::{Context, IntoElement, Window, div, prelude::*, px};
use singer_score::Score;

use crate::roll::score_roll;
use crate::theme::Theme;

pub struct Workspace {
    pub theme: Theme,
    pub status: String,
    pub score: Score,
}

impl Workspace {
    pub fn new() -> Self {
        let score = Score::from_json_str(include_str!("fixtures/mn_demo.json"))
            .expect("bundled fixture must parse");
        let status = format!("{} · {} BPM", score.item_name, score.bpm);
        Self {
            theme: Theme::default(),
            status,
            score,
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme;
        let layout = self.score.layout();
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_base)
            .text_color(theme.text)
            .child(
                div()
                    .h(px(36.))
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(px(12.))
                    .gap(px(12.))
                    .bg(theme.bg_raised)
                    .border_b_1()
                    .border_color(theme.border)
                    .child(div().text_color(theme.text).child("singer-mn"))
                    .child(
                        div()
                            .text_color(theme.text_muted)
                            .child(self.status.clone()),
                    ),
            )
            .child(score_roll(&layout, theme))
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
