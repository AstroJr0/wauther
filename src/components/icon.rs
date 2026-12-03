use std::f32::consts::{PI, TAU};

use gpui::{PathBuilder, Pixels, Point, Rgba, Window, canvas, point, prelude::*};

use super::theme::{self as t, u};

// every icon is drawn with paths where the app ships no icon font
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

// points in a 24 x 24 box
type Pts = Vec<(f32, f32)>;

// one path, each contour its own sub-path. And a contour nested in another cuts a hole
fn fill(window: &mut Window, o: Point<Pixels>, w: Pixels, contours: &[Pts], color: Rgba) {
    let at = |(x, y): (f32, f32)| point(o.x + w * (x / 24.0), o.y + w * (y / 24.0));
    let mut path = PathBuilder::fill();
    for pts in contours {
        if let Some((first, rest)) = pts.split_first() {
            path.move_to(at(*first));
            for p in rest {
                path.line_to(at(*p));
            }
            path.close();
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Pts {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

// a straight stroke of width `w`, as a thin rectangle which mimics the slot
fn bar(a: (f32, f32), b: (f32, f32), w: f32) -> Pts {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt();
    let (nx, ny) = (-dy / len * w / 2.0, dx / len * w / 2.0);
    vec![
        (a.0 + nx, a.1 + ny),
        (b.0 + nx, b.1 + ny),
        (b.0 - nx, b.1 - ny),
        (a.0 - nx, a.1 - ny),
    ]
}

// a quadratic curve from p0 to p1, pulled toward the control point c
fn curve(p0: (f32, f32), c: (f32, f32), p1: (f32, f32), steps: usize) -> Pts {
    (0..=steps)
        .map(|n| {
            let t = n as f32 / steps as f32;
            let m = 1.0 - t;
            (
                m * m * p0.0 + 2.0 * m * t * c.0 + t * t * p1.0,
                m * m * p0.1 + 2.0 * m * t * c.1 + t * t * p1.1,
            )
        })
        .collect()
}

fn circle(c: (f32, f32), r: f32) -> Pts {
    (0..24)
        .map(|n| {
            let a = TAU * n as f32 / 24.0;
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

// angles in radians, `from` -> `to`
fn arc(c: (f32, f32), r: f32, from: f32, to: f32) -> Pts {
    (0..=16)
        .map(|n| {
            let a = from + (to - from) * n as f32 / 16.0;
            (c.0 + r * a.cos(), c.1 + r * a.sin())
        })
        .collect()
}

fn join(mut a: Pts, b: Pts) -> Pts {
    a.extend(b);
    a
}

fn reversed(mut pts: Pts) -> Pts {
    pts.reverse();
    pts
}

// the outline of an eye with a pupil; nonzero and even-odd both leave the ring and pupil filled
fn eye(window: &mut Window, o: Point<Pixels>, w: Pixels, color: Rgba) {
    let outer = join(
        curve((2.0, 12.0), (12.0, -2.0), (22.0, 12.0), 16),
        curve((22.0, 12.0), (12.0, 26.0), (2.0, 12.0), 16),
    );
    let inner = reversed(join(
        curve((4.0, 12.0), (12.0, 2.0), (20.0, 12.0), 16),
        curve((20.0, 12.0), (12.0, 22.0), (4.0, 12.0), 16),
    ));
    fill(
        window,
        o,
        w,
        &[outer, inner, circle((12.0, 12.0), 3.5)],
        color,
    );
}

// a padlock. `open` lifts the shackle thing off the left side
fn lock(window: &mut Window, o: Point<Pixels>, w: Pixels, open: bool, color: Rgba) {
    let cy = if open { 6.5 } else { 10.0 };
    let body = [
        arc((6.5, 12.5), 2.5, PI, 1.5 * PI),
        arc((17.5, 12.5), 2.5, 1.5 * PI, TAU),
        arc((17.5, 18.5), 2.5, 0.0, PI / 2.0),
        arc((6.5, 18.5), 2.5, PI / 2.0, PI),
    ]
    .into_iter()
    .fold(Vec::new(), join);
    fill(window, o, w, &[body], color);

    let shackle = join(
        arc((12.0, cy), 6.0, PI, TAU),
        reversed(arc((12.0, cy), 3.6, PI, TAU)),
    );
    fill(window, o, w, &[shackle], color);

    let left_end = if open { 8.5 } else { 11.0 };
    fill(window, o, w, &[rect(6.0, cy, 8.4, left_end)], color);
    fill(window, o, w, &[rect(15.6, cy, 18.0, 11.0)], color);
}

// a glyph centered in a square of `size` design pixels
pub fn icon(kind: Icon, s: f32, size: f32, color: Rgba) -> impl gpui::IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let (o, w) = (bounds.origin, bounds.size.width);
            match kind {
                Icon::Plus => {
                    fill(window, o, w, &[rect(4.0, 11.0, 20.0, 13.0)], color);
                    fill(window, o, w, &[rect(11.0, 4.0, 13.0, 20.0)], color);
                }
                Icon::Close => {
                    fill(window, o, w, &[bar((6.0, 6.0), (18.0, 18.0), 2.4)], color);
                    fill(window, o, w, &[bar((18.0, 6.0), (6.0, 18.0), 2.4)], color);
                }
                Icon::Trash => {
                    fill(window, o, w, &[rect(9.0, 3.0, 15.0, 5.0)], color);
                    fill(window, o, w, &[rect(4.0, 5.5, 20.0, 7.5)], color);
                    fill(window, o, w, &[rect(6.0, 9.0, 18.0, 21.0)], color);
                }
                Icon::Eye => eye(window, o, w, color),
                Icon::EyeOff => {
                    eye(window, o, w, color);
                    fill(window, o, w, &[bar((3.0, 4.0), (21.0, 20.0), 2.2)], color);
                }
                Icon::Lock => lock(window, o, w, false, color),
                Icon::LockOpen => lock(window, o, w, true, color),
            }
        },
    )
    .size(u(s, size))
}

// a filled wedge of a circle. sweep 1.0 is the whole disc starting at 12 o'clock
pub fn wedge(window: &mut Window, c: Point<Pixels>, r: Pixels, sweep: f32, color: Rgba) {
    if sweep <= 0.0 {
        return;
    }
    let steps = ((sweep * 48.0).ceil() as usize).max(2);
    let mut path = PathBuilder::fill();
    path.move_to(c);
    for n in 0..=steps {
        let a = -PI / 2.0 + TAU * sweep * n as f32 / steps as f32;
        path.line_to(point(c.x + r * a.cos(), c.y + r * a.sin()));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}
