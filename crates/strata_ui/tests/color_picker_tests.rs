//! Unit and headless runtime interaction tests for `strata_ui::color_picker::ColorPicker`.

use std::cell::RefCell;
use std::rc::Rc;

use strata::runtime::AppRuntime;
use strata_dom::{Signal, View};
use strata_macro::rsx;
use strata_platform::{MouseButton, PlatformEvent};
use strata_ui::color_picker::{
    format_hex_color, hsva_to_rgba, parse_hex_color, rgba_to_hsva, ColorPicker, ColorPickerMode,
    ColorPickerSize, HsvaColor, RgbaColor,
};

#[test]
fn test_hex_and_hsva_roundtrip_math() {
    assert_eq!(
        parse_hex_color("#f0a"),
        Some(RgbaColor::new(255, 0, 170, 1.0))
    );
    assert_eq!(
        parse_hex_color("#f0a8"),
        Some(RgbaColor::new(255, 0, 170, 0x88 as f32 / 255.0))
    );
    assert_eq!(
        parse_hex_color("3b82f6"),
        Some(RgbaColor::new(0x3b, 0x82, 0xf6, 1.0))
    );
    assert_eq!(
        parse_hex_color("#11223380").map(|c| format_hex_color(c, true)),
        Some("#11223380".to_string())
    );
    assert_eq!(parse_hex_color("not-a-color"), None);

    for hex in [
        "#ff0000", "#00ff00", "#0000ff", "#6366f1", "#14b8a6", "#ffffff", "#000000",
    ] {
        let rgb = parse_hex_color(hex).unwrap();
        let hsv = rgba_to_hsva(rgb);
        let back = hsva_to_rgba(hsv);
        assert_eq!(
            format_hex_color(back, false),
            hex,
            "roundtrip failed for {hex}"
        );
    }

    let pure_cyan = HsvaColor {
        h: 180.0,
        s: 1.0,
        v: 1.0,
        a: 1.0,
    };
    assert_eq!(pure_cyan.pure_hue_hex(), "#00ffff");
}

