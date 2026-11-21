#![allow(deprecated)]

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Event, FontId, Id, Key, Layout, Margin, Mesh,
    Modifiers, Order, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind,
    TextEdit, Ui, UiBuilder, Vec2, pos2, vec2,
};

use crate::backend::{self, Vault};

const SURFACE: Color32 = Color32::from_rgb(0x10, 0x14, 0x18);
const CONTAINER: Color32 = Color32::from_rgb(0x1d, 0x20, 0x24);
const HIGH: Color32 = Color32::from_rgb(0x27, 0x2a, 0x2f);
const HIGHEST: Color32 = Color32::from_rgb(0x32, 0x35, 0x3a);
const TEXT: Color32 = Color32::from_rgb(0xe0, 0xe2, 0xe8);
const TEXT_2: Color32 = Color32::from_rgb(0xc3, 0xc7, 0xcf);
const OUTLINE: Color32 = Color32::from_rgb(0x8d, 0x91, 0x99);
const OUTLINE_V: Color32 = Color32::from_rgb(0x43, 0x47, 0x4e);
const PRIMARY: Color32 = Color32::from_rgb(0x9f, 0xca, 0xff);
const ON_PRIMARY: Color32 = Color32::from_rgb(0x00, 0x32, 0x58);
const PRIMARY_C: Color32 = Color32::from_rgb(0x00, 0x49, 0x7d);
const ON_PRIMARY_C: Color32 = Color32::from_rgb(0xd1, 0xe4, 0xff);
const SECONDARY_C: Color32 = Color32::from_rgb(0x3b, 0x48, 0x58);
const TERTIARY_C: Color32 = Color32::from_rgb(0x52, 0x3f, 0x5f);
const ERROR: Color32 = Color32::from_rgb(0xff, 0xb4, 0xab);
const ON_ERROR: Color32 = Color32::from_rgb(0x69, 0x00, 0x05);
const INVERSE: Color32 = Color32::from_rgb(0xe0, 0xe2, 0xe8);
const ON_INVERSE: Color32 = Color32::from_rgb(0x2e, 0x31, 0x35);
const INVERSE_PRIMARY: Color32 = Color32::from_rgb(0x00, 0x61, 0xa4);

const ROW_H: f32 = 56.0;
const GAP: f32 = 3.0;
const COLUMN: f32 = 560.0;
const R_END: f32 = 24.0;
const R_MID: f32 = 6.0;
const R_NEAR: f32 = 22.0;
const THRESH: f32 = 88.0;
const MOVE: f32 = 8.0;
const HOLD: f64 = 0.45;
const WARN_SECS: f64 = 5.0;
const SHEET_H: f32 = 340.0;

pub fn run(vault: Vault) -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Auther")
            .with_inner_size([420.0, 720.0])
            .with_min_inner_size([320.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native(
        "wauther",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(visuals());
            Ok(Box::new(App::new(vault)))
        }),
    )
}

fn visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = SURFACE;
    v.window_fill = HIGH;
    v.extreme_bg_color = HIGHEST;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = PRIMARY_C;
    v.selection.stroke = Stroke::new(1.0_f32, ON_PRIMARY_C);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
    ] {
        w.corner_radius = CornerRadius::same(12);
    }
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, OUTLINE_V);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, OUTLINE);
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, PRIMARY);
    v
}

#[derive(Clone)]
struct Item {
    name: String,
    code: String,
    secret: String,
    valid: bool,
    expires: u64,
    period: u64,
}

// swipe and collapse state of one row
struct Slide {
    x: f32,
    v: f32,
    h: f32,
    grabbed: bool,
    horizontal: Option<bool>,
    travel: Vec2,
    fired: bool,
    leaving: bool,
}

impl Slide {
    fn new(h: f32) -> Self {
        Self {
            x: 0.0,
            v: 0.0,
            h,
            grabbed: false,
            horizontal: None,
            travel: Vec2::ZERO,
            fired: false,
            leaving: false,
        }
    }

    // the spring overshoots on release; a leaving row slides off without bouncing
    fn step(&mut self, dt: f32, width: f32) -> bool {
        let (target, k, c) = if self.leaving {
            (-width * 1.05, 400.0, 40.0)
        } else {
            (0.0, 260.0, 17.0)
        };
        self.v += (-k * (self.x - target) - c * self.v) * dt;
        self.x += self.v * dt;
        if (self.x - target).abs() < 0.2 && self.v.abs() < 2.0 {
            self.x = target;
            self.v = 0.0;
            return false;
        }
        true
    }
}

struct Undo {
    index: usize,
    name: String,
    secret: String,
}

