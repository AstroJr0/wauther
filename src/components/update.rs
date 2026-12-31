use gpui::{Context, IntoElement, div, prelude::*};

use super::theme::{self as t, u};
use crate::ui::Wauther;
use crate::update::RELEASE_URL;

// a pill in the bottom corner that opens the release page; it sits above a toast while one shows
pub fn view(tag: &str, s: f32, raised: bool, cx: &mut Context<Wauther>) -> impl IntoElement {
    div()
        .id("update")
        .absolute()
        .left(u(s, 16.0))
        .bottom(u(s, if raised { 16.0 + 44.0 + 8.0 } else { 16.0 }))
        .h(u(s, 44.0))
        .px(u(s, 16.0))
        .flex()
        .items_center()
        .gap(u(s, 12.0))
        .rounded(u(s, 12.0))
        .bg(t::color(t::INVERSE))
        .text_size(u(s, 15.0))
        .text_color(t::color(t::ON_INVERSE))
        .cursor_pointer()
        .hover(|st| st.bg(t::mix(t::INVERSE, 0xffffff, 0.08)))
        .on_click(cx.listener(|_, _, _, cx| cx.open_url(RELEASE_URL)))
        .child(format!("Update {tag} available"))
        .child(
            div()
                .text_color(t::color(t::INVERSE_PRIMARY))
                .child("Download"),
        )
}
