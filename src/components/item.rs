use gpui::{Div, canvas, div, prelude::*, px};

use super::icon::wedge;
use super::theme::{self as t, u};

#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub code: String,
    pub secret: String,
    pub valid: bool,
    pub expires: u64,
    pub period: u64,
    // unix milliseconds, read once per frame
    pub now_ms: f64,
}

// the face of a key: name on the left, code and countdown pie on the right; `a` fades it
pub fn face(item: &Item, s: f32, a: f32) -> Div {
    let period = item.period as f64 * 1000.0;
    let left = (item.expires as f64 - item.now_ms).clamp(0.0, period);
    let urgent = left / 1000.0 <= t::WARN_SECS;
    let accent = if urgent { t::ERROR } else { t::PRIMARY };
    let fraction = (left / period) as f32;
    let track = if urgent {
        t::mix(t::CONTAINER, t::ERROR, 0.2)
    } else {
        t::color(t::OUTLINE_V)
    };
    let track = gpui::Rgba { a, ..track };

    let pie = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let c = bounds.center();
            wedge(window, c, bounds.size.width / 2.0, 1.0, track);
            wedge(
                window,
                c,
                bounds.size.width / 2.0,
                fraction,
                t::tint(accent, a),
            );
        },
    )
    .size(u(s, 28.0));

    let cell = t::CODE_SIZE * 0.58;
    let code = if item.valid {
        let (x, y) = item.code.split_at(item.code.len() / 2);
        let digits = format!("{x} {y}");
        div().flex().children(digits.chars().map(move |c| {
            let w = if c == ' ' { cell * 0.6 } else { cell };
            div().w(u(s, w)).flex().justify_center().child(if c == ' ' {
                String::new()
            } else {
                c.to_string()
            })
        }))
    } else {
        div().child("invalid")
    };
    let code_color = if item.valid { accent } else { t::ERROR };

    div()
        .relative()
        .flex_none()
        .w_full()
        .h(u(s, t::ROW_H))
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .left(u(s, 24.0))
                .h(u(s, t::ROW_H))
                .flex()
                .items_center()
                .font_family(t::FONT_FAMILY)
                .font_weight(t::KEY_WEIGHT)
                .text_size(u(s, 18.0))
                .text_color(t::tint(t::TEXT, a))
                .child(item.name.clone()),
        )
        .child(
            div()
                .absolute()
                .top(px(0.0))
                .right(u(s, 24.0))
                .h(u(s, t::ROW_H))
                .flex()
                .items_center()
                .gap(u(s, 16.0))
                .child(
                    code.text_size(u(s, t::CODE_SIZE))
                        .font_weight(t::CODE_WEIGHT)
                        .text_color(t::tint(code_color, a)),
                )
                .child(pie),
        )
}
