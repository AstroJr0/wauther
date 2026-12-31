use std::time::Instant;

use gpui::{Context, IntoElement, canvas, div, point, prelude::*, px};

use super::icon::{Icon, icon};
use super::theme::{self as t, lerp, u};
use crate::ui::Wauther;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Manual,
    Uri,
}

// a single-line text field. every character remembers when it was typed so it can rise in
#[derive(Default)]
pub struct Field {
    pub text: String,
    pub typed: Vec<Instant>,
}

impl Field {
    pub fn push(&mut self, c: char) {
        self.text.push(c);
        self.typed.push(Instant::now());
    }

    pub fn paste(&mut self, text: &str) {
        for c in text.chars().filter(|c| !c.is_control()) {
            self.push(c);
        }
    }

    pub fn pop(&mut self) {
        self.text.pop();
        self.typed.pop();
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.typed.clear();
    }

    pub fn rising(&self, now: Instant) -> bool {
        self.typed
            .last()
            .is_some_and(|at| (now - *at).as_secs_f32() < t::RISE)
    }
}

pub struct Sheet {
    pub open: bool,
    pub tab: Tab,
    // slides the marker between the tabs, 0 = Manually, 1 = From URI
    pub tab_p: f32,
    pub name: Field,
    pub key: Field,
    pub uri: Field,
    // 0 = the name field, 1 = the key or uri field
    pub active: usize,
    pub error: String,
    // the key field starts masked; the eye icon shows it while true
    pub reveal: bool,
}

impl Sheet {
    pub fn new() -> Self {
        Self {
            open: false,
            tab: Tab::Manual,
            tab_p: 0.0,
            name: Field::default(),
            key: Field::default(),
            uri: Field::default(),
            active: 0,
            error: String::new(),
            reveal: false,
        }
    }

    pub fn clear(&mut self) {
        self.open = false;
        self.name.clear();
        self.key.clear();
        self.uri.clear();
        self.error.clear();
        self.active = 0;
        self.reveal = false;
    }

    pub fn current(&mut self) -> &mut Field {
        match (self.tab, self.active) {
            (_, 0) => &mut self.name,
            (Tab::Manual, _) => &mut self.key,
            (Tab::Uri, _) => &mut self.uri,
        }
    }

    // only the name field animates its letters, so the other fields need no redraws
    pub fn rising(&self, now: Instant) -> bool {
        self.name.rising(now)
    }
}

pub struct PromptView<'a> {
    pub sheet: &'a Sheet,
    // raw morph progress
    pub p: f32,
    // the info card's progress which dims the button
    pub card: f32,
    pub enabled: bool,
    pub vw: f32,
    pub vh: f32,
    pub now: Instant,
}

// the + button is the closed state of the prompt: one shape that morphs in place
pub fn view(v: &PromptView, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let e = t::ease(v.p);
    let fab = (v.vw - t::FAB_MARGIN - t::FAB, v.vh - t::FAB_MARGIN - t::FAB);
    let width = (v.vw - 48.0).min(t::PROMPT_W);
    let full = (
        v.vw / 2.0 - width / 2.0,
        ((v.vh - t::PROMPT_H) / 2.0).max(24.0),
    );
    let (x, y) = (lerp(fab.0, full.0, e), lerp(fab.1, full.1, e));
    let (w, h) = (lerp(t::FAB, width, e), lerp(t::FAB, t::PROMPT_H, e));
    let resting = v.p == 0.0 && v.enabled;
    let dim = 1.0 - 0.7 * v.card;
    let a = ((e - 0.5) / 0.4).clamp(0.0, 1.0);
    let plus = (1.0 - e / 0.3).clamp(0.0, 1.0);

    div()
        .id("add")
        .absolute()
        .left(u(s, x))
        .top(u(s, y))
        .w(u(s, w))
        .h(u(s, h))
        .overflow_hidden()
        .occlude()
        .rounded(u(s, lerp(t::FAB / 2.0, t::R_END, e)))
        .bg(t::mix(t::PRIMARY_C, t::HIGH, e))
        .opacity(dim)
        .when(e > 0.0, |d| d.shadow_lg())
        .when(resting, |d| {
            d.cursor_pointer()
                .hover(|st| st.bg(t::mix(t::PRIMARY_C, t::ON_PRIMARY_C, 0.12)))
                .on_click(cx.listener(|this, _, _, cx| this.open_prompt(cx)))
        })
        .when(plus > 0.0, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(plus)
                    .child(icon(Icon::Plus, s, 29.0, t::color(t::ON_PRIMARY_C))),
            )
        })
        .when(a > 0.0, |d| {
            // the form keeps its final size and position while the shape grows around it
            d.child(
                div()
                    .absolute()
                    .left(u(s, full.0 - x))
                    .top(u(s, full.1 - y))
                    .w(u(s, width))
                    .h(u(s, t::PROMPT_H))
                    .p(u(s, 20.0))
                    .opacity(a)
                    .child(form(v, width - 40.0, s, cx)),
            )
        })
}

