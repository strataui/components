//! Color models, hex parsing/formatting, HSVA/RGBA conversions, and preset constants
//! for [`super::ColorPicker`].

use std::rc::Rc;

use strata_dom::Signal;

/// Default curated preset palette rendered when no custom `presets` list is passed.
pub const DEFAULT_COLOR_PRESETS: &[&str] = &[
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#14b8a6", "#06b6d4", "#3b82f6", "#6366f1",
    "#a855f7", "#ec4899", "#f8fafc", "#18181b",
];

/// Display presentation mode for [`super::ColorPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorPickerMode {
    /// Renders the full 2D SV square, sliders, input, and presets inline.
    #[default]
    Inline,
    /// Renders a compact swatch trigger button that opens the picker in a portal popover.
    Popover,
}

/// Visual size presets controlling the 2D SV square and slider dimensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorPickerSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ColorPickerSize {
    /// Returns `(sv_width, sv_height, slider_height)` in logical pixels.
    #[inline]
    pub const fn dimensions(self) -> (f32, f32, f32) {
        match self {
            Self::Sm => (184.0, 112.0, 12.0),
            Self::Md => (224.0, 140.0, 14.0),
            Self::Lg => (268.0, 168.0, 16.0),
        }
    }
}

/// 8-bit sRGB color paired with normalized alpha in `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl RgbaColor {
    pub const fn new(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(input: &str) -> Option<Self> {
        parse_hex_color(input)
    }

    pub fn to_hex(self, include_alpha: bool) -> String {
        format_hex_color(self, include_alpha)
    }

    pub fn to_css_rgba(self) -> String {
        format!(
            "rgba({}, {}, {}, {:.3})",
            self.r,
            self.g,
            self.b,
            self.a.clamp(0.0, 1.0)
        )
    }

    pub fn to_hsva(self) -> HsvaColor {
        rgba_to_hsva(self)
    }
}

/// Cylindrical HSV + Alpha color representation used internally for smooth 2D SV picking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HsvaColor {
    /// Hue in degrees `[0.0, 360.0)`.
    pub h: f32,
    /// Saturation in `[0.0, 1.0]`.
    pub s: f32,
    /// Value / brightness in `[0.0, 1.0]`.
    pub v: f32,
    /// Alpha opacity in `[0.0, 1.0]`.
    pub a: f32,
}

impl Default for HsvaColor {
    fn default() -> Self {
        Self {
            h: 239.0,
            s: 0.60,
            v: 0.95,
            a: 1.0,
        }
    }
}

impl HsvaColor {
    pub fn to_rgba(self) -> RgbaColor {
        hsva_to_rgba(self)
    }

    /// Returns the pure saturated, full-value hue color as `#rrggbb` for the SV square backdrop.
    pub fn pure_hue_hex(self) -> String {
        hsva_to_rgba(Self {
            h: self.h,
            s: 1.0,
            v: 1.0,
            a: 1.0,
        })
        .to_hex(false)
    }
}

/// Parses a CSS hex color (`#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA`, optional leading `#`).
pub fn parse_hex_color(input: &str) -> Option<RgbaColor> {
    let hex = input.trim().strip_prefix('#').unwrap_or(input.trim());
    let parse_byte = |s: &str| u8::from_str_radix(s, 16).ok();
    let expand_nibble = |n: u8| (n << 4) | n;

    match hex.len() {
        3 => {
            let r = expand_nibble(parse_byte(&hex[0..1])?);
            let g = expand_nibble(parse_byte(&hex[1..2])?);
            let b = expand_nibble(parse_byte(&hex[2..3])?);
            Some(RgbaColor::new(r, g, b, 1.0))
        }
        4 => {
            let r = expand_nibble(parse_byte(&hex[0..1])?);
            let g = expand_nibble(parse_byte(&hex[1..2])?);
            let b = expand_nibble(parse_byte(&hex[2..3])?);
            let a = expand_nibble(parse_byte(&hex[3..4])?) as f32 / 255.0;
            Some(RgbaColor::new(r, g, b, a))
        }
        6 => {
            let r = parse_byte(&hex[0..2])?;
            let g = parse_byte(&hex[2..4])?;
            let b = parse_byte(&hex[4..6])?;
            Some(RgbaColor::new(r, g, b, 1.0))
        }
        8 => {
            let r = parse_byte(&hex[0..2])?;
            let g = parse_byte(&hex[2..4])?;
            let b = parse_byte(&hex[4..6])?;
            let a = parse_byte(&hex[6..8])? as f32 / 255.0;
            Some(RgbaColor::new(r, g, b, a))
        }
        _ => None,
    }
}

