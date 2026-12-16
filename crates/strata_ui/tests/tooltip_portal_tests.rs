use std::time::Duration;
use strata::prelude::*;
use strata_dom::{clear_dom_timers, clear_persistent_signals, AnchorPlacement};
use strata_ui::feedback::{Tooltip, TooltipPortal};

fn find_tooltip_portal_node<'a>(
    node: &'a strata_layout::LayoutNode,
) -> Option<&'a strata_layout::LayoutNode> {
    if node.is_top_layer
        && node
            .element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("strata-tooltip-content-"))
    {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_tooltip_portal_node(child) {
            return Some(found);
        }
    }
    None
}

fn find_node_by_id<'a>(
    node: &'a strata_layout::LayoutNode,
    target_id: &str,
) -> Option<&'a strata_layout::LayoutNode> {
    if node.element_id.as_deref() == Some(target_id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_node_by_id(child, target_id) {
            return Some(found);
        }
    }
    None
}

#[test]
fn test_tooltip_portal_hover_delay_cancel_and_zero_layout_shift() {
    clear_persistent_signals();
    clear_dom_timers();

    let build_ui = || {
        rsx! {
            <div class="w-[400px] h-[240px] flex flex-row items-center gap-4 p-8 overflow-hidden">
                <TooltipPortal content="Toggle Telemetry" delay_ms={Some(300)} placement={Some(AnchorPlacement::Top)}>
                    <button id="btn-telemetry" class="w-[100px] h-[32px]">"Telemetry"</button>
                </TooltipPortal>
                <div id="sibling-box" class="w-[80px] h-[32px]">"Sibling"</div>
            </div>
        }
    };

    let mut rt = AppRuntime::new(build_ui(), 400.0, 240.0, 1.0);
    rt.freeze_clock_at_epoch();

    let btn_rect_before = find_node_by_id(&rt.layout_root, "btn-telemetry")
        .expect("btn-telemetry")
        .geometry
        .border_box;
    let sib_rect_before = find_node_by_id(&rt.layout_root, "sibling-box")
        .expect("sibling-box")
        .geometry
        .border_box;

    // 1. Hover over trigger: tooltip must NOT open immediately before delay_ms.
    rt.update_hover(
        btn_rect_before.x + 10.0,
        btn_rect_before.y + 10.0,
    );
    assert!(
        !rt.poll_dom_timers(),
        "tooltip should not open before 300ms hover delay"
    );
    assert!(find_tooltip_portal_node(&rt.layout_root).is_none());

    // 2. Leave before delay expires: timer is cancelled and tooltip stays closed.
    rt.update_hover(350.0, 200.0);
    rt.advance_clock(Duration::from_millis(400));
    rt.poll_dom_timers();
    rt.update_view(build_ui());
    assert!(
        find_tooltip_portal_node(&rt.layout_root).is_none(),
        "leaving before delay must cancel tooltip open timer"
    );

    // 3. Hover again, wait full 300ms, rebuild view: Top-Layer tooltip portal appears.
    rt.update_hover(
        btn_rect_before.x + 10.0,
        btn_rect_before.y + 10.0,
    );
    rt.advance_clock(Duration::from_millis(150));
    assert!(!rt.poll_dom_timers(), "150ms is still before 300ms delay");

    rt.advance_clock(Duration::from_millis(150));
    assert!(rt.poll_dom_timers(), "300ms dwell should fire timer");
    rt.update_view(build_ui());

    let tooltip_node = find_tooltip_portal_node(&rt.layout_root)
        .expect("tooltip portal node should render after delay");
    assert!(tooltip_node.is_top_layer);
    assert!(rt.find_by_text("Toggle Telemetry").is_some());

    // 4. Zero layout shift on trigger and sibling.
    let btn_rect_after = find_node_by_id(&rt.layout_root, "btn-telemetry")
        .expect("btn-telemetry")
        .geometry
        .border_box;
    let sib_rect_after = find_node_by_id(&rt.layout_root, "sibling-box")
        .expect("sibling-box")
        .geometry
        .border_box;
    assert_eq!(btn_rect_before, btn_rect_after);
    assert_eq!(sib_rect_before, sib_rect_after);

    // 5. MouseLeave closes tooltip immediately (hide_delay_ms = 0).
    rt.update_hover(350.0, 200.0);
    rt.update_view(build_ui());
    assert!(find_tooltip_portal_node(&rt.layout_root).is_none());
}

#[test]
fn test_tooltip_portal_viewport_clamping_near_top_left_edge() {
    clear_persistent_signals();
    clear_dom_timers();

    let build_ui = || {
        rsx! {
            <div class="w-[300px] h-[200px] flex flex-row items-start p-1">
                <Tooltip content="Viewport Clamped Tooltip">
                    <button id="edge-btn" class="w-[60px] h-[28px]">"Edge"</button>
                </Tooltip>
            </div>
        }
    };

    let mut rt = AppRuntime::new(build_ui(), 300.0, 200.0, 1.0);
    rt.freeze_clock_at_epoch();

    let btn_rect = find_node_by_id(&rt.layout_root, "edge-btn")
        .expect("edge-btn")
        .geometry
        .border_box;

    rt.update_hover(btn_rect.x + 8.0, btn_rect.y + 8.0);
    rt.advance_clock(Duration::from_millis(300));
    assert!(rt.poll_dom_timers());
    rt.update_view(build_ui());

    let tooltip_node = find_tooltip_portal_node(&rt.layout_root)
        .expect("default Tooltip should open after 300ms");
    let tr = tooltip_node.geometry.border_box;
    // Trigger is at top edge (y=4); Top placement should flip below trigger and clamp x >= 8.0.
    assert!(
        tr.y >= btn_rect.y + btn_rect.height,
        "tooltip near top viewport edge should flip below trigger, got {:?}",
        tr
    );
    assert!(
        tr.x >= 8.0 - 0.1 && tr.x + tr.width <= 300.0 - 8.0 + 0.1,
        "tooltip should be clamped inside viewport padding (8px), got {:?}",
        tr
    );
}
