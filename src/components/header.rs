use gpui::{IntoElement, div, prelude::*, px};
use gpui_rsx::rsx;

use super::theme::{self as t, u};

pub fn view(s: f32) -> impl IntoElement {
    rsx! {
        <div
            absolute
            top={px(0.0)}
            left={px(0.0)}
            right={px(0.0)}
            h={u(s, t::HEADER_H)}
            flex
            items_center
            justify_center
            text_size={u(s, 30.0)}
            text_color={t::color(t::TEXT)}
        >
            {"WAuther"}
        </div>
    }
}