struct Toast {
    text: String,
    undo: bool,
    until: f64,
}

struct Menu {
    name: String,
    anchor: Pos2,
    up: bool,
}

#[derive(PartialEq)]
enum Tab {
    Manual,
    Uri,
}

struct Sheet {
    open: bool,
    tab: Tab,
    name: String,
    key: String,
    uri: String,
    error: String,
    focus: bool,
}

enum Action {
    CopyKey(String),
    CopyCode(String),
    Leave(String),
    Finish(String),
    Undo,
    Submit,
}

struct App {
    vault: Vault,
    slides: HashMap<String, Slide>,
    undos: Vec<Undo>,
    toast: Option<Toast>,
    menu: Option<Menu>,
    sheet: Sheet,
    focus: Option<usize>,
    swiped: Option<(usize, f32)>,
    touch: bool,
}

impl App {
    fn new(vault: Vault) -> Self {
        Self {
            vault,
            slides: HashMap::new(),
            undos: Vec::new(),
            toast: None,
            menu: None,
            sheet: Sheet {
                open: false,
                tab: Tab::Manual,
                name: String::new(),
                key: String::new(),
                uri: String::new(),
                error: String::new(),
                focus: false,
            },
            focus: None,
            swiped: None,
            touch: false,
        }
    }

    fn items(&self) -> Vec<Item> {
        self.vault
            .rows(backend::now())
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

    fn show_toast(&mut self, time: f64, text: String, undo: bool) {
        self.toast = Some(Toast {
            text,
            undo,
            until: time + if undo { 8.0 } else { 2.4 },
        });
    }

    // a copy toast never replaces an Undo that is still waiting
    fn copied(&mut self, ctx: &egui::Context, time: f64, what: &str, name: &str, text: String) {
        ctx.copy_text(text);
        if self
            .toast
            .as_ref()
            .is_some_and(|t| t.undo && t.until > time)
        {
            return;
        }
        self.show_toast(time, format!("Copied {what} · {name}"), false);
    }

    fn apply(&mut self, ctx: &egui::Context, time: f64, items: &[Item], action: Action) {
        match action {
            Action::CopyKey(name) => {
                if let Some(item) = items.iter().find(|i| i.name == name) {
                    self.copied(ctx, time, "key", &name, item.secret.clone());
                }
            }
            Action::CopyCode(name) => {
                if let Some(item) = items.iter().find(|i| i.name == name) {
                    self.copied(ctx, time, "code", &name, item.code.clone());
                }
            }
            Action::Leave(name) => {
                if let Some(slide) = self.slides.get_mut(&name) {
                    slide.leaving = true;
                }
            }
            Action::Finish(name) => {
                self.slides.remove(&name);
                let Some(index) = items.iter().position(|i| i.name == name) else {
                    return;
                };
                let secret = items[index].secret.clone();
                match self.vault.remove(&name) {
                    Ok(()) => {
                        self.undos.push(Undo {
                            index,
                            name: name.clone(),
                            secret,
                        });
                        self.show_toast(time, format!("Deleted {name}"), true);
                    }
                    Err(e) => self.show_toast(time, sentence(&e.to_string()), false),
                }
            }
            Action::Undo => {
                let Some(undo) = self.undos.pop() else {
                    return;
                };
                match self.vault.restore(undo.index, &undo.name, &undo.secret) {
                    Ok(()) => {
                        self.slides.insert(undo.name, Slide::new(0.0));
                        self.toast = None;
                    }
                    Err(e) => self.show_toast(time, sentence(&e.to_string()), false),
                }
            }
            Action::Submit => self.submit(),
        }
    }

    fn submit(&mut self) {
        let sheet = &self.sheet;
        let result = match sheet.tab {
            Tab::Manual => self
                .vault
                .add(&sheet.name, &sheet.key)
                .map(|()| sheet.name.trim().to_owned()),
            Tab::Uri => self.vault.add_uri(&sheet.uri, Some(&sheet.name)),
        };
        match result {
            Ok(name) => {
                self.sheet.open = false;
                self.sheet.name.clear();
                self.sheet.key.clear();
                self.sheet.uri.clear();
                self.sheet.error.clear();
                self.slides.insert(name, Slide::new(0.0));
            }
            Err(e) => self.sheet.error = sentence(&e.to_string()),
        }
    }
}

fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        let time = ctx.input(|i| i.time);
        let items = self.items();
        let mut actions = Vec::new();

        self.track_touch(ctx);
        self.keys(ctx, &items, &mut actions);
        if self.toast.as_ref().is_some_and(|t| t.until <= time) {
            self.toast = None;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(SURFACE))
            .show(ui, |ui| {
                self.header(ui);
                self.list(ui, &items, &mut actions);
            });