fn form(v: &PromptView, inner: f32, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let sheet = v.sheet;
    let (first, second, label_a, label_b) = match sheet.tab {
        Tab::Manual => (&sheet.name, &sheet.key, "Name", "Key"),
        Tab::Uri => (&sheet.name, &sheet.uri, "Name (optional)", "otpauth:// URI"),
    };

    div()
        .flex()
        .flex_col()
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(u(s, 40.0))
                .child(
                    div()
                        .text_size(u(s, 17.0))
                        .text_color(t::color(t::TEXT))
                        .child("Add a Key"),
                )
                .child(
                    div()
                        .id("close")
                        .size(u(s, 40.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(t::color(t::HIGHEST))
                        .cursor_pointer()
                        .hover(|st| st.bg(t::mix(t::HIGHEST, 0xffffff, 0.08)))
                        .on_click(cx.listener(|this, _, _, cx| this.close_prompt(cx)))
                        .child(icon(Icon::Close, s, 22.0, t::color(t::TEXT))),
                ),
        )
        .child(div().h(u(s, 6.0)))
        .child(tabs(sheet, inner, s, cx))
        .child(div().h(u(s, 14.0)))
        .child(field(
            label_a,
            first,
            0,
            sheet.active == 0,
            false,
            false,
            v.now,
            s,
            cx,
        ))
        .child(field(
            label_b,
            second,
            1,
            sheet.active == 1,
            sheet.tab == Tab::Manual,
            sheet.reveal,
            v.now,
            s,
            cx,
        ))
        .child(div().h(u(s, 4.0)))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(u(s, 36.0))
                .child(
                    div()
                        .text_size(u(s, 13.0))
                        .text_color(t::color(t::ERROR))
                        .child(sheet.error.clone()),
                )
                .child(
                    div()
                        .id("submit")
                        .w(u(s, 88.0))
                        .h(u(s, 36.0))
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(t::color(t::PRIMARY))
                        .text_size(u(s, 15.0))
                        .text_color(t::color(t::ON_PRIMARY))
                        .cursor_pointer()
                        .hover(|st| st.bg(t::mix(t::PRIMARY, 0xffffff, 0.12)))
                        .on_click(cx.listener(|this, _, _, cx| this.submit(cx)))
                        .child("Add"),
                ),
        )
}