/// Formats an [`RgbaColor`] as lowercase `#rrggbb` (or `#rrggbbaa` when `include_alpha` is true).
pub fn format_hex_color(color: RgbaColor, include_alpha: bool) -> String {
    if include_alpha {
        let a_byte = (color.a.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            color.r, color.g, color.b, a_byte
        )
    } else {
        format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
    }
}

/// Converts [`HsvaColor`] to [`RgbaColor`].
pub fn hsva_to_rgba(hsva: HsvaColor) -> RgbaColor {
    let h = hsva.h.rem_euclid(360.0);
    let s = hsva.s.clamp(0.0, 1.0);
    let v = hsva.v.clamp(0.0, 1.0);
    let a = hsva.a.clamp(0.0, 1.0);

    let c = v * s;
    let sector = h / 60.0;
    let x = c * (1.0 - ((sector % 2.0) - 1.0).abs());
    let m = v - c;

    let (r1, g1, b1) = if sector < 1.0 {
        (c, x, 0.0)
    } else if sector < 2.0 {
        (x, c, 0.0)
    } else if sector < 3.0 {
        (0.0, c, x)
    } else if sector < 4.0 {
        (0.0, x, c)
    } else if sector < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    RgbaColor {
        r: ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        g: ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        b: ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        a,
    }
}

/// Converts [`RgbaColor`] to [`HsvaColor`].
pub fn rgba_to_hsva(rgba: RgbaColor) -> HsvaColor {
    let r = rgba.r as f32 / 255.0;
    let g = rgba.g as f32 / 255.0;
    let b = rgba.b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;

    let h = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };

    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    HsvaColor {
        h: h.rem_euclid(360.0),
        s,
        v: max,
        a: rgba.a.clamp(0.0, 1.0),
    }
}

pub(super) fn sync_external_hex(
    external: Option<&Signal<String>>,
    hsva_sig: &Signal<HsvaColor>,
    include_alpha: bool,
) -> HsvaColor {
    let cur = hsva_sig.get();
    if let Some(ext) = external {
        let ext_val = ext.get();
        if let Some(parsed) = parse_hex_color(&ext_val) {
            let cur_hex = format_hex_color(cur.to_rgba(), include_alpha);
            let parsed_hex = format_hex_color(parsed, include_alpha);
            if !cur_hex.eq_ignore_ascii_case(&parsed_hex) {
                let mut next = rgba_to_hsva(parsed);
                // Preserve existing hue for achromatic shades so the Hue thumb never jumps.
                if next.s <= 1e-4 {
                    next.h = cur.h;
                }
                hsva_sig.set(next);
                return next;
            }
        }
    }
    cur
}

pub(super) fn commit_color(
    next: HsvaColor,
    hsva_sig: &Signal<HsvaColor>,
    external: Option<&Signal<String>>,
    on_change: Option<&Rc<dyn Fn(String)>>,
    include_alpha: bool,
) {
    hsva_sig.set(next);
    let hex = format_hex_color(next.to_rgba(), include_alpha);
    if let Some(ext) = external {
        ext.set(hex.clone());
    }
    if let Some(cb) = on_change {
        cb(hex);
    }
}