        self.fab(ctx);
        self.sheet_ui(ctx, &mut actions);
        self.toast_ui(ctx, &mut actions);
        self.menu_ui(ctx, &items, &mut actions);

        for action in actions {
            self.apply(ctx, time, &items, action);
        }
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

impl App {
    fn track_touch(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            for event in &i.events {
                match event {
                    Event::Touch { .. } => self.touch = true,
                    Event::PointerButton {
                        button: PointerButton::Secondary,
                        ..
                    } => self.touch = false,
                    _ => {}
                }
            }
        });
    }

    fn keys(&mut self, ctx: &egui::Context, items: &[Item], actions: &mut Vec<Action>) {
        let typing = ctx.egui_wants_keyboard_input();
        let key = |k: Key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, k));

        if key(Key::Escape) && self.menu.take().is_none() {
            self.sheet.open = false;
        }
        if typing || self.sheet.open {
            return;
        }
        if key(Key::N) {
            self.menu = None;
            self.sheet.open = true;
            self.sheet.focus = true;
        }
        if items.is_empty() {
            return;
        }
        let last = items.len() - 1;
        if key(Key::ArrowDown) {
            self.focus = Some(self.focus.map_or(0, |f| (f + 1).min(last)));
        }
        if key(Key::ArrowUp) {
            self.focus = Some(self.focus.map_or(last, |f| f.saturating_sub(1)));
        }
        if let Some(item) = self.focus.and_then(|f| items.get(f)) {
            if key(Key::Enter) {
                actions.push(Action::CopyKey(item.name.clone()));
            }
            if key(Key::Delete) {
                actions.push(Action::Leave(item.name.clone()));
            }
        }
    }

    fn header(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 88.0), Sense::hover());
        let p = ui.painter();
        let x = column_left(rect.width()) + rect.left();
        let tile = Rect::from_min_size(pos2(x, rect.center().y - 20.0 + 4.0), Vec2::splat(40.0));
        p.rect_filled(tile, 12.0, TERTIARY_C);
        p.text(
            tile.center(),
            Align2::CENTER_CENTER,
            "W",
            FontId::proportional(26.0),
            Color32::WHITE,
        );
        p.text(
            tile.left_bottom() + vec2(5.0, -4.0),
            Align2::LEFT_BOTTOM,
            "74",
            FontId::proportional(9.0),
            Color32::WHITE.gamma_multiply(0.7),
        );
        p.text(
            pos2(tile.right() + 14.0, tile.center().y),
            Align2::LEFT_CENTER,
            "Auther",
            FontId::proportional(28.0),
            TEXT,
        );
        if self.menu.is_some() {
            p.rect_filled(rect, 0.0, SURFACE.gamma_multiply(0.7));
        }
    }

    fn list(&mut self, ui: &mut Ui, items: &[Item], actions: &mut Vec<Action>) {
        let area = ui.available_rect_before_wrap();
        if items.is_empty() {
            let p = ui.painter();
            p.text(
                area.center() - vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                "No keys yet",
                FontId::proportional(20.0),
                TEXT,
            );
            p.text(
                area.center() + vec2(0.0, 14.0),
                Align2::CENTER_CENTER,
                "Press N to add one",
                FontId::proportional(14.0),
                OUTLINE,
            );
            return;
        }

        let column = (area.width() - 32.0).min(COLUMN);
        let swiped = self.swiped;
        let mut next_swiped = None;
        let dt = ui.input(|i| i.stable_dt).min(0.05);
        let scroll = egui::containers::scroll_area::ScrollSource {
            drag: egui::containers::scroll_area::DragScroll::Never,
            ..egui::containers::scroll_area::ScrollSource::ALL
        };

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .scroll_source(scroll)
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.set_max_width(column);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(8.0);
                    for (i, item) in items.iter().enumerate() {
                        let ctx = RowCtx {
                            index: i,
                            count: items.len(),
                            swiped,
                            dt,
                        };
                        if let Some(s) = self.row(ui, item, &ctx, actions) {
                            next_swiped = Some((i, s));
                        }
                    }
                    ui.add_space(96.0);
                });
            });

        self.swiped = next_swiped;
        fade(ui.painter(), area);
    }

    // returns the swipe progress (0..=1) when the row is moved
    fn row(
        &mut self,
        ui: &mut Ui,
        item: &Item,
        rc: &RowCtx,
        actions: &mut Vec<Action>,
    ) -> Option<f32> {
        let menu_open = self.menu.is_some();
        let active = self.menu.as_ref().is_some_and(|m| m.name == item.name);
        let width = ui.available_width();
        let time = ui.input(|i| i.time);
        let slide = self
            .slides
            .entry(item.name.clone())
            .or_insert_with(|| Slide::new(1.0));

        let target_h = if slide.leaving && slide.x <= -width {
            0.0
        } else {
            1.0
        };
        let moving = slide.h != target_h;
        slide.h = step_toward(slide.h, target_h, rc.dt / 0.24);
        let height = ROW_H * slide.h;
        if slide.leaving && slide.h <= 0.0 {
            actions.push(Action::Finish(item.name.clone()));
            return None;
        }

        let sense = if menu_open || slide.leaving {
            Sense::hover()
        } else {
            Sense::click_and_drag()
        };
        let (slot, resp) = ui.allocate_exact_size(vec2(width, height), sense);
        ui.add_space(GAP * slide.h);

        if resp.drag_started() {
            slide.grabbed = true;
            slide.horizontal = None;
            slide.travel = Vec2::ZERO;
        }
        if resp.is_pointer_button_down_on() && !slide.grabbed && !slide.fired {
            // touch hold opens the menu; a mouse hold does not
            let held = ui.input(|i| i.pointer.press_start_time()).map(|t| time - t);
            if self.touch && held.is_some_and(|h| h >= HOLD) && slide.x.abs() < MOVE {
                slide.fired = true;
                let x = ui
                    .input(|i| i.pointer.interact_pos())
                    .map_or(slot.center().x, |p| p.x);
                self.menu = Some(open_menu(item.name.clone(), x, slot, ui.ctx()));
            }
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
        if resp.dragged_by(PointerButton::Primary) {
            let delta = resp.drag_delta();
            slide.travel += delta;
            if slide.horizontal.is_none() && slide.travel.length() > MOVE {
                slide.horizontal = Some(slide.travel.x.abs() > slide.travel.y.abs());
            }
            match slide.horizontal {
                Some(true) => {
                    slide.x = (slide.x + delta.x).clamp(-width, width);
                    slide.v = 0.0;
                }
                Some(false) => ui.scroll_with_delta(vec2(0.0, delta.y)),
                None => {}
            }
        }
        if resp.drag_stopped() {
            slide.grabbed = false;
            if slide.horizontal == Some(true) {
                if slide.x > THRESH {
                    actions.push(Action::CopyCode(item.name.clone()));
                } else if slide.x < -THRESH {
                    actions.push(Action::Leave(item.name.clone()));
                }
            }
        }
        if resp.clicked() && !slide.fired {
            actions.push(Action::CopyKey(item.name.clone()));
            self.focus = Some(rc.index);
        }
        if resp.secondary_clicked() {
            let x = ui
                .input(|i| i.pointer.interact_pos())
                .map_or(slot.center().x, |p| p.x);
            self.menu = Some(open_menu(item.name.clone(), x, slot, ui.ctx()));
        }
        if !resp.is_pointer_button_down_on() {
            slide.fired = false;
        }

        let slide = self.slides.get_mut(&item.name)?;
        let mut animating = moving;
        if !slide.grabbed {
            animating |= slide.step(rc.dt, width);
        }
        if animating {
            ui.ctx().request_repaint();
        }

        let progress = (slide.x.abs() / THRESH).min(1.0);
        let corners = corners(rc);
        let p = ui.painter().with_clip_rect(slot.intersect(ui.clip_rect()));
        let moved = slot.translate(vec2(slide.x, 0.0));

        if slide.x > 0.0 {
            let pill = Rect::from_min_max(
                pos2(slot.left() + 4.0, slot.top() + 4.0),
                pos2(
                    (slot.left() + slide.x - 4.0).max(slot.left() + 4.0),
                    slot.bottom() - 4.0,
                ),
            );
            pill_icon(&p, pill, PRIMARY, ON_PRIMARY, Icon::Copy);
        } else if slide.x < 0.0 {
            let pill = Rect::from_min_max(
                pos2(
                    (slot.right() + slide.x + 4.0).min(slot.right() - 4.0),
                    slot.top() + 4.0,
                ),
                pos2(slot.right() - 4.0, slot.bottom() - 4.0),
            );
            pill_icon(&p, pill, ERROR, ON_ERROR, Icon::Trash);
        }

        let hover = resp.hovered() && !menu_open;
        let fill = if hover { HIGH } else { CONTAINER };
        p.rect_filled(moved, corners, fill);
        if self.focus == Some(rc.index) && !menu_open {
            p.rect_stroke(
                moved,
                corners,
                Stroke::new(2.0_f32, PRIMARY),
                StrokeKind::Inside,
            );
        }
        paint_item(&p, moved, item);
        if menu_open && !active {
            p.rect_filled(moved, corners, SURFACE.gamma_multiply(0.7));
        }

        (slide.x != 0.0).then_some(progress)
    }

    fn fab(&mut self, ctx: &egui::Context) {
        let t = ctx.animate_bool_with_time(Id::new("fab"), !self.sheet.open, 0.16);
        if t <= 0.0 {
            return;
        }
        egui::Area::new(Id::new("fab_area"))
            .order(Order::Foreground)
            .anchor(Align2::RIGHT_BOTTOM, Vec2::ZERO)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::click());
                let fill = if resp.is_pointer_button_down_on() {
                    mix(PRIMARY_C, ON_PRIMARY_C, 0.20)
                } else if resp.hovered() {
                    mix(PRIMARY_C, ON_PRIMARY_C, 0.12)
                } else {
                    PRIMARY_C
                };
                let shape = CornerRadius {
                    nw: 20,
                    ne: 0,
                    sw: 0,
                    se: 0,
                };
                let dim = if self.menu.is_some() { 0.3 } else { 1.0 };
                ui.painter()
                    .rect_filled(rect, shape, fill.gamma_multiply(t * dim));
                icon(
                    ui.painter(),
                    Icon::Plus,
                    rect.center(),
                    1.2,
                    ON_PRIMARY_C.gamma_multiply(t * dim),
                );
                if resp.clicked() && self.menu.is_none() {
                    self.sheet.open = true;
                    self.sheet.focus = true;
                }
            });
    }

    fn sheet_ui(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let t = ctx.animate_bool_with_time(Id::new("sheet"), self.sheet.open, 0.26);
        if t <= 0.0 {
            return;
        }
        let eased = 1.0 - (1.0 - t).powi(3);
        let screen = ctx.content_rect();
        let top = -SHEET_H * (1.0 - eased);
        let full = Rect::from_min_size(pos2(screen.left(), top), vec2(screen.width(), SHEET_H));

        egui::Area::new(Id::new("sheet_area"))
            .order(Order::Foreground)
            .fixed_pos(full.min)
            .show(ctx, |ui| {
                ui.allocate_rect(full, Sense::click());
                ui.painter().rect_filled(
                    full,
                    CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: R_END as u8,
                        se: R_END as u8,
                    },
                    HIGH,
                );

                let close =
                    Rect::from_min_size(pos2(full.right() - 44.0, full.top()), Vec2::splat(44.0));
                let close_resp = ui.interact(close, Id::new("sheet_close"), Sense::click());
                let close_fill = if close_resp.hovered() {
                    mix(HIGHEST, Color32::WHITE, 0.08)
                } else {
                    HIGHEST
                };
                ui.painter().rect_filled(
                    close,
                    CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 16,
                        se: 0,
                    },
                    close_fill,
                );
                icon(ui.painter(), Icon::Close, close.center(), 0.9, TEXT);
                if close_resp.clicked() {
                    self.sheet.open = false;
                }

                let inner = Rect::from_min_max(
                    pos2(full.left() + 24.0, full.top() + 28.0),
                    pos2(full.right() - 24.0, full.bottom() - 24.0),
                );
                let inner = Rect::from_center_size(
                    inner.center(),
                    vec2(inner.width().min(COLUMN), inner.height()),
                );
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .max_rect(inner)
                        .layout(Layout::top_down(Align::Min)),
                );
                self.form(&mut child, actions);
            });
    }

    fn form(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let tile = Rect::from_min_size(ui.cursor().min, Vec2::splat(32.0));
        ui.painter().rect_filled(tile, 10.0, TERTIARY_C);
        ui.painter().text(
            tile.center(),
            Align2::CENTER_CENTER,
            "W",
            FontId::proportional(20.0),
            Color32::WHITE,
        );
        ui.painter().text(
            pos2(tile.right() + 12.0, tile.center().y),
            Align2::LEFT_CENTER,
            "Auther",
            FontId::proportional(22.0),
            TEXT,
        );
        ui.add_space(32.0 + 10.0);
        let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
        ui.painter().text(
            title.center(),
            Align2::CENTER_CENTER,
            "A D D   A   K E Y",
            FontId::proportional(15.0),
            TEXT,
        );
        ui.add_space(6.0);

        self.tabs(ui);
        ui.add_space(14.0);

        let sheet = &mut self.sheet;
        let (first, mut enter) = match sheet.tab {
            Tab::Manual => {
                let name = field(ui, "Name", &mut sheet.name, false);
                let key = field(ui, "Key", &mut sheet.key, true);
                let enter = [&name, &key]
                    .iter()
                    .any(|r| r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)));
                (name, enter)
            }
            Tab::Uri => {
                let name = field(ui, "Name (optional)", &mut sheet.name, false);
                let uri = field(ui, "otpauth:// URI", &mut sheet.uri, true);
                let enter = [&name, &uri]
                    .iter()
                    .any(|r| r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)));
                (uri, enter)
            }
        };
        if sheet.focus {
            first.request_focus();
            sheet.focus = false;
        }

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let (msg, _) = ui.allocate_exact_size(
                vec2((ui.available_width() - 96.0).max(0.0), 36.0),
                Sense::hover(),
            );
            ui.painter().text(
                msg.left_center(),
                Align2::LEFT_CENTER,
                &sheet.error,
                FontId::proportional(13.0),
                ERROR,
            );
            let (rect, resp) = ui.allocate_exact_size(vec2(88.0, 36.0), Sense::click());
            let fill = if resp.hovered() {
                mix(PRIMARY, Color32::WHITE, 0.12)
            } else {
                PRIMARY
            };
            ui.painter().rect_filled(rect, 18.0, fill);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Add",
                FontId::proportional(15.0),
                ON_PRIMARY,
            );
            enter |= resp.clicked();
        });
        if enter {
            actions.push(Action::Submit);
        }
    }

    fn tabs(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        let half = rect.width() / 2.0;
        let labels = [("Manually", Tab::Manual), ("From URI", Tab::Uri)];
        for (n, (label, tab)) in labels.into_iter().enumerate() {
            let cell = Rect::from_min_size(
                pos2(rect.left() + half * n as f32, rect.top()),
                vec2(half, 34.0),
            );
            let resp = ui.interact(cell, Id::new(("tab", n)), Sense::click());
            let color = if self.sheet.tab == tab {
                PRIMARY
            } else {
                TEXT_2
            };
            ui.painter().text(
                cell.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(15.0),
                color,
            );
            if resp.clicked() {
                self.sheet.error.clear();
                self.sheet.tab = tab;
                self.sheet.focus = true;
            }
        }
        let p = ui.painter();
        p.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0_f32, OUTLINE_V),
        );
        let slot =
            ui.ctx()
                .animate_bool_with_time(Id::new("marker"), self.sheet.tab == Tab::Uri, 0.25);
        let mid = rect.left() + half * (0.5 + slot);
        let (w, h) = (64.0, 6.0);
        let y = rect.bottom() + 0.5;
        // slanted ends: 12% in at the top, like the preview
        let inset = w * 0.12;
        p.add(Shape::convex_polygon(
            vec![
                pos2(mid - w / 2.0, y),
                pos2(mid - w / 2.0 + inset, y - h),
                pos2(mid + w / 2.0 - inset, y - h),
                pos2(mid + w / 2.0, y),
            ],
            PRIMARY,
            Stroke::NONE,
        ));
    }

    fn toast_ui(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let shown = self.toast.as_ref().filter(|t| !t.text.is_empty());
        let t = ctx.animate_bool_with_time(Id::new("toast"), shown.is_some(), 0.16);
        let Some(toast) = shown else {
            return;
        };
        let (text, undo) = (toast.text.clone(), toast.undo);
        egui::Area::new(Id::new("toast_area"))
            .order(Order::Tooltip)
            .anchor(Align2::LEFT_BOTTOM, vec2(16.0, -16.0 + 6.0 * (1.0 - t)))
            .interactable(shown.is_some())
            .show(ctx, |ui| {
                let font = FontId::proportional(15.0);
                let galley =
                    ui.painter()
                        .layout_no_wrap(text, font.clone(), ON_INVERSE.gamma_multiply(t));
                let button = if undo { 64.0 } else { 0.0 };
                let size = vec2(galley.size().x + 16.0 + 16.0 + button + 8.0, 44.0);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                ui.painter()
                    .rect_filled(rect, 12.0, INVERSE.gamma_multiply(t));
                ui.painter().galley(
                    pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0),
                    galley,
                    ON_INVERSE,
                );
                if undo {
                    let b = Rect::from_min_size(
                        pos2(rect.right() - 8.0 - 56.0, rect.center().y - 14.0),
                        vec2(56.0, 28.0),
                    );
                    let resp = ui.interact(b, Id::new("undo"), Sense::click());
                    if resp.hovered() {
                        ui.painter()
                            .rect_filled(b, 8.0, PRIMARY_C.gamma_multiply(0.12 * t));
                    }
                    ui.painter().text(
                        b.center(),
                        Align2::CENTER_CENTER,
                        "Undo",
                        FontId::proportional(15.0),
                        INVERSE_PRIMARY.gamma_multiply(t),
                    );
                    if resp.clicked() {
                        actions.push(Action::Undo);
                    }
                }
            });
    }

    fn menu_ui(&mut self, ctx: &egui::Context, items: &[Item], actions: &mut Vec<Action>) {
        let Some(menu) = &self.menu else {
            return;
        };
        if !items.iter().any(|i| i.name == menu.name) {
            self.menu = None;
            return;
        }
        let sign = if menu.up { -1.0 } else { 1.0 };
        let buttons = [
            (vec2(0.0, 62.0 * sign), Icon::Key, SECONDARY_C, TEXT),
            (vec2(-62.0, 30.0 * sign), Icon::Copy, PRIMARY, ON_PRIMARY),
            (vec2(62.0, 30.0 * sign), Icon::Trash, ERROR, ON_ERROR),
        ];
        let pointer = ctx.input(|i| i.pointer.interact_pos());
        let pressed = ctx.input(|i| i.pointer.any_pressed());
        let name = menu.name.clone();
        let anchor = menu.anchor;
        let mut hit = None;

        egui::Area::new(Id::new("menu_area"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::ZERO)
            .interactable(false)
            .show(ctx, |ui| {
                for (n, (offset, ic, fill, ink)) in buttons.into_iter().enumerate() {
                    let c = anchor + offset;
                    let over = pointer.is_some_and(|p| p.distance(c) <= 24.0);
                    let fill = if over {
                        mix(fill, Color32::WHITE, 0.12)
                    } else {
                        fill
                    };
                    ui.painter().circle_filled(
                        c + vec2(0.0, 2.0),
                        25.0,
                        Color32::BLACK.gamma_multiply(0.35),
                    );
                    ui.painter().circle_filled(c, 24.0, fill);
                    icon(ui.painter(), ic, c, 1.0, ink);
                    if over && pressed {
                        hit = Some(n);
                    }
                }
            });

        match hit {
            Some(0) => actions.push(Action::CopyKey(name)),
            Some(1) => actions.push(Action::CopyCode(name)),
            Some(_) => actions.push(Action::Leave(name)),
            None => {}
        }
        if pressed {
            self.menu = None;
        }
    }
}

