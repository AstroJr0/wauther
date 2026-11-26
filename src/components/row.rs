use gpui::{Context, IntoElement, MouseButton, div, prelude::*, px};

use super::item::{self, Item};
use super::theme::{self as t, u};
use crate::ui::Wauther;

// collapse state of one row; a leaving row shrinks away before it is deleted
pub struct Slide {
    pub h: f32,
    pub leaving: bool,
}

impl Slide {
    pub fn new(h: f32) -> Self {
        Self { h, leaving: false }
    }
}

pub struct RowView {
    pub index: usize,
    pub count: usize,
    // eased collapse, 0..1
    pub grow: f32,
    // opacity of the row's own face
    pub alpha: f32,
    pub interactive: bool,
    pub focused: bool,
    // 0..1 flash after a copy
    pub lit: f32,
    // where the row starts inside the window before scrolling, and its column
    pub top: f32,
    pub left: f32,
    pub width: f32,
}

pub fn view(item: &Item, v: &RowView, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let (rt, rb) = t::radii(v.index, v.count);
    let (index, top, left, width) = (v.index, v.top, v.left, v.width);
    let name = item.name.clone();
    let hold_name = item.name.clone();

    div()
        .id(("row", v.index))
        .relative()
        .flex_none()
        .w_full()
        .h(u(s, t::ROW_H * v.grow))
        .mb(u(s, t::GAP * v.grow))
        .overflow_hidden()
        .rounded_tl(u(s, rt))
        .rounded_tr(u(s, rt))
        .rounded_bl(u(s, rb))
        .rounded_br(u(s, rb))
        .bg(t::tint(t::CONTAINER, v.alpha))
        .when(v.interactive, |d| {
            d.cursor_pointer()
                .hover(|st| st.bg(t::tint(t::HIGH, v.alpha)))
                .on_click(cx.listener(move |this, _, _, cx| this.copy(&name, index, cx)))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, _, _, cx| {
                        this.hold(&hold_name, index, top, left, width, cx)
                    }),
                )
        })
        .child(item::face(item, s, v.alpha))
        .when(v.lit > 0.0, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .bg(t::tint(t::PRIMARY, 0.22 * v.lit * v.alpha)),
            )
        })
        .when(v.focused, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .border_2()
                    .border_color(t::color(t::PRIMARY))
                    .rounded_tl(u(s, rt))
                    .rounded_tr(u(s, rt))
                    .rounded_bl(u(s, rb))
                    .rounded_br(u(s, rb)),
            )
        })
}

// soft edges where the list scrolls under the header and the bottom
pub fn fades(s: f32) -> impl IntoElement {
    let clear = gpui::rgba(0x10141800);
    let solid = t::color(t::SURFACE);
    let band = |top: bool| {
        let (from, to) = if top { (solid, clear) } else { (clear, solid) };
        let d = div()
            .absolute()
            .left(px(0.0))
            .right(px(0.0))
            .h(u(s, t::FADE))
            .bg(gpui::linear_gradient(
                180.0,
                gpui::linear_color_stop(from, 0.0),
                gpui::linear_color_stop(to, 1.0),
            ));
        if top {
            d.top(u(s, t::HEADER_H))
        } else {
            d.bottom(px(0.0))
        }
    };
    div().child(band(true)).child(band(false))
}