#[test]
fn test_color_picker_inline_sv_hue_alpha_and_preset_interactions() {
    let color_sig = Signal::new("#ff0000".to_string());
    let changes: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));

    let build = {
        let color_sig = color_sig.clone();
        let changes = Rc::clone(&changes);
        move || -> View {
            let cb_changes = Rc::clone(&changes);
            rsx! {
                <div class="w-[320px] h-[420px] p-2">
                    <ColorPicker
                        id="test-inline-picker"
                        label="Accent Color"
                        value={color_sig.clone()}
                        show_alpha={true}
                        size={ColorPickerSize::Md}
                        presets={vec!["#22c55e".to_string(), "#3b82f6".to_string()]}
                        on_change={Rc::new(move |hex: String| {
                            cb_changes.borrow_mut().push(hex);
                        })}
                    />
                </div>
            }
        }
    };

    let mut rt = AppRuntime::new(build(), 320.0, 420.0, 1.0);
    rt.tick_frame();

    // Locate the SV square, Hue bar, Alpha bar, and green preset swatch via layout bounds.
    let find_bounds = |rt: &AppRuntime, id_or_attr: &str, by_id: bool| -> (f32, f32, f32, f32) {
        let mut stack = vec![(&rt.root_blueprint, &rt.layout_root)];
        while let Some((bp, ln)) = stack.pop() {
            if let strata_dom::NodeBlueprint::Element {
                attributes,
                children,
                ..
            } = bp
            {
                let matched = attributes.iter().any(|a| match a {
                    strata_dom::Attribute::Property { key, value } => {
                        if by_id {
                            key == "id" && value == id_or_attr
                        } else {
                            key == "data-color-preset" && value == id_or_attr
                        }
                    }
                    _ => false,
                });
                if matched {
                    let b = ln.geometry.border_box;
                    return (b.x, b.y, b.width, b.height);
                }
                for (c_bp, c_ln) in children.iter().zip(ln.children.iter()) {
                    stack.push((c_bp, c_ln));
                }
            }
        }
        panic!("Could not find element {id_or_attr}");
    };

    // 1. Click near bottom-left of SV square -> dark/desaturated shade (low value, low saturation).
    let (sv_x, sv_y, sv_w, sv_h) = find_bounds(&rt, "test-inline-picker-sv", true);
    assert!((sv_w - 224.0).abs() < 2.0 && (sv_h - 140.0).abs() < 2.0);
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: sv_x + 4.0,
        y: sv_y + sv_h - 4.0,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: sv_x + 4.0,
        y: sv_y + sv_h - 4.0,
    });
    let after_sv = parse_hex_color(&color_sig.get()).expect("valid hex after sv click");
    assert!(
        after_sv.r < 30 && after_sv.g < 30 && after_sv.b < 30,
        "bottom-left SV pick should yield near-black, got {:?}",
        after_sv
    );

    // 2. Drag to top-right of SV square (s~1, v~1) and scrub Hue bar to ~33% (green ~120 deg).
    rt.update_view(build());
    rt.tick_frame();
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: sv_x + sv_w - 1.0,
        y: sv_y + 1.0,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: sv_x + sv_w - 1.0,
        y: sv_y + 1.0,
    });
    rt.update_view(build());
    rt.tick_frame();

    let (hue_x, hue_y, hue_w, hue_h) = find_bounds(&rt, "test-inline-picker-hue", true);
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: hue_x + hue_w * (1.0 / 3.0),
        y: hue_y + hue_h * 0.5,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: hue_x + hue_w * (1.0 / 3.0),
        y: hue_y + hue_h * 0.5,
    });
    let after_hue = parse_hex_color(&color_sig.get()).expect("valid hex after hue click");
    assert!(
        after_hue.g > 200 && after_hue.r < 40 && after_hue.b < 40,
        "1/3 hue pick at full S/V should yield pure green, got {:?}",
        after_hue
    );

    // 3. Click midpoint of Alpha slider -> ~50% alpha (#rrggbb80).
    rt.update_view(build());
    rt.tick_frame();
    let (alpha_x, alpha_y, alpha_w, alpha_h) = find_bounds(&rt, "test-inline-picker-alpha", true);
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: alpha_x + alpha_w * 0.5,
        y: alpha_y + alpha_h * 0.5,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: alpha_x + alpha_w * 0.5,
        y: alpha_y + alpha_h * 0.5,
    });
    let after_alpha = parse_hex_color(&color_sig.get()).expect("valid hex after alpha click");
    assert!(
        (after_alpha.a - 0.5).abs() < 0.05,
        "midpoint alpha click should set alpha ~0.5, got {}",
        after_alpha.a
    );

    // 4. Click preset swatch `#3b82f6` -> updates signal and fires on_change.
    rt.update_view(build());
    rt.tick_frame();
    let (px, py, pw, ph) = find_bounds(&rt, "#3b82f6", false);
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: px + pw * 0.5,
        y: py + ph * 0.5,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: px + pw * 0.5,
        y: py + ph * 0.5,
    });
    assert_eq!(color_sig.get(), "#3b82f6ff");
    assert!(
        changes.borrow().last().map(String::as_str) == Some("#3b82f6ff"),
        "on_change callback must receive selected preset color"
    );
}

#[test]
fn test_color_picker_popover_mode_toggles_portal_panel() {
    let color_sig = Signal::new("#6366f1".to_string());
    let build = {
        let color_sig = color_sig.clone();
        move || -> View {
            rsx! {
                <div class="w-[400px] h-[400px] p-4">
                    <ColorPicker
                        id="test-pop-picker"
                        value={color_sig.clone()}
                        mode={ColorPickerMode::Popover}
                    />
                </div>
            }
        }
    };

    let has_panel = |bp: &strata_dom::NodeBlueprint| -> bool {
        let mut stack = vec![bp];
        while let Some(node) = stack.pop() {
            if let strata_dom::NodeBlueprint::Element {
                attributes,
                children,
                ..
            } = node
            {
                if attributes.iter().any(|a| {
                    matches!(
                        a,
                        strata_dom::Attribute::Property { key, value }
                        if key == "data-color-picker-panel" && value == "test-pop-picker"
                    )
                }) {
                    return true;
                }
                for c in children {
                    stack.push(c);
                }
            }
        }
        false
    };

    let mut rt = AppRuntime::new(build(), 400.0, 400.0, 1.0);
    rt.tick_frame();
    assert!(
        !has_panel(&rt.root_blueprint),
        "popover should start closed"
    );

    // Click the trigger button to open the popover portal.
    rt.step_event(&PlatformEvent::MouseDown {
        button: MouseButton::Left,
        x: 40.0,
        y: 30.0,
    });
    rt.step_event(&PlatformEvent::MouseUp {
        button: MouseButton::Left,
        x: 40.0,
        y: 30.0,
    });
    rt.update_view(build());
    rt.tick_frame();
    assert!(
        has_panel(&rt.root_blueprint),
        "clicking popover trigger must open the color picker panel portal"
    );
}
