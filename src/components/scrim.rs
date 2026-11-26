use gpui::{Context, IntoElement, MouseButton, div, prelude::*, px};

use super::theme::{self as t};
use crate::ui::Wauther;

// dims everything behind the card or the prompt; any click on it dismisses
pub fn view(level: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let dismiss =
        |this: &mut Wauther, _: &_, _: &mut _, cx: &mut Context<Wauther>| this.dismiss(cx);
    div()
        .absolute()
        .top(px(0.0))
        .left(px(0.0))
        .size_full()
        .occlude()
        .bg(t::tint(t::SURFACE, 0.72 * level))
        .on_mouse_down(MouseButton::Left, cx.listener(dismiss))
        .on_mouse_down(MouseButton::Right, cx.listener(dismiss))
}
