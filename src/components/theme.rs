use gpui::{FontWeight, Pixels, Rgba, px, rgb};

pub const FONT: &[u8] = include_bytes!("font/Nunito-VariableFont_wght.ttf");
pub const FONT_FAMILY: &str = "Nunito";
// key names use the light cut of the variable font, codes use the bold cut
pub const KEY_WEIGHT: FontWeight = FontWeight::LIGHT;
pub const CODE_WEIGHT: FontWeight = FontWeight::BOLD;

pub const SURFACE: u32 = 0x101418;
pub const CONTAINER: u32 = 0x1d2024;
pub const HIGH: u32 = 0x272a2f;
pub const HIGHEST: u32 = 0x32353a;
pub const TEXT: u32 = 0xe0e2e8;
pub const TEXT_2: u32 = 0xc3c7cf;
pub const OUTLINE_V: u32 = 0x43474e;
pub const PRIMARY: u32 = 0x9fcaff;
pub const ON_PRIMARY: u32 = 0x003258;
pub const PRIMARY_C: u32 = 0x00497d;
pub const ON_PRIMARY_C: u32 = 0xd1e4ff;
pub const ERROR: u32 = 0xffb4ab;
pub const ON_ERROR: u32 = 0x690005;
pub const INVERSE: u32 = 0xe0e2e8;
pub const ON_INVERSE: u32 = 0x2e3135;
pub const INVERSE_PRIMARY: u32 = 0x0061a4;

// every size below is in design pixels
// `u` turns one into real pixels
pub const ROW_H: f32 = 80.0;
pub const GAP: f32 = 3.0;
pub const COLUMN: f32 = 900.0;
pub const PAD: f32 = 12.0;
pub const FADE: f32 = 20.0;
pub const SPACER_TOP: f32 = 28.0;
pub const SPACER_BOTTOM: f32 = 120.0;
pub const HEADER_H: f32 = 72.0;
pub const R_END: f32 = 28.0;
pub const R_MID: f32 = 6.0;
pub const WARN_SECS: f64 = 5.0;
pub const CODE_SIZE: f32 = 36.0;
pub const FLASH: f32 = 0.45;
pub const MORPH: f32 = 0.34;
pub const CARD_H: f32 = 210.0;
pub const FAB: f32 = 64.0;
pub const FAB_MARGIN: f32 = 20.0;
pub const PROMPT_W: f32 = 360.0;
pub const PROMPT_H: f32 = 332.0;
pub const RISE: f32 = 0.22;

pub fn u(s: f32, v: f32) -> Pixels {
    px(v * s)
}

pub fn color(hex: u32) -> Rgba {
    rgb(hex)
}

// a color with its opacity scaled by `a` (alpha)
pub fn tint(hex: u32, a: f32) -> Rgba {
    let c = rgb(hex);
    Rgba { a: c.a * a, ..c }
}

pub fn mix(a: u32, b: u32, t: f32) -> Rgba {
    let (a, b) = (rgb(a), rgb(b));
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn step_toward(value: f32, target: f32, amount: f32) -> f32 {
    if value < target {
        (value + amount).min(target)
    } else {
        (value - amount).max(target)
    }
}

// fast start and soft landing
// similar to M3's emphasized easing
pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(4)
}

// ends are round so the middle is tight
pub fn radii(index: usize, count: usize) -> (f32, f32) {
    let top = if index == 0 { R_END } else { R_MID };
    let bottom = if index + 1 == count { R_END } else { R_MID };
    (top, bottom)
}
