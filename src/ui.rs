use std::borrow::Cow;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::base::{TextSelection, TextSelectionLayer};
use gpui::{
    App, Bounds, ClipboardItem, Context, FocusHandle, Focusable, IntoElement, KeyDownEvent,
    ScrollHandle, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};

use crate::backend::{self, Vault};
use crate::components::card::{self, Held};
use crate::components::item::Item;
use crate::components::prompt::{self, PromptView, Sheet, Tab};
use crate::components::row::{self, RowView, Slide};
use crate::components::theme::{self as t, ease, step_toward, u};
use crate::components::toast::{self, Toast};
use crate::components::{header, scrim};

pub fn run(vault: Vault) -> Result<(), String> {
    gpui::application().run(move |cx: &mut App| {
        gpui::base::init(cx);
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(t::FONT)])
            .expect("fonts failed to load");
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        // the window and its contents grow with the monitor, so wide or 4K screens stay readable
        let s = cx.primary_display().map_or(1.0, |d| {
            (f32::from(d.bounds().size.height) / 1080.0).clamp(1.0, 2.0)
        });
        let start = size(px(420.0 * s), px(720.0 * s));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, start, cx))),
            window_min_size: Some(size(px(320.0 * s), px(480.0 * s))),
            titlebar: Some(TitlebarOptions {
                title: Some("WAuther".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(options, move |window, cx| {
            let view = cx.new(|cx| Wauther::new(vault, s, cx));
            window.focus(&view.focus_handle(cx), cx);
            view
        })
        .expect("window failed to open");
        cx.activate(true);
    });
    Ok(())
}

struct Undo {
    index: usize,
    name: String,
    secret: String,
}

pub struct Wauther {
    vault: Vault,
    s: f32,
    slides: HashMap<String, Slide>,
    undos: Vec<Undo>,
    toast: Option<Toast>,
    held: Option<Held>,
    add_p: f32,
    sheet: Sheet,
    focus_idx: Option<usize>,
    flash: Option<(String, Instant)>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    last: Instant,
    // codes and secrets, rebuilt only when a code rolls over or the vault changes
    items: Vec<Item>,
    items_dirty: bool,
    // true while the last frame was still moving, so the next frame's time is real
    animating: bool,
}

impl Focusable for Wauther {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Wauther {
    fn new(vault: Vault, s: f32, cx: &mut Context<Self>) -> Self {
        // codes and the countdown pies move on their own, so redraw a few times a second.
        // It stays silent when nothing on screen depends on the clock, to save work.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let alive = this.update(cx, |this, cx| {
                    if !this.items.is_empty()
                        || this.toast.is_some()
                        || this.sheet.open
                        || this.held.is_some()
                        || this.animating
                        || this.flash.is_some()
                    {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            vault,
            s,
            slides: HashMap::new(),
            undos: Vec::new(),
            toast: None,
            held: None,
            add_p: 0.0,
            sheet: Sheet::new(),
            focus_idx: None,
            flash: None,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            last: Instant::now(),
            items: Vec::new(),
            items_dirty: true,
            animating: false,
        }
    }

    fn load_items(&self, now_ms: u64) -> Vec<Item> {
        self.vault
            .rows(now_ms / 1000)
            .into_iter()
            .map(|row| Item {
                name: row.name.to_owned(),
                code: row.code,
                secret: row.secret.to_owned(),
                valid: row.valid,
                expires: row.expires,
                period: row.period,
            })
            .collect()
    }

    fn show_toast(&mut self, text: String, undo: bool) {
        let secs = if undo { 8 } else { 3 };
        self.toast = Some(Toast {
            text,
            undo,
            until: Instant::now() + Duration::from_secs(secs),
        });
    }

    // the copied row lights up briefly since desktops show no system confirmation
    pub fn copy(&mut self, name: &str, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.items.iter().find(|i| i.name == name) {
            cx.write_to_clipboard(ClipboardItem::new_string(item.code.clone()));
            self.flash = Some((name.to_owned(), Instant::now()));
            self.focus_idx = Some(index);
            cx.notify();
        }
    }

