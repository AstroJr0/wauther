use gpui::{Context, IntoElement, div, prelude::*, px};

use super::icon::{Icon, icon};
use super::theme::{self as t, u};
use crate::ui::Wauther;

// the title and a lock that turns vault encryption on or off
pub fn view(s: f32, encrypted: bool, cx: &mut Context<Wauther>) -> impl IntoElement {
    let lock = div()
        .id("lock")
        .absolute()
        .top(u(s, 10.0))
        .right(u(s, 12.0))
        .size(u(s, 40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|st| st.bg(t::tint(0xffffff, 0.08)))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_encryption(cx)))
        .child(icon(
            if encrypted {
                return Icon::Lock;
            } else {
                return Icon::LockOpen;
            },
            s,
            24.0,
            t::color(if encrypted { t::PRIMARY } else { t::TEXT_2 }),
        ));

    div()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .right(px(0.0))
        .h(u(s, t::HEADER_H))
        .flex()
        .items_center()
        .justify_center()
        .text_size(u(s, 30.0))
        .text_color(t::color(t::TEXT))
        .child("WAuther")
        .child(lock)
}
