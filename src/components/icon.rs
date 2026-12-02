use gpui::{PathBuilder, Pixels, Point, Rgba, Window, div, point, prelude::*};

use super::theme::{self as t, u};

// Material Symbols Rounded codepoints
#[derive(Clone, Copy)]
pub enum Icon {
    Trash,
    Plus,
    Close,
    Eye,
    EyeOff,
    Lock,
    LockOpen,
}

impl Icon {
    fn glyph(self) -> char {
        match self {
            Icon::Trash => '\u{e872}',
            Icon::Plus => '\u{e145}',
            Icon::Close => '\u{e5cd}',
            Icon::Eye => '\u{e8f4}',
            Icon::EyeOff => '\u{e8f5}',
            Icon::Lock => '\u{e897}',
            Icon::LockOpen => '\u{e898}',
        }
    }
}

// a glyph centered in a square of `size` design pixels
pub fn icon(kind: Icon, s: f32, size: f32, color: Rgba) -> impl gpui::IntoElement {
    div()
        .size(u(s, size))
        .flex()
        .items_center()
        .justify_center()
        .font_family(t::ICONS_FAMILY)
        .text_size(u(s, size))
        .line_height(u(s, size))
        .text_color(color)
        .child(kind.glyph().to_string())
}

// a filled wedge of a circle. sweep 1.0 is the whole disc, starting at 12 o'clock
pub fn wedge(window: &mut Window, c: Point<Pixels>, r: Pixels, sweep: f32, color: Rgba) {
    if sweep <= 0.0 {
        return;
    }
    let steps = ((sweep * 48.0).ceil() as usize).max(2);
    let mut path = PathBuilder::fill();
    path.move_to(c);
    for n in 0..=steps {
        let a =
            -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * sweep * n as f32 / steps as f32;
        path.line_to(point(c.x + r * a.cos(), c.y + r * a.sin()));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
