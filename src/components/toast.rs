use std::time::Instant;

use gpui::{Context, IntoElement, div, prelude::*};

use super::theme::{self as t, u};
use crate::ui::Wauther;

pub struct Toast {
    pub text: String,
    pub undo: bool,
    pub until: Instant,
}

pub fn view(toast: &Toast, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    div()
        .absolute()
        .left(u(s, 16.0))
        .bottom(u(s, 16.0))
        .h(u(s, 44.0))
        .px(u(s, 16.0))
        .flex()
        .items_center()
        .gap(u(s, 16.0))
        .rounded(u(s, 12.0))
        .bg(t::color(t::INVERSE))
        .text_size(u(s, 15.0))
        .text_color(t::color(t::ON_INVERSE))
        .child(toast.text.clone())
        .when(toast.undo, |d| {
            d.child(
                div()
                    .id("undo")
                    .px(u(s, 8.0))
                    .py(u(s, 4.0))
                    .rounded(u(s, 8.0))
                    .cursor_pointer()
                    .hover(|st| st.bg(t::tint(t::PRIMARY_C, 0.12)))
                    .text_color(t::color(t::INVERSE_PRIMARY))
                    .on_click(cx.listener(|this, _, _, cx| this.undo(cx)))
                    .child("Undo"),
            )
        })
}