    // `top` is where the row starts in the window before scrolling
    pub fn hold(
        &mut self,
        name: &str,
        index: usize,
        top: f32,
        left: f32,
        width: f32,
        cx: &mut Context<Self>,
    ) {
        if self.held.is_some() || self.sheet.open {
            return;
        }
        let count = self.items.len();
        let (top_r, bottom_r) = t::radii(index, count);
        let scrolled = f32::from(self.scroll.offset().y) / self.s;
        self.held = Some(Held {
            name: name.to_owned(),
            from_top: top + scrolled,
            left,
            width,
            top_r,
            bottom_r,
            p: 0.0,
            closing: false,
            deleting: false,
            reveal: false,
        });
        cx.notify();
    }

    pub fn dismiss(&mut self, cx: &mut Context<Self>) {
        if let Some(h) = &mut self.held {
            h.closing = true;
        } else {
            self.sheet.clear();
        }
        cx.notify();
    }

    pub fn toggle_reveal(&mut self, cx: &mut Context<Self>) {
        if let Some(h) = &mut self.held {
            h.reveal = !h.reveal;
        }
        cx.notify();
    }

    pub fn toggle_sheet_reveal(&mut self, cx: &mut Context<Self>) {
        self.sheet.reveal = !self.sheet.reveal;
        cx.notify();
    }

    pub fn delete_held(&mut self, cx: &mut Context<Self>) {
        if let Some(h) = &mut self.held {
            h.closing = true;
            h.deleting = true;
        }
        cx.notify();
    }

    fn leave(&mut self, name: &str) {
        if let Some(slide) = self.slides.get_mut(name) {
            slide.leaving = true;
        }
    }

    fn finish(&mut self, name: &str, items: &[Item]) {
        self.slides.remove(name);
        let Some(index) = items.iter().position(|i| i.name == name) else {
            return;
        };
        let secret = items[index].secret.clone();
        match self.vault.remove(name) {
            Ok(()) => {
                self.undos.push(Undo {
                    index,
                    name: name.to_owned(),
                    secret,
                });
                self.show_toast(format!("Deleted {name}"), true);
            }
            Err(e) => self.show_toast(sentence(&e.to_string()), false),
        }
        self.items_dirty = true;
    }

    pub fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.undos.pop() else {
            return;
        };
        match self.vault.restore(undo.index, &undo.name, &undo.secret) {
            Ok(()) => {
                self.slides.insert(undo.name, Slide::new(0.0));
                self.toast = None;
                self.items_dirty = true;
            }
            Err(e) => self.show_toast(sentence(&e.to_string()), false),
        }
        cx.notify();
    }

    // flips vault encryption; the key lives in the system keyring
    pub fn toggle_encryption(&mut self, cx: &mut Context<Self>) {
        let result = if self.vault.is_encrypted() {
            self.vault.decrypt().map(|()| "Vault is plain JSON")
        } else {
            self.vault.encrypt().map(|()| "Vault encrypted")
        };
        match result {
            Ok(text) => self.show_toast(text.to_owned(), false),
            Err(e) => self.show_toast(sentence(&e.to_string()), false),
        }
        cx.notify();
    }

    pub fn open_prompt(&mut self, cx: &mut Context<Self>) {
        if self.held.is_none() {
            self.sheet.open = true;
            self.sheet.active = 0;
            self.sheet.reveal = false;
            self.sheet.error.clear();
            cx.notify();
        }
    }

    pub fn close_prompt(&mut self, cx: &mut Context<Self>) {
        self.sheet.clear();
        cx.notify();
    }