struct RowCtx {
    index: usize,
    count: usize,
    swiped: Option<(usize, f32)>,
    dt: f32,
}

fn open_menu(name: String, x: f32, slot: Rect, ctx: &egui::Context) -> Menu {
    let screen = ctx.content_rect();
    let x = x.clamp(screen.left() + 90.0, screen.right() - 90.0);
    let up = slot.top() > 110.0;
    let y = if up { slot.top() } else { slot.bottom() };
    Menu {
        name,
        anchor: pos2(x, y),
        up,
    }
}

fn column_left(width: f32) -> f32 {
    ((width - COLUMN) / 2.0).max(16.0)
}

fn step_toward(value: f32, target: f32, amount: f32) -> f32 {
    if value < target {
        (value + amount).min(target)
    } else {
        (value - amount).max(target)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t)
}

// ends are round, the middle is tight; rows next to a swiped one open their facing corners
fn corners(rc: &RowCtx) -> CornerRadius {
    let mut top = if rc.index == 0 { R_END } else { R_MID };
    let mut bottom = if rc.index + 1 == rc.count {
        R_END
    } else {
        R_MID
    };
    if let Some((s, p)) = rc.swiped {
        if rc.index + 1 == s {
            bottom = lerp(bottom, R_NEAR, p);
        }
        if rc.index == s + 1 {
            top = lerp(top, R_NEAR, p);
        }
    }
    CornerRadius {
        nw: top as u8,
        ne: top as u8,
        sw: bottom as u8,
        se: bottom as u8,
    }
}

