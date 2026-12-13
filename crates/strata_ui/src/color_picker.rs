//! First-class, CSS-token-customizable 2D SV / Hue / Alpha Color Picker for Strata UI.
//!
//! Supports both inline panels and dropdown popover triggers, controlled `Signal<String>`
//! bindings, change callbacks, preset swatches, live hex editing (`#RGB`, `#RGBA`, `#RRGGBB`,
//! `#RRGGBBAA`), and full CSS custom-property theming:
//!
//! - `--strata-color-picker-bg` (panel background, default `#171717`)
//! - `--strata-color-picker-surface` (input & trigger background, default `#0a0a0a`)
//! - `--strata-color-picker-border` (border color, default `#262626`)
//! - `--strata-color-picker-text` (primary text, default `#f5f5f5`)
//! - `--strata-color-picker-muted` (labels & secondary text, default `#a3a3a3`)
//! - `--strata-color-picker-accent` (focus & active highlight, default `#6366f1`)
//! - `--strata-color-picker-radius` (panel corner radius, default `8px`)

#![allow(non_snake_case)]

use std::rc::Rc;

use strata_dom::{
    create_dropdown_portal, use_persistent_signal, AnchorPlacement, Event, Signal, View,
};
use strata_macro::{component, rsx};

/// Default curated preset palette rendered when no custom `presets` list is passed.
pub const DEFAULT_COLOR_PRESETS: &[&str] = &[
    "#ef4444", "#f97316", "#eab308", "#22c55e", "#14b8a6", "#06b6d4", "#3b82f6", "#6366f1",
    "#a855f7", "#ec4899", "#f8fafc", "#18181b",
];

/// Display presentation mode for [`ColorPicker`].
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