    pub fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.sheet.error.clear();
        self.sheet.reveal = false;
        self.sheet.tab = tab;
        cx.notify();
    }

    pub fn set_field(&mut self, index: usize, cx: &mut Context<Self>) {
        self.sheet.active = index;
        cx.notify();
    }

    pub fn submit(&mut self, cx: &mut Context<Self>) {
        let sheet = &self.sheet;
        let result = match sheet.tab {
            Tab::Manual => self
                .vault
                .add(&sheet.name.text, &sheet.key.text)
                .map(|()| sheet.name.text.trim().to_owned()),
            Tab::Uri => self.vault.add_uri(&sheet.uri.text, Some(&sheet.name.text)),
        };
        match result {
            Ok(name) => {
                self.sheet.clear();
                self.slides.insert(name, Slide::new(0.0));
                self.items_dirty = true;
            }
            Err(e) => self.sheet.error = sentence(&e.to_string()),
        }
        cx.notify();
    }

    fn key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = ev.keystroke.key.as_str();
        let m = &ev.keystroke.modifiers;
        if key == "escape" {
            self.dismiss(cx);
            return;
        }
        if self.held.is_some() {
            // text on the card can be highlighted; copy it like any desktop app
            if key == "c" && (m.control || m.platform) {
                let text = TextSelection::selected_text(window, cx);
                if !text.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            return;
        }
        if self.sheet.open {
            match key {
                "enter" => self.submit(cx),
                "tab" => {
                    self.sheet.active = if m.shift {
                        0
                    } else {
                        1 - self.sheet.active
                    }
                }
                "backspace" => self.sheet.current().pop(),
                "v" if m.control || m.platform => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|c| c.text()) {
                        self.sheet.current().paste(&text);
                    }
                }
                _ if !m.control && !m.platform => {
                    if let Some(typed) = &ev.keystroke.key_char {
                        self.sheet.current().paste(typed);
                    }
                }
                _ => {}
            }
            cx.notify();
            return;
        }

        let items = &self.items;
        let Some(last) = items.len().checked_sub(1) else {
            if key == "n" {
                self.open_prompt(cx);
            }
            return;
        };
        match key {
            "n" => self.open_prompt(cx),
            "down" => self.focus_idx = Some(self.focus_idx.map_or(0, |f| (f + 1).min(last))),
            "up" => self.focus_idx = Some(self.focus_idx.map_or(last, |f| f.saturating_sub(1))),
            "enter" => {
                if let Some(i) = self.focus_idx.filter(|i| *i <= last) {
                    let name = items[i].name.clone();
                    self.copy(&name, i, cx);
                }
            }
            "delete" => {
                if let Some(i) = self.focus_idx.filter(|i| *i <= last) {
                    let name = items[i].name.clone();
                    self.leave(&name);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    // steps every animation toward its target; true while anything is still moving
    fn advance(&mut self, dt: f32, now: Instant, items: &[Item]) -> bool {
        let step = dt / t::MORPH;
        let mut moving = false;

        let goal = if self.sheet.open { 1.0 } else { 0.0 };
        if self.add_p != goal {
            self.add_p = step_toward(self.add_p, goal, step);
            moving = true;
        }
        let goal = if self.sheet.tab == Tab::Uri { 1.0 } else { 0.0 };
        if self.sheet.tab_p != goal {
            self.sheet.tab_p = step_toward(self.sheet.tab_p, goal, dt / 0.25);
            moving = true;
        }

        if let Some(h) = &mut self.held {
            let goal = if h.closing { 0.0 } else { 1.0 };
            if h.p != goal {
                h.p = step_toward(h.p, goal, step);
                moving = true;
            }
        }
        if self
            .held
            .as_ref()
            .is_some_and(|h| !items.iter().any(|i| i.name == h.name))
        {
            self.held = None;
        }
        if let Some(h) = self.held.take_if(|h| h.closing && h.p <= 0.0) {
            if h.deleting {
                self.leave(&h.name);
            }
        }

        let mut finished: Vec<String> = Vec::new();
        for item in items {
            let hidden = self
                .held
                .as_ref()
                .is_some_and(|h| h.name == item.name && !(h.closing && !h.deleting));
            let slide = self
                .slides
                .entry(item.name.clone())
                .or_insert_with(|| Slide::new(1.0));
            let goal = if slide.leaving || hidden { 0.0 } else { 1.0 };
            if slide.h != goal {
                slide.h = step_toward(slide.h, goal, step);
                moving = true;
            }
            if slide.leaving && slide.h <= 0.0 {
                finished.push(item.name.clone());
            }
        }
        for name in finished {
            self.finish(&name, items);
        }

        if self.toast.as_ref().is_some_and(|t| t.until <= now) {
            self.toast = None;
        }
        if self
            .flash
            .as_ref()
            .is_some_and(|(_, at)| (now - *at).as_secs_f32() >= t::FLASH)
        {
            self.flash = None;
        }
        moving || self.flash.is_some() || self.sheet.rising(now)
    }
}

fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

impl Render for Wauther {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        // only a frame that follows another moving frame takes real time from the clock.
        // The first frame after a pause starts from zero, so nothing jumps at the start.
        let dt = if self.animating {
            (now - self.last).as_secs_f32().min(0.1)
        } else {
            0.0
        };
        self.last = now;

        let s = self.s;
        let viewport = window.viewport_size();
        let (vw, vh) = (
            f32::from(viewport.width) / s,
            f32::from(viewport.height) / s,
        );

        let now_ms = backend::now() * 1000;
        let mut items = std::mem::take(&mut self.items);
        if self.items_dirty || items.iter().any(|i| i.expires <= now_ms) {
            items = self.load_items(now_ms);
            self.items_dirty = false;
        }
        let moving = self.advance(dt, now, &items);
        // a finished delete changes the list, so read it again before drawing this frame
        if self.items_dirty {
            items = self.load_items(now_ms);
            self.items_dirty = false;
        }
        self.animating = moving;
        if moving {
            window.request_animation_frame();
        }
        self.items = items;
        let items = &self.items;

        let modal = self.held.is_some() || self.sheet.open;
        let column = (vw - 2.0 * t::PAD).min(t::COLUMN);
        let left = (vw - column) / 2.0;
        let mut top = t::HEADER_H + t::SPACER_TOP;

        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let slide = &self.slides[&item.name];
            let grow = ease(slide.h);
            let held = self
                .held
                .as_ref()
                .filter(|h| h.name == item.name)
                .map(|h| (h.closing && !h.deleting, ease(h.p)));
            // the row's own face returns only once the card is nearly back in its slot
            let alpha = match held {
                Some((true, e)) => ((0.5 - e) / 0.5).clamp(0.0, 1.0),
                Some((false, _)) => 0.0,
                None => 1.0,
            };
            let lit = self
                .flash
                .as_ref()
                .filter(|(name, _)| *name == item.name)
                .map_or(0.0, |(_, at)| 1.0 - (now - *at).as_secs_f32() / t::FLASH);
            let view = RowView {
                index,
                count: items.len(),
                grow,
                alpha,
                interactive: !modal && !slide.leaving && grow >= 1.0,
                focused: self.focus_idx == Some(index) && !modal,
                lit: lit.max(0.0),
                top,
                left,
                width: column,
            };
            top += (t::ROW_H + t::GAP) * grow;
            if grow > 0.0 {
                rows.push(row::view(item, &view, s, cx).into_any_element());
            }
        }

        let body = if items.is_empty() {
            div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(u(s, 6.0))
                .child(
                    div()
                        .text_size(u(s, 20.0))
                        .text_color(t::color(t::TEXT))
                        .child("No keys yet"),
                )
                .child(
                    div()
                        .text_size(u(s, 14.0))
                        .text_color(t::color(t::TEXT_2))
                        .child("Press N to add one"),
                )
                .into_any_element()
        } else {
            div()
                .id("list")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .child(
                    div().flex().flex_col().items_center().w_full().child(
                        div()
                            .flex()
                            .flex_col()
                            .w(u(s, column))
                            .child(div().flex_none().h(u(s, t::SPACER_TOP)))
                            .children(rows)
                            .child(div().flex_none().h(u(s, t::SPACER_BOTTOM))),
                    ),
                )
                .into_any_element()
        };

        let card_p = self.held.as_ref().map_or(0.0, |h| ease(h.p));
        let level = card_p.max(ease(self.add_p));
        let card = self.held.as_ref().and_then(|h| {
            let item = items.iter().find(|i| i.name == h.name)?;
            Some(card::view(h, item, vh, s, cx).into_any_element())
        });
        let prompt = prompt::view(
            &PromptView {
                sheet: &self.sheet,
                p: self.add_p,
                card: card_p,
                enabled: self.held.is_none(),
                vw,
                vh,
                now,
            },
            s,
            cx,
        )
        .into_any_element();

        div()
            .relative()
            .size_full()
            .bg(t::color(t::SURFACE))
            .text_color(t::color(t::TEXT))
            .font_family("Dangrek")
            .child(TextSelectionLayer)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .child(header::view(s, self.vault.is_encrypted(), cx))
            .child(
                div()
                    .absolute()
                    .top(u(s, t::HEADER_H))
                    .left(px(0.0))
                    .right(px(0.0))
                    .bottom(px(0.0))
                    .child(body),
            )
            .child(row::fades(s))
            .when(level > 0.0, |d| d.child(scrim::view(level, cx)))
            .children(card)
            .child(prompt)
            .children(self.toast.as_ref().map(|toast| toast::view(toast, s, cx)))
    }
}