fn field(ui: &mut Ui, label: &str, text: &mut String, mono: bool) -> egui::Response {
    ui.label(egui::RichText::new(label).size(12.0).color(TEXT_2));
    ui.add_space(2.0);
    let font = if mono {
        FontId::monospace(16.0)
    } else {
        FontId::proportional(16.0)
    };
    let resp = ui.add(
        TextEdit::singleline(text)
            .font(font)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 8)),
    );
    ui.add_space(8.0);
    resp
}

fn paint_item(p: &Painter, rect: Rect, item: &Item) {
    p.text(
        pos2(rect.left() + 16.0, rect.center().y),
        Align2::LEFT_CENTER,
        &item.name,
        FontId::proportional(16.0),
        TEXT,
    );

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0);
    let period = item.period as f64 * 1000.0;
    let left = (item.expires as f64 - now).clamp(0.0, period);
    let urgent = left / 1000.0 <= WARN_SECS;
    let accent = if urgent { ERROR } else { PRIMARY };

    let pie = pos2(rect.right() - 16.0 - 11.0, rect.center().y);
    let track = if urgent {
        mix(CONTAINER, ERROR, 0.2)
    } else {
        OUTLINE_V
    };
    p.circle_filled(pie, 11.0, track);
    pie_slice(p, pie, 11.0, (left / period) as f32, accent);

    let (code, color) = if item.valid {
        (group(&item.code), accent)
    } else {
        ("invalid".to_owned(), ERROR)
    };
    p.text(
        pos2(pie.x - 11.0 - 14.0, rect.center().y),
        Align2::RIGHT_CENTER,
        code,
        FontId::monospace(22.0),
        color,
    );
}