fn tabs(sheet: &Sheet, inner: f32, s: f32, cx: &mut Context<Wauther>) -> impl IntoElement {
    let half = inner / 2.0;
    let marker = t::ease(sheet.tab_p);
    let mid = half * (0.5 + marker);
    let cell = |label: &'static str, tab: Tab| {
        div()
            .id(label)
            .w(u(s, half))
            .h(u(s, 34.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_size(u(s, 15.0))
            .text_color(t::color(if sheet.tab == tab {
                t::PRIMARY
            } else {
                t::TEXT_2
            }))
            .on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx)))
            .child(label)
    };
    div()
        .relative()
        .w_full()
        .h(u(s, 40.0))
        .child(
            div()
                .flex()
                .child(cell("Manually", Tab::Manual))
                .child(cell("From URI", Tab::Uri)),
        )
        .child(
            div()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .w_full()
                .h(px(1.0))
                .bg(t::color(t::OUTLINE_V)),
        )
        .child(
            // slanted ends 12% in at the top
            canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    let (w, h) = (64.0 * s, 6.0 * s);
                    let inset = w * 0.12;
                    let (x, y) = (
                        b.origin.x + px(mid * s - w / 2.0),
                        b.origin.y + b.size.height,
                    );
                    let pts = [
                        point(x, y),
                        point(x + px(inset), y - px(h)),
                        point(x + px(w - inset), y - px(h)),
                        point(x + px(w), y),
                    ];
                    let mut path = gpui::PathBuilder::fill();
                    path.move_to(pts[0]);
                    for p in &pts[1..] {
                        path.line_to(*p);
                    }
                    path.close();
                    if let Ok(path) = path.build() {
                        window.paint_path(path, t::color(t::PRIMARY));
                    }
                },
            )
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size_full(),
        )
}

#[allow(clippy::too_many_arguments)]
fn field(
    label: &'static str,
    f: &Field,
    index: usize,
    active: bool,
    secret: bool,
    revealed: bool,
    now: Instant,
    s: f32,
    cx: &mut Context<Wauther>,
) -> impl IntoElement {
    let masked = secret && !revealed;
    let chars = f.text.chars().zip(&f.typed).map(|(c, at)| {
        // only the name rises in. the key pop as typed
        let p = if index == 0 {
            ((now - *at).as_secs_f32() / t::RISE).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let e = t::ease(p);
        div()
            .relative()
            .top(u(s, (1.0 - e) * 10.0))
            .opacity(e)
            .child(if c == ' ' {
                '\u{a0}'.to_string()
            } else {
                c.to_string()
            })
    });
    let dots = div().flex().items_center().gap(u(s, 5.0)).children(
        (0..f.text.chars().count())
            .map(|_| div().size(u(s, 7.0)).rounded_full().bg(t::color(t::TEXT_2))),
    );

    div()
        .flex()
        .flex_col()
        .mb(u(s, 8.0))
        .child(
            div()
                .text_size(u(s, 12.0))
                .text_color(t::color(t::TEXT_2))
                .mb(u(s, 2.0))
                .child(label),
        )
        .child(
            div()
                .id(("field", index))
                .relative()
                .h(u(s, 40.0))
                .w_full()
                .pl(u(s, 12.0))
                .pr(u(s, if secret { 44.0 } else { 12.0 }))
                .rounded(u(s, 12.0))
                .border_1()
                .border_color(t::color(if active { t::PRIMARY } else { t::OUTLINE_V }))
                .flex()
                .items_center()
                .overflow_hidden()
                .cursor_text()
                .text_size(u(s, 16.0))
                .text_color(t::color(t::TEXT))
                .on_click(cx.listener(move |this, _, _, cx| this.set_field(index, cx)))
                .when(masked, |d| d.child(dots))
                .when(!masked, |d| d.child(div().flex().children(chars)))
                .when(active, |d| {
                    d.child(
                        div()
                            .ml(u(s, 1.0))
                            .w(u(s, 2.0))
                            .h(u(s, 20.0))
                            .bg(t::color(t::PRIMARY)),
                    )
                })
                .when(secret, |d| {
                    d.child(
                        div()
                            .id(("reveal", index))
                            .absolute()
                            .top(px(0.0))
                            .right(u(s, 2.0))
                            .size(u(s, 36.0))
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .hover(|st| st.bg(t::tint(0xffffff, 0.08)))
                            .on_click(cx.listener(|this, _, _, cx| this.toggle_sheet_reveal(cx)))
                            .child(icon(
                                if revealed { Icon::EyeOff } else { Icon::Eye },
                                s,
                                20.0,
                                t::color(t::TEXT_2),
                            )),
                    )
                }),
        )
}
