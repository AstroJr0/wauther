use gpui::{PathBuilder, Pixels, Point, Rgba, Window, canvas, div, point, prelude::*};

use super::theme::{self as t, u};

// Material Symbols Rounded codepoints
#[derive(Clone, Copy)]
pub enum Icon {
    Trash,
    Plus,
    Close,
    Eye,
    EyeOff,
}

impl Icon {
    fn glyph(self) -> char {
        match self {
            Icon::Trash => '\u{e872}',
            Icon::Plus => '\u{e145}',
            Icon::Close => '\u{e5cd}',
            Icon::Eye => '\u{e8f4}',
            Icon::EyeOff => '\u{e8f5}',
        }
    }
}

// a glyph centered in a square of 'size' design pixels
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

// a filled polygon from points in a 24x24 viewbox
fn poly(window: &mut Window, origin: Point<Pixels>, size: Pixels, pts: &[(f32, f32)], color: Rgba) {
    let at = |(x, y): (f32, f32)| point(origin.x + size * (x / 24.0), origin.y + size * (y / 24.0));
    let mut path = PathBuilder::fill();
    path.move_to(at(pts[0]));
    for p in &pts[1..] {
        path.line_to(at(*p));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

// points along an arc and angles in radians
fn arc(c: (f32, f32), r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    (0..=16)
        .map(|n| {
            let a = from + (to - from) * n as f32 / 16.0;
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

// a padlock drawn from paths since the bundled icon font is a small subset without one
pub fn lock(s: f32, size: f32, open: bool, color: Rgba) -> impl gpui::IntoElement {
    use std::f32::consts::{PI, TAU};
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let (o, w) = (bounds.origin, bounds.size.width);

            // body -> a rounded rectangle
            let (x0, y0, x1, y1, r) = (4.0, 10.0, 20.0, 21.0, 2.5);
            let mut body = arc((x1 - r, y0 + r), r, -PI / 2.0, 0.0);
            body.extend(arc((x1 - r, y1 - r), r, 0.0, PI / 2.0));
            body.extend(arc((x0 + r, y1 - r), r, PI / 2.0, PI));
            body.extend(arc((x0 + r, y0 + r), r, PI, 1.5 * PI));
            poly(window, o, w, &body, color);

            // shackle -> a half ring. the open one lifts and lets go of the left side
            let cy = if open { 6.5 } else { 10.0 };
            let (outer, inner) = (6.0, 3.6);
            let mut ring = arc((12.0, cy), outer, PI, TAU);
            let mut back = arc((12.0, cy), inner, PI, TAU);
            back.reverse();
            ring.extend(back);
            poly(window, o, w, &ring, color);
            // legz
            let left_end = if open { cy + 1.5 } else { cy + 1.0 };
            poly(
                window,
                o,
                w,
                &[
                    (12.0 - outer, cy),
                    (12.0 - inner, cy),
                    (12.0 - inner, left_end),
                    (12.0 - outer, left_end),
                ],
                color,
            );
            poly(
                window,
                o,
                w,
                &[
                    (12.0 + inner, cy),
                    (12.0 + outer, cy),
                    (12.0 + outer, 10.5),
                    (12.0 + inner, 10.5),
                ],
                color,
            );
        },
    )
    .size(u(s, size))
}
