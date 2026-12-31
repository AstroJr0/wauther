use gpui::base::SelectableText;
use gpui::{Context, IntoElement, div, prelude::*, px};

use super::icon::{Icon, icon};
use super::item::{self, Item};
use super::theme::{self as t, lerp, u};
use crate::ui::Wauther;

// the row that morphed into the info card and where its slot was
pub struct Held {
    pub name: String,
    pub from_top: f32,
    pub left: f32,
    pub width: f32,
    pub top_r: f32,
    pub bottom_r: f32,
    pub p: f32,
    pub closing: bool,
    pub deleting: bool,
    pub reveal: bool,
}

// `vh` is the window height in design pixels. the card always settles in the middle of it
pub fn view(h: &Held, item: &Item, vh: f32, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let e = t::ease(h.p);
    let top = lerp(h.from_top, vh / 2.0 - t::CARD_H / 2.0, e);
    let height = lerp(t::ROW_H, t::CARD_H, e);
    let (rt, rb) = (lerp(h.top_r, t::R_END, e), lerp(h.bottom_r, t::R_END, e));
    // a deleted row's card fades out as it shrinks
    let alpha = if h.deleting && h.closing { e } else { 1.0 };
    let face = (1.0 - e / 0.35).clamp(0.0, 1.0);
    let info = ((e - 0.35) / 0.4).clamp(0.0, 1.0);
    let live = !h.closing && e > 0.95;
    let w = h.width;

    let key_text = if h.reveal {
        div()
            .whitespace_nowrap()
            .child(SelectableText::new("card-secret", item.secret.clone()))
            .into_any_element()
    } else {
        div()
            .flex()
            .items_center()
            .gap(u(s, 5.0))
            .children(
                (0..item.secret.chars().count().min(16))
                    .map(|_| div().size(u(s, 7.0)).rounded_full().bg(t::color(t::TEXT_2))),
            )
            .into_any_element()
    };

    let eye = div()
        .id("eye")
        .absolute()
        .top(u(s, 6.0))
        .right(u(s, 6.0))
        .size(u(s, 40.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .when(live, |d| {
            d.cursor_pointer()
                .hover(|st| st.bg(t::tint(0xffffff, 0.08)))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_reveal(cx)))
        })
        .child(icon(
            if h.reveal { Icon::EyeOff } else { Icon::Eye },
            s,
            24.0,
            t::color(t::TEXT_2),
        ));

    let pill = div()
        .id("delete")
        .absolute()
        .left(u(s, 20.0))
        .top(u(s, t::CARD_H - 20.0 - 56.0))
        .w(u(s, w - 40.0))
        .h(u(s, 56.0))
        .rounded(u(s, 28.0))
        .bg(t::color(t::ERROR))
        .flex()
        .items_center()
        .justify_center()
        .gap(u(s, 8.0))
        .text_size(u(s, 18.0))
        .text_color(t::color(t::ON_ERROR))
        .when(live, |d| {
            d.cursor_pointer()
                .hover(|st| st.bg(t::mix(t::ERROR, 0xffffff, 0.12)))
                .on_click(cx.listener(|this, _, _, cx| this.delete_held(cx)))
        })
        .child(icon(Icon::Trash, s, 22.0, t::color(t::ON_ERROR)))
        .child("Delete");

    div()
        .id("card")
        .absolute()
        .left(u(s, h.left))
        .top(u(s, top))
        .w(u(s, w))
        .h(u(s, height))
        .overflow_hidden()
        .occlude()
        // the shadow grows with the card and fades back out with it so nothing pops on landing
        .shadow(vec![gpui::BoxShadow {
            color: gpui::hsla(0.0, 0.0, 0.0, 0.5 * e),
            offset: gpui::point(px(0.0), u(s, 8.0)),
            blur_radius: u(s, 28.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .opacity(alpha)
        .rounded_tl(u(s, rt))
        .rounded_tr(u(s, rt))
        .rounded_bl(u(s, rb))
        .rounded_br(u(s, rb))
        .bg(t::mix(t::CONTAINER, t::HIGH, e))
        .when(face > 0.0, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .w_full()
                    .child(item::face(item, s, face)),
            )
        })
        .when(info > 0.0, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .opacity(info)
                    .child(
                        div()
                            .absolute()
                            .left(u(s, 24.0))
                            .top(u(s, 20.0))
                            .h(u(s, 28.0))
                            .flex()
                            .items_center()
                            .font_family(t::FONT_FAMILY)
                            .font_weight(t::KEY_WEIGHT)
                            .text_size(u(s, 20.0))
                            .text_color(t::color(t::TEXT))
                            .child(SelectableText::new("card-name", item.name.clone())),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(u(s, 20.0))
                            .top(u(s, 60.0))
                            .w(u(s, w - 40.0))
                            .h(u(s, 52.0))
                            .rounded(u(s, 16.0))
                            .bg(t::color(t::HIGHEST))
                            .overflow_hidden()
                            .child(
                                div()
                                    .absolute()
                                    .left(u(s, 16.0))
                                    .right(u(s, 52.0))
                                    .h(u(s, 52.0))
                                    .flex()
                                    .items_center()
                                    .overflow_hidden()
                                    .text_size(u(s, 16.0))
                                    .text_color(t::color(t::TEXT))
                                    .child(key_text),
                            )
                            .child(eye),
                    )
                    .child(pill),
            )
        })
}