fn group(code: &str) -> String {
    let (a, b) = code.split_at(code.len() / 2);
    format!("{a} {b}")
}

fn pie_slice(p: &Painter, c: Pos2, r: f32, fraction: f32, color: Color32) {
    if fraction <= 0.0 {
        return;
    }
    let steps = ((fraction * 48.0).ceil() as usize).max(2);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, color);
    for n in 0..=steps {
        let angle = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::TAU * fraction * n as f32 / steps as f32;
        mesh.colored_vertex(c + vec2(angle.cos(), angle.sin()) * r, color);
    }
    for n in 1..=steps as u32 {
        mesh.add_triangle(0, n, n + 1);
    }
    p.add(Shape::mesh(mesh));
}

fn pill_icon(p: &Painter, rect: Rect, fill: Color32, ink: Color32, ic: Icon) {
    if rect.width() < 2.0 {
        return;
    }
    p.rect_filled(rect, 18.0, fill);
    if rect.width() >= 28.0 {
        icon(p, ic, rect.center(), 1.0, ink);
    }
}

fn fade(p: &Painter, area: Rect) {
    let h = 40.0;
    let band = |top: Rect, from_top: bool| {
        let (a, b) = if from_top {
            (SURFACE, Color32::TRANSPARENT)
        } else {
            (Color32::TRANSPARENT, SURFACE)
        };
        let mut mesh = Mesh::default();
        mesh.colored_vertex(top.left_top(), a);
        mesh.colored_vertex(top.right_top(), a);
        mesh.colored_vertex(top.right_bottom(), b);
        mesh.colored_vertex(top.left_bottom(), b);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    };
    band(Rect::from_min_size(area.min, vec2(area.width(), h)), true);
    band(
        Rect::from_min_size(pos2(area.left(), area.bottom() - h), vec2(area.width(), h)),
        false,
    );
}

