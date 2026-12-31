//! Sub-part view builders for [`super::ColorPicker`] (SV canvas, hue bar, alpha bar,
//! hex input, preset swatches, label, and popover trigger).

use std::rc::Rc;

use strata_dom::{Event, Signal, View};
use strata_macro::rsx;

use super::color_math::{commit_color, parse_hex_color, rgba_to_hsva, HsvaColor, RgbaColor};

pub(super) struct PickerState {
    pub(super) picker_id: &'static str,
    pub(super) label: Option<&'static str>,
    pub(super) include_alpha: bool,
    pub(super) display_input: bool,
    pub(super) is_disabled: bool,
    pub(super) sv_w: f32,
    pub(super) sv_h: f32,
    pub(super) track_h: f32,
    pub(super) hsva_sig: Signal<HsvaColor>,
    pub(super) drag_sv: Signal<bool>,
    pub(super) drag_hue: Signal<bool>,
    pub(super) drag_alpha: Signal<bool>,
    pub(super) value: Option<Signal<String>>,
    pub(super) on_change: Option<Rc<dyn Fn(String)>>,
    pub(super) rgba: RgbaColor,
    pub(super) hex_str: String,
    pub(super) pure_hue: String,
    pub(super) sv_left_pct: f32,
    pub(super) sv_top_pct: f32,
    pub(super) hue_pct: f32,
    pub(super) alpha_pct: f32,
}

pub(super) fn build_label(label: Option<&'static str>) -> View {
    if let Some(lbl) = label {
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
    }
}

pub(super) fn build_popover_trigger(
    trigger_id: String,
    is_open: bool,
    is_disabled: bool,
    rgba: RgbaColor,
    hex_str: String,
    toggle_open: Signal<bool>,
) -> View {
    rsx! {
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
    }
}