fn sync_external_hex(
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

fn commit_color(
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

/// Interactive 2D Saturation/Value + Hue + optional Alpha color picker with hex input,
/// preset swatches, inline or popover modes, and `--strata-color-picker-*` CSS token theming.
#[component]
pub fn ColorPicker(
    id: Option<&'static str>,
    label: Option<&'static str>,
    value: Option<Signal<String>>,
    default_value: Option<&'static str>,
    on_change: Option<Rc<dyn Fn(String)>>,
    show_alpha: Option<bool>,
    show_input: Option<bool>,
    presets: Option<Vec<String>>,
    mode: Option<ColorPickerMode>,
    size: Option<ColorPickerSize>,
    disabled: Option<bool>,
    class: Option<&'static str>,
) -> View {
    let picker_id = id.unwrap_or("strata-color-picker");
    let include_alpha = show_alpha.unwrap_or(false);
    let display_input = show_input.unwrap_or(true);
    let picker_mode = mode.unwrap_or_default();
    let picker_size = size.unwrap_or_default();
    let is_disabled = disabled.unwrap_or(false);
    let custom_cls = class.unwrap_or("");
    let (sv_w, sv_h, track_h) = picker_size.dimensions();

    let initial_hex = value
        .as_ref()
        .map(|s| s.get())
        .or_else(|| default_value.map(str::to_string))
        .unwrap_or_else(|| "#6366f1".to_string());
    let initial_hsva = parse_hex_color(&initial_hex)
        .map(rgba_to_hsva)
        .unwrap_or_default();

    let hsva_sig = use_persistent_signal(&format!("{picker_id}::hsva"), || initial_hsva);
    let drag_sv = use_persistent_signal(&format!("{picker_id}::drag_sv"), || false);
    let drag_hue = use_persistent_signal(&format!("{picker_id}::drag_hue"), || false);
    let drag_alpha = use_persistent_signal(&format!("{picker_id}::drag_alpha"), || false);
    let popover_open = use_persistent_signal(&format!("{picker_id}::open"), || false);

    let hsva = sync_external_hex(value.as_ref(), &hsva_sig, include_alpha);
    let rgba = hsva.to_rgba();
    let hex_str = format_hex_color(rgba, include_alpha);
    let pure_hue = hsva.pure_hue_hex();
    let sv_left_pct = (hsva.s.clamp(0.0, 1.0) * 100.0).clamp(0.0, 100.0);
    let sv_top_pct = ((1.0 - hsva.v.clamp(0.0, 1.0)) * 100.0).clamp(0.0, 100.0);
    let hue_pct = ((hsva.h.rem_euclid(360.0) / 360.0) * 100.0).clamp(0.0, 100.0);
    let alpha_pct = (hsva.a.clamp(0.0, 1.0) * 100.0).clamp(0.0, 100.0);

    let preset_list: Vec<String> = presets.unwrap_or_else(|| {
        DEFAULT_COLOR_PRESETS
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    });

    // Helper closures for SV, Hue, and Alpha interactions.
    let update_sv = {
        let hsva_sig = hsva_sig.clone();
        let value = value.clone();
        let on_change = on_change.clone();
        move |e: &Event| {
            let s = (e.offset_x as f32 / sv_w).clamp(0.0, 1.0);
            let v = (1.0 - (e.offset_y as f32 / sv_h)).clamp(0.0, 1.0);
            let mut next = hsva_sig.get();
            next.s = s;
            next.v = v;
            commit_color(
                next,
                &hsva_sig,
                value.as_ref(),
                on_change.as_ref(),
                include_alpha,
            );
        }
    };
    let update_sv_down = update_sv.clone();
    let update_sv_move = update_sv;

    let update_hue = {
        let hsva_sig = hsva_sig.clone();
        let value = value.clone();
        let on_change = on_change.clone();
        move |e: &Event| {
            let t = (e.offset_x as f32 / sv_w).clamp(0.0, 1.0);
            let mut next = hsva_sig.get();
            next.h = (t * 360.0).min(359.99);
            commit_color(
                next,
                &hsva_sig,
                value.as_ref(),
                on_change.as_ref(),
                include_alpha,
            );
        }
    };
    let update_hue_down = update_hue.clone();
    let update_hue_move = update_hue;

    let update_alpha = {
        let hsva_sig = hsva_sig.clone();
        let value = value.clone();
        let on_change = on_change.clone();
        move |e: &Event| {
            let t = (e.offset_x as f32 / sv_w).clamp(0.0, 1.0);
            let mut next = hsva_sig.get();
            next.a = t;
            commit_color(
                next,
                &hsva_sig,
                value.as_ref(),
                on_change.as_ref(),
                include_alpha,
            );
        }
    };
    let update_alpha_down = update_alpha.clone();
    let update_alpha_move = update_alpha;

    let panel_style = format!(
        "width: {:.0}px; background-color: var(--strata-color-picker-bg, #171717); border: 1px solid var(--strata-color-picker-border, #262626); border-radius: var(--strata-color-picker-radius, 8px); color: var(--strata-color-picker-text, #f5f5f5);",
        sv_w + 24.0
    );

    let alpha_grad = format!(
        "background: linear-gradient(to right, rgba({}, {}, {}, 0), rgba({}, {}, {}, 1));",
        rgba.r, rgba.g, rgba.b, rgba.r, rgba.g, rgba.b
    );

    let build_panel = || {
        let drag_sv_d = drag_sv.clone();
        let drag_sv_m = drag_sv.clone();
        let drag_sv_u = drag_sv.clone();
        let drag_hue_d = drag_hue.clone();
        let drag_hue_m = drag_hue.clone();
        let drag_hue_u = drag_hue.clone();
        let drag_alpha_d = drag_alpha.clone();
        let drag_alpha_m = drag_alpha.clone();
        let drag_alpha_u = drag_alpha.clone();

        let input_hsva = hsva_sig.clone();
        let input_value = value.clone();
        let input_cb = on_change.clone();

        let preset_buttons: Vec<View> = preset_list
            .iter()
            .enumerate()
            .map(|(idx, preset_hex)| {
                let p_hex = preset_hex.clone();
                let p_hsva = hsva_sig.clone();
                let p_val = value.clone();
                let p_cb = on_change.clone();
                let is_active = p_hex.eq_ignore_ascii_case(&hex_str);
                let ring_style = if is_active {
                    "box-shadow: 0 0 0 2px var(--strata-color-picker-accent, #6366f1);"
                } else {
                    ""
                };
                rsx! {
                    <button
                        type="button"
                        aria-label={format!("Select color {p_hex}")}
                        title={p_hex.clone()}
                        data-color-preset={p_hex.clone()}
                        data-preset-index={idx.to_string()}
                        disabled={is_disabled}
                        class="w-5 h-5 rounded border cursor-pointer shrink-0 transition-transform"
                        style={format!(
                            "background-color: {p_hex}; border-color: var(--strata-color-picker-border, #262626); {ring_style}"
                        )}
                        onclick={move |e: Event| {
                            e.stop_propagation();
                            if is_disabled {
                                return;
                            }
                            if let Some(parsed) = parse_hex_color(&p_hex) {
                                let mut next = rgba_to_hsva(parsed);
                                if !include_alpha {
                                    next.a = 1.0;
                                }
                                commit_color(
                                    next,
                                    &p_hsva,
                                    p_val.as_ref(),
                                    p_cb.as_ref(),
                                    include_alpha,
                                );
                            }
                        }}
                    />
                }
            })
            .collect();

        rsx! {
            <div
                data-color-picker-panel={picker_id}
                role="group"
                aria-label={label.unwrap_or("Color picker")}
                class={format!(
                    "flex flex-col gap-2.5 p-3 shadow-lg select-none {}",
                    if is_disabled { "opacity-50 pointer-events-none" } else { "" }
                )}
                style={panel_style.clone()}
            >
                // 2D Saturation / Value square
                <div
                    id={format!("{picker_id}-sv")}
                    data-color-picker-sv="true"
                    class="relative overflow-hidden rounded cursor-crosshair shrink-0"
                    style={format!(
                        "width: {sv_w:.0}px; height: {sv_h:.0}px; background-color: {pure_hue}; border: 1px solid var(--strata-color-picker-border, #262626);"
                    )}
                    onpointerdown={move |e: Event| {
                        if is_disabled {
                            return;
                        }
                        e.stop_propagation();
                        e.prevent_default();
                        e.set_pointer_capture(e.pointer_id);
                        drag_sv_d.set(true);
                        update_sv_down(&e);
                    }}
                    onpointermove={move |e: Event| {
                        if is_disabled || !drag_sv_m.get() {
                            return;
                        }
                        e.stop_propagation();
                        update_sv_move(&e);
                    }}
                    onpointerup={move |e: Event| {
                        if drag_sv_u.get() {
                            e.stop_propagation();
                            e.release_pointer_capture(e.pointer_id);
                            drag_sv_u.set(false);
                        }
                    }}
                >
                    <div
                        class="absolute inset-0 pointer-events-none"
                        style="background: linear-gradient(to right, #ffffff, rgba(255, 255, 255, 0));"
                    />
                    <div
                        class="absolute inset-0 pointer-events-none"
                        style="background: linear-gradient(to bottom, rgba(0, 0, 0, 0), #000000);"
                    />
                    <div
                        data-color-picker-sv-thumb="true"
                        class="absolute w-3.5 h-3.5 rounded-full pointer-events-none"
                        style={format!(
                            "left: {sv_left_pct:.2}%; top: {sv_top_pct:.2}%; margin-left: -7px; margin-top: -7px; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65); background-color: {};",
                            rgba.to_css_rgba()
                        )}
                    />
                </div>

                // Hue spectrum bar
                <div
                    id={format!("{picker_id}-hue")}
                    data-color-picker-hue="true"
                    class="relative rounded-full cursor-ew-resize shrink-0"
                    style={format!(
                        "width: {sv_w:.0}px; height: {track_h:.0}px; background: linear-gradient(to right, #ff0000 0%, #ffff00 17%, #00ff00 33%, #00ffff 50%, #0000ff 67%, #ff00ff 83%, #ff0000 100%); border: 1px solid var(--strata-color-picker-border, #262626);"
                    )}
                    onpointerdown={move |e: Event| {
                        if is_disabled {
                            return;
                        }
                        e.stop_propagation();
                        e.prevent_default();
                        e.set_pointer_capture(e.pointer_id);
                        drag_hue_d.set(true);
                        update_hue_down(&e);
                    }}
                    onpointermove={move |e: Event| {
                        if is_disabled || !drag_hue_m.get() {
                            return;
                        }
                        e.stop_propagation();
                        update_hue_move(&e);
                    }}
                    onpointerup={move |e: Event| {
                        if drag_hue_u.get() {
                            e.stop_propagation();
                            e.release_pointer_capture(e.pointer_id);
                            drag_hue_u.set(false);
                        }
                    }}
                >
                    <div
                        data-color-picker-hue-thumb="true"
                        class="absolute rounded-full pointer-events-none"
                        style={format!(
                            "left: {hue_pct:.2}%; top: -1px; width: {:.0}px; height: {:.0}px; margin-left: -{:.1}px; background-color: {pure_hue}; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65);",
                            track_h + 2.0,
                            track_h + 2.0,
                            (track_h + 2.0) * 0.5
                        )}
                    />
                </div>

                // Optional Alpha opacity bar
                {if include_alpha {
                    rsx! {
                        <div
                            id={format!("{picker_id}-alpha")}
                            data-color-picker-alpha="true"
                            class="relative rounded-full cursor-ew-resize shrink-0 overflow-hidden"
                            style={format!(
                                "width: {sv_w:.0}px; height: {track_h:.0}px; background-color: #404040; border: 1px solid var(--strata-color-picker-border, #262626);"
                            )}
                            onpointerdown={move |e: Event| {
                                if is_disabled {
                                    return;
                                }
                                e.stop_propagation();
                                e.prevent_default();
                                e.set_pointer_capture(e.pointer_id);
                                drag_alpha_d.set(true);
                                update_alpha_down(&e);
                            }}
                            onpointermove={move |e: Event| {
                                if is_disabled || !drag_alpha_m.get() {
                                    return;
                                }
                                e.stop_propagation();
                                update_alpha_move(&e);
                            }}
                            onpointerup={move |e: Event| {
                                if drag_alpha_u.get() {
                                    e.stop_propagation();
                                    e.release_pointer_capture(e.pointer_id);
                                    drag_alpha_u.set(false);
                                }
                            }}
                        >
                            <div class="absolute inset-0 pointer-events-none" style={alpha_grad.clone()} />
                            <div
                                data-color-picker-alpha-thumb="true"
                                class="absolute rounded-full pointer-events-none"
                                style={format!(
                                    "left: {alpha_pct:.2}%; top: -1px; width: {:.0}px; height: {:.0}px; margin-left: -{:.1}px; background-color: {}; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65);",
                                    track_h + 2.0,
                                    track_h + 2.0,
                                    (track_h + 2.0) * 0.5,
                                    rgba.to_css_rgba()
                                )}
                            />
                        </div>
                    }
                } else {
                    rsx! { <></> }
                }}

                // Swatch preview + Hex input field
                {if display_input {
                    rsx! {
                        <div class="flex items-center gap-2 w-full">
                            <div
                                data-color-picker-swatch="true"
                                class="w-7 h-7 rounded shrink-0"
                                style={format!(
                                    "background-color: {}; border: 1px solid var(--strata-color-picker-border, #262626);",
                                    rgba.to_css_rgba()
                                )}
                            />
                            <input
                                id={format!("{picker_id}-hex")}
                                type="text"
                                aria-label="Hex color value"
                                disabled={is_disabled}
                                value={hex_str.clone()}
                                class="flex-1 min-w-0 h-7 px-2 rounded font-mono text-xs focus:outline-none"
                                style="background-color: var(--strata-color-picker-surface, #0a0a0a); border: 1px solid var(--strata-color-picker-border, #262626); color: var(--strata-color-picker-text, #f5f5f5);"
                                oninput={move |raw: String| {
                                    if is_disabled {
                                        return;
                                    }
                                    if let Some(parsed) = parse_hex_color(&raw) {
                                        let mut next = rgba_to_hsva(parsed);
                                        if !include_alpha {
                                            next.a = 1.0;
                                        }
                                        commit_color(
                                            next,
                                            &input_hsva,
                                            input_value.as_ref(),
                                            input_cb.as_ref(),
                                            include_alpha,
                                        );
                                    }
                                }}
                            />
                            {if include_alpha {
                                rsx! {
                                    <span
                                        class="font-mono text-[11px] shrink-0"
                                        style="color: var(--strata-color-picker-muted, #a3a3a3);"
                                    >
                                        {format!("{:.0}%", alpha_pct)}
                                    </span>
                                }
                            } else {
                                rsx! { <></> }
                            }}
                        </div>
                    }
                } else {
                    rsx! { <></> }
                }}

                // Preset swatches grid
                {if !preset_buttons.is_empty() {
                    rsx! {
                        <div
                            data-color-picker-presets="true"
                            class="flex flex-wrap gap-1.5 pt-1"
                            style="border-top: 1px solid var(--strata-color-picker-border, #262626);"
                        >
                            {preset_buttons}
                        </div>
                    }
                } else {
                    rsx! { <></> }
                }}
            </div>
        }
    };

    match picker_mode {
        ColorPickerMode::Inline => {
            let panel = build_panel();
            rsx! {
                <div
                    id={picker_id}
                    data-color-picker="inline"
                    data-color-value={hex_str}
                    class={format!("flex flex-col gap-1.5 {custom_cls}")}
                >
                    {if let Some(lbl) = label {
                        rsx! {
                            <label
                                class="text-xs font-mono uppercase tracking-wider select-none"
                                style="color: var(--strata-color-picker-muted, #a3a3a3);"
                            >
                                {lbl}
                            </label>
                        }
                    } else {
                        rsx! { <></> }
                    }}
                    {panel}
                </div>
            }
        }
        ColorPickerMode::Popover => {
            let trigger_id = format!("{picker_id}-trigger");
            let is_open = popover_open.get();
            let toggle_open = popover_open.clone();
            let dismiss_open = popover_open.clone();
            let portal = if is_open && !is_disabled {
                Some(create_dropdown_portal(
                    &trigger_id,
                    AnchorPlacement::BottomStart,
                    6.0,
                    move |_| dismiss_open.set(false),
                    build_panel(),
                ))
            } else {
                None
            };
            rsx! {
                <div
                    id={picker_id}
                    data-color-picker="popover"
                    data-color-value={hex_str.clone()}
                    class={format!("flex flex-col gap-1.5 {custom_cls}")}
                >
                    {if let Some(lbl) = label {
                        rsx! {
                            <label
                                class="text-xs font-mono uppercase tracking-wider select-none"
                                style="color: var(--strata-color-picker-muted, #a3a3a3);"
                            >
                                {lbl}
                            </label>
                        }
                    } else {
                        rsx! { <></> }
                    }}
                    <button
                        type="button"
                        id={trigger_id}
                        aria-haspopup="dialog"
                        aria-expanded={if is_open { "true" } else { "false" }}
                        disabled={is_disabled}
                        class="flex items-center gap-2 h-9 px-2.5 rounded-lg cursor-pointer select-none"
                        style="background-color: var(--strata-color-picker-surface, #0a0a0a); border: 1px solid var(--strata-color-picker-border, #262626); color: var(--strata-color-picker-text, #f5f5f5);"
                        onclick={move |e: Event| {
                            e.stop_propagation();
                            if !is_disabled {
                                toggle_open.update(|o| *o = !*o);
                            }
                        }}
                    >
                        <div
                            class="w-4 h-4 rounded shrink-0"
                            style={format!(
                                "background-color: {}; border: 1px solid var(--strata-color-picker-border, #262626);",
                                rgba.to_css_rgba()
                            )}
                        />
                        <span class="font-mono text-xs">{hex_str}</span>
                    </button>
                    {if let Some(p) = portal { p } else { rsx! { <></> } }}
                </div>
            }
        }
    }
}
