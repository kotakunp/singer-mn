use gpui::{Context, IntoElement, Window, div, prelude::*, px};

use crate::theme::Theme;

pub struct Workspace {
    pub theme: Theme,
    pub status: String,
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme;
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
            .child(
                div().flex_1().flex().flex_col().bg(theme.bg_panel).child(
                    div()
                        .px(px(12.))
                        .py(px(8.))
                        .text_color(theme.text_muted)
                        .child("score"),
                ),
            )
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