pub(super) fn build_panel(state: &PickerState, preset_list: &[String]) -> View {
    let picker_id = state.picker_id;
    let is_disabled = state.is_disabled;
    let panel_style = format!(
        "width: {:.0}px; background-color: var(--strata-color-picker-bg, #171717); border: 1px solid var(--strata-color-picker-border, #262626); border-radius: var(--strata-color-picker-radius, 8px); color: var(--strata-color-picker-text, #f5f5f5);",
        state.sv_w + 24.0
    );

    let preset_buttons = build_preset_buttons(state, preset_list);

    rsx! {
        <div
            data-color-picker-panel={picker_id}
            role="group"
            aria-label={state.label.unwrap_or("Color picker")}
            class={format!(
                "flex flex-col gap-2.5 p-3 shadow-lg select-none {}",
                if is_disabled { "opacity-50 pointer-events-none" } else { "" }
            )}
            style={panel_style}
        >
            {build_sv_square(state)}
            {build_hue_bar(state)}
            {if state.include_alpha {
                build_alpha_bar(state)
            } else {
                rsx! { <></> }
            }}
            {if state.display_input {
                build_hex_input(state)
            } else {
                rsx! { <></> }
            }}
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
}

fn build_sv_square(state: &PickerState) -> View {
    let picker_id = state.picker_id;
    let is_disabled = state.is_disabled;
    let sv_w = state.sv_w;
    let sv_h = state.sv_h;
    let include_alpha = state.include_alpha;

    let update_sv = {
        let hsva_sig = state.hsva_sig.clone();
        let value = state.value.clone();
        let on_change = state.on_change.clone();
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
    let drag_sv_d = state.drag_sv.clone();
    let drag_sv_m = state.drag_sv.clone();
    let drag_sv_u = state.drag_sv.clone();

    rsx! {
        <div
            id={format!("{picker_id}-sv")}
            data-color-picker-sv="true"
            class="relative overflow-hidden rounded cursor-crosshair shrink-0"
            style={format!(
                "width: {sv_w:.0}px; height: {sv_h:.0}px; background-color: {}; border: 1px solid var(--strata-color-picker-border, #262626);",
                state.pure_hue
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
                    "left: {:.2}%; top: {:.2}%; margin-left: -7px; margin-top: -7px; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65); background-color: {};",
                    state.sv_left_pct,
                    state.sv_top_pct,
                    state.rgba.to_css_rgba()
                )}
            />
        </div>
    }
}

fn build_hue_bar(state: &PickerState) -> View {
    let picker_id = state.picker_id;
    let is_disabled = state.is_disabled;
    let sv_w = state.sv_w;
    let track_h = state.track_h;
    let include_alpha = state.include_alpha;

    let update_hue = {
        let hsva_sig = state.hsva_sig.clone();
        let value = state.value.clone();
        let on_change = state.on_change.clone();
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
    let drag_hue_d = state.drag_hue.clone();
    let drag_hue_m = state.drag_hue.clone();
    let drag_hue_u = state.drag_hue.clone();

    rsx! {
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
                    "left: {:.2}%; top: -1px; width: {:.0}px; height: {:.0}px; margin-left: -{:.1}px; background-color: {}; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65);",
                    state.hue_pct,
                    track_h + 2.0,
                    track_h + 2.0,
                    (track_h + 2.0) * 0.5,
                    state.pure_hue
                )}
            />
        </div>
    }
}

fn build_alpha_bar(state: &PickerState) -> View {
    let picker_id = state.picker_id;
    let is_disabled = state.is_disabled;
    let sv_w = state.sv_w;
    let track_h = state.track_h;
    let include_alpha = state.include_alpha;
    let rgba = state.rgba;
    let alpha_grad = format!(
        "background: linear-gradient(to right, rgba({}, {}, {}, 0), rgba({}, {}, {}, 1));",
        rgba.r, rgba.g, rgba.b, rgba.r, rgba.g, rgba.b
    );

    let update_alpha = {
        let hsva_sig = state.hsva_sig.clone();
        let value = state.value.clone();
        let on_change = state.on_change.clone();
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
    let drag_alpha_d = state.drag_alpha.clone();
    let drag_alpha_m = state.drag_alpha.clone();
    let drag_alpha_u = state.drag_alpha.clone();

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
            <div class="absolute inset-0 pointer-events-none" style={alpha_grad} />
            <div
                data-color-picker-alpha-thumb="true"
                class="absolute rounded-full pointer-events-none"
                style={format!(
                    "left: {:.2}%; top: -1px; width: {:.0}px; height: {:.0}px; margin-left: -{:.1}px; background-color: {}; border: 2px solid #ffffff; box-shadow: 0 0 0 1px rgba(0,0,0,0.65);",
                    state.alpha_pct,
                    track_h + 2.0,
                    track_h + 2.0,
                    (track_h + 2.0) * 0.5,
                    rgba.to_css_rgba()
                )}
            />
        </div>
    }
}

fn build_hex_input(state: &PickerState) -> View {
    let picker_id = state.picker_id;
    let is_disabled = state.is_disabled;
    let include_alpha = state.include_alpha;
    let input_hsva = state.hsva_sig.clone();
    let input_value = state.value.clone();
    let input_cb = state.on_change.clone();

    rsx! {
        <div class="flex items-center gap-2 w-full">
            <div
                data-color-picker-swatch="true"
                class="w-7 h-7 rounded shrink-0"
                style={format!(
                    "background-color: {}; border: 1px solid var(--strata-color-picker-border, #262626);",
                    state.rgba.to_css_rgba()
                )}
            />
            <input
                id={format!("{picker_id}-hex")}
                type="text"
                aria-label="Hex color value"
                disabled={is_disabled}
                value={state.hex_str.clone()}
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
                        {format!("{:.0}%", state.alpha_pct)}
                    </span>
                }
            } else {
                rsx! { <></> }
            }}
        </div>
    }
}

fn build_preset_buttons(state: &PickerState, preset_list: &[String]) -> Vec<View> {
    let is_disabled = state.is_disabled;
    let include_alpha = state.include_alpha;

    preset_list
        .iter()
        .enumerate()
        .map(|(idx, preset_hex)| {
            let p_hex = preset_hex.clone();
            let p_hsva = state.hsva_sig.clone();
            let p_val = state.value.clone();
            let p_cb = state.on_change.clone();
            let is_active = p_hex.eq_ignore_ascii_case(&state.hex_str);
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
        .collect()
}