#[derive(Clone, Copy)]
enum Icon {
    Copy,
    Trash,
    Key,
    Plus,
    Close,
}

// 24-unit icons drawn as strokes, centered on `c` and scaled by `k`
fn icon(p: &Painter, ic: Icon, c: Pos2, k: f32, color: Color32) {
    let s = Stroke::new(2.0_f32, color);
    let at = |x: f32, y: f32| c + vec2(x, y) * k;
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(pts.iter().map(|&(x, y)| at(x, y)).collect(), s));
    };
    match ic {
        Icon::Copy => {
            let front = Rect::from_min_max(at(-2.0, -2.0), at(8.0, 8.0));
            p.rect_stroke(front, 2.0 * k, s, StrokeKind::Middle);
            line(&[
                (2.0, -2.0),
                (2.0, -8.0),
                (-8.0, -8.0),
                (-8.0, 2.0),
                (-2.0, 2.0),
            ]);
        }
        Icon::Trash => {
            line(&[(-8.0, -5.0), (8.0, -5.0)]);
            line(&[(-3.0, -5.0), (-3.0, -8.0), (3.0, -8.0), (3.0, -5.0)]);
            line(&[(-6.0, -5.0), (-5.0, 8.0), (5.0, 8.0), (6.0, -5.0)]);
            line(&[(-2.0, 0.0), (-2.0, 5.0)]);
            line(&[(2.0, 0.0), (2.0, 5.0)]);
        }
        Icon::Key => {
            p.circle_stroke(at(3.0, -3.0), 5.0 * k, s);
            line(&[(-1.0, 1.0), (-8.0, 8.0)]);
            line(&[(-5.0, 5.0), (-3.0, 7.0)]);
        }
        Icon::Plus => {
            line(&[(-7.0, 0.0), (7.0, 0.0)]);
            line(&[(0.0, -7.0), (0.0, 7.0)]);
        }
        Icon::Close => {
            line(&[(-6.0, -6.0), (6.0, 6.0)]);
            line(&[(6.0, -6.0), (-6.0, 6.0)]);
        }
    }
}
