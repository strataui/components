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

mod color_math;
mod parts;

use std::rc::Rc;

use strata_dom::{create_dropdown_portal, use_persistent_signal, AnchorPlacement, Signal, View};
use strata_macro::{component, rsx};

pub use color_math::{
    format_hex_color, hsva_to_rgba, parse_hex_color, rgba_to_hsva, ColorPickerMode,
    ColorPickerSize, HsvaColor, RgbaColor, DEFAULT_COLOR_PRESETS,
};

use color_math::sync_external_hex;
use parts::{build_label, build_panel, build_popover_trigger, PickerState};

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
    let state = PickerState {
        picker_id,
        label,
        include_alpha,
        display_input,
        is_disabled,
        sv_w,
        sv_h,
        track_h,
        hsva_sig,
        drag_sv,
        drag_hue,
        drag_alpha,
        value,
        on_change,
        rgba,
        hex_str: hex_str.clone(),
        pure_hue: hsva.pure_hue_hex(),
        sv_left_pct: (hsva.s.clamp(0.0, 1.0) * 100.0).clamp(0.0, 100.0),
        sv_top_pct: ((1.0 - hsva.v.clamp(0.0, 1.0)) * 100.0).clamp(0.0, 100.0),
        hue_pct: ((hsva.h.rem_euclid(360.0) / 360.0) * 100.0).clamp(0.0, 100.0),
        alpha_pct: (hsva.a.clamp(0.0, 1.0) * 100.0).clamp(0.0, 100.0),
    };

    let preset_list: Vec<String> = presets.unwrap_or_else(|| {
        DEFAULT_COLOR_PRESETS
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    });

    match picker_mode {
        ColorPickerMode::Inline => {
            let panel = build_panel(&state, &preset_list);
            rsx! {
                <div
                    id={picker_id}
                    data-color-picker="inline"
                    data-color-value={hex_str}
                    class={format!("flex flex-col gap-1.5 {custom_cls}")}
                >
                    {build_label(label)}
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
                    build_panel(&state, &preset_list),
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
                    {build_label(label)}
                    {build_popover_trigger(trigger_id, is_open, is_disabled, rgba, hex_str, toggle_open)}
                    {if let Some(p) = portal { p } else { rsx! { <></> } }}
                </div>
            }
        }
    }
}
