//! High-Level Accessible Feedback & Overlay Components for Strata UI.

#![allow(non_snake_case)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use strata_dom::{NodeBlueprint, Signal, View};
use strata_icons::prelude::{Icon, IconName};
use strata_macro::{component, rsx};

use crate::primitives::{DismissableLayer, FocusTrap};

/// Counts focusable elements (buttons, inputs, selects, textareas, links, or tabindex >= 0) in blueprint tree.
pub fn count_focusable_elements(nodes: &[NodeBlueprint]) -> usize {
    let mut count = 0;
    for node in nodes {
        match node {
            NodeBlueprint::Element {
                tag,
                attributes,
                children,
                ..
            } => {
                let is_focusable_tag = matches!(
                    tag,
                    strata_dom::Tag::Button
                        | strata_dom::Tag::Input
                        | strata_dom::Tag::Select
                        | strata_dom::Tag::Textarea
                        | strata_dom::Tag::A
                );
                let has_tabindex = attributes.iter().any(|a| match a {
                    strata_dom::Attribute::Property { key, value } => {
                        key == "tabindex" && value != "-1"
                    }
                    _ => false,
                });
                if is_focusable_tag || has_tabindex {
                    count += 1;
                }
                count += count_focusable_elements(children);
            }
            NodeBlueprint::Fragment(children) => {
                count += count_focusable_elements(children);
            }
            _ => {}
        }
    }
    count
}

/// Modal Dialog overlay with backdrop blur, focus trap, and Escape/Backdrop dismissal.
#[component]
pub fn Modal(
    open: Signal<bool>,
    title: &'static str,
    description: Option<&'static str>,
    children: Option<Vec<NodeBlueprint>>,
    class: Option<&'static str>,
) -> View {
    if !open.get() {
        return rsx! { <></> };
    }

    let op = open.clone();
    let op_backdrop = open.clone();
    let op_key = open.clone();
    let custom = class.unwrap_or("");

    static MODAL_COUNTER: AtomicU64 = AtomicU64::new(1);
    let modal_id = MODAL_COUNTER.fetch_add(1, Ordering::Relaxed);
    let title_id = format!("strata-modal-title-{modal_id}");
    let desc_id = format!("strata-modal-desc-{modal_id}");

    let inner_children = children.unwrap_or_default();
    let child_focus_count = count_focusable_elements(&inner_children);
    let total_focusable = (1 + child_focus_count).max(1);

    let focus_trap = std::rc::Rc::new(std::cell::RefCell::new(FocusTrap::new(total_focusable)));
    let trap_clone = focus_trap.clone();

    let on_keydown = move |e: strata_dom::Event| {
        if DismissableLayer::should_dismiss_on_escape(&e.key)
            || DismissableLayer::should_dismiss_on_escape(&e.code)
        {
            op_key.set(false);
            e.prevent_default();
            e.stop_propagation();
        } else if e.key == "Tab" {
            e.prevent_default();
            e.stop_propagation();
            let mut trap = trap_clone.borrow_mut();
            if e.shift_key {
                trap.prev();
            } else {
                trap.next();
            }
        }
    };

    rsx! {
        <div
            class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm p-4 animate-in fade-in duration-200"
            role="dialog"
            aria-modal="true"
            aria-labelledby={title_id.clone()}
            aria-describedby={if description.is_some() { desc_id.clone() } else { String::new() }}
            tabindex="0"
            data-focus-trap="true"
            onkeydown={on_keydown}
        >
            <div
                class="fixed inset-0"
                onclick={move |_| op_backdrop.set(false)}
            />
            <div class={format!("relative z-10 w-full max-w-lg rounded-2xl bg-neutral-900 border border-neutral-800 shadow-2xl p-6 flex flex-col gap-5 {}", custom)}>
                <div class="flex items-start justify-between border-b border-neutral-800/80 pb-4">
                    <div class="flex flex-col gap-1">
                        <h2 id={title_id} class="text-lg font-bold text-white tracking-tight">{title}</h2>
                        {if let Some(desc) = description {
                            rsx! { <p id={desc_id} class="text-xs text-neutral-400">{desc}</p> }
                        } else {
                            rsx! { <></> }
                        }}
                    </div>
                    <button
                        type="button"
                        class="text-neutral-400 hover:text-white p-1 rounded-lg hover:bg-neutral-800/60 transition-colors cursor-pointer select-none"
                        onclick={move |_| op.set(false)}
                        aria-label="Close dialog"
                    >
                        {Icon(IconName::X, Some("w-4 h-4 text-current")).root}
                    </button>
                </div>
                <div class="text-sm text-neutral-300">
                    {inner_children}
                </div>
            </div>
        </div>
    }
}

/// Slide-over Drawer sheet from viewport edges (left, right, top, bottom).
#[component]
pub fn Drawer(
    open: Signal<bool>,
    side: Option<&'static str>,
    title: Option<&'static str>,
    children: Option<Vec<NodeBlueprint>>,
    class: Option<&'static str>,
) -> View {
    if !open.get() {
        return rsx! { <></> };
    }

    let op = open.clone();
    let op_backdrop = open.clone();
    let op_key = open.clone();
    let s = side.unwrap_or("right");

    static DRAWER_COUNTER: AtomicU64 = AtomicU64::new(1);
    let drawer_id = DRAWER_COUNTER.fetch_add(1, Ordering::Relaxed);
    let title_id = format!("strata-drawer-title-{drawer_id}");

    let inner_children = children.unwrap_or_default();
    let child_focus_count = count_focusable_elements(&inner_children);
    let total_focusable = (1 + child_focus_count).max(1);

    let focus_trap = std::rc::Rc::new(std::cell::RefCell::new(FocusTrap::new(total_focusable)));
    let trap_clone = focus_trap.clone();

    let on_keydown = move |e: strata_dom::Event| {
        if DismissableLayer::should_dismiss_on_escape(&e.key)
            || DismissableLayer::should_dismiss_on_escape(&e.code)
        {
            op_key.set(false);
            e.prevent_default();
            e.stop_propagation();
        } else if e.key == "Tab" {
            e.prevent_default();
            e.stop_propagation();
            let mut trap = trap_clone.borrow_mut();
            if e.shift_key {
                trap.prev();
            } else {
                trap.next();
            }
        }
    };

    let placement_classes = match s {
        "left" => "top-0 bottom-0 left-0 w-80 border-r",
        "top" => "top-0 left-0 right-0 h-80 border-b",
        "bottom" => "bottom-0 left-0 right-0 h-80 border-t",
        _ => "top-0 bottom-0 right-0 w-80 border-l",
    };

    let custom = class.unwrap_or("");

    rsx! {
        <div
            class="fixed inset-0 z-50 bg-black/60 backdrop-blur-sm"
            role="dialog"
            aria-modal="true"
            aria-labelledby={if title.is_some() { title_id.clone() } else { String::new() }}
            tabindex="0"
            data-focus-trap="true"
            onkeydown={on_keydown}
        >
            <div
                class="fixed inset-0"
                onclick={move |_| op_backdrop.set(false)}
            />
            <div class={format!("fixed z-10 bg-neutral-900 border-neutral-800 shadow-2xl p-6 flex flex-col gap-4 overflow-y-auto {} {}", placement_classes, custom)}>
                <div class="flex items-center justify-between border-b border-neutral-800 pb-3">
                    {if let Some(t) = title {
                        rsx! { <h3 id={title_id} class="text-base font-semibold text-white">{t}</h3> }
                    } else {
                        rsx! { <></> }
                    }}
                    <button
                        type="button"
                        class="text-neutral-400 hover:text-white cursor-pointer select-none"
                        onclick={move |_| op.set(false)}
                        aria-label="Close drawer"
                    >
                        {Icon(IconName::X, Some("w-4 h-4 text-current")).root}
                    </button>
                </div>
                <div class="flex-1 text-sm text-neutral-300">
                    {inner_children}
                </div>
            </div>
        </div>
    }
}

/// Hover-delay, viewport-clamped Top-Layer Tooltip portal primitive.
///
/// Renders the trigger inline with zero layout shift and mounts a non-blocking Top-Layer
/// `<Portal>` via [`strata_dom::create_tooltip_portal`] only while open.
#[component]
pub fn TooltipPortal(
    content: Option<String>,
    tooltip_content: Option<NodeBlueprint>,
    children: Option<Vec<NodeBlueprint>>,
    placement: Option<strata_dom::AnchorPlacement>,
    delay_ms: Option<u64>,
    hide_delay_ms: Option<u64>,
    offset: Option<f32>,
    disabled: Option<bool>,
    class: Option<&'static str>,
) -> View {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;

    let base_id = strata_dom::use_id();
    let trigger_id = format!("strata-tooltip-trigger-{base_id}");
    let tooltip_id = format!("strata-tooltip-content-{base_id}");

    let is_open = strata_dom::use_persistent_signal(&format!("{trigger_id}:open"), || false);
    let timer_slot = strata_dom::use_persistent_signal(&format!("{trigger_id}:timer"), || {
        Rc::new(RefCell::new(None::<strata_dom::TimerId>))
    });

    let delay = delay_ms.unwrap_or(300);
    let hide_delay = hide_delay_ms.unwrap_or(0);
    let is_disabled = disabled.unwrap_or(false);
    let anchor_placement = placement.unwrap_or(strata_dom::AnchorPlacement::Top);
    let anchor_offset = offset.unwrap_or(6.0);

    if is_disabled && is_open.get() {
        if let Some(tid) = timer_slot.get().borrow_mut().take() {
            strata_dom::cancel_timeout(tid);
        }
        is_open.set(false);
    }

    let make_show = |open_sig: Signal<bool>,
                     slot_sig: Signal<Rc<RefCell<Option<strata_dom::TimerId>>>>| {
        move |_: strata_dom::Event| {
            let slot = slot_sig.get();
            if let Some(tid) = slot.borrow_mut().take() {
                strata_dom::cancel_timeout(tid);
            }
            if is_disabled {
                return;
            }
            if delay == 0 {
                open_sig.set(true);
            } else {
                let open_cb = open_sig.clone();
                let slot_cb = Rc::clone(&slot);
                let tid = strata_dom::schedule_timeout(Duration::from_millis(delay), move || {
                    *slot_cb.borrow_mut() = None;
                    open_cb.set(true);
                });
                *slot.borrow_mut() = Some(tid);
            }
        }
    };

    let make_hide = |open_sig: Signal<bool>,
                     slot_sig: Signal<Rc<RefCell<Option<strata_dom::TimerId>>>>| {
        move |_: strata_dom::Event| {
            let slot = slot_sig.get();
            if let Some(tid) = slot.borrow_mut().take() {
                strata_dom::cancel_timeout(tid);
            }
            if hide_delay == 0 {
                open_sig.set(false);
            } else {
                let open_cb = open_sig.clone();
                let slot_cb = Rc::clone(&slot);
                let tid =
                    strata_dom::schedule_timeout(Duration::from_millis(hide_delay), move || {
                        *slot_cb.borrow_mut() = None;
                        open_cb.set(false);
                    });
                *slot.borrow_mut() = Some(tid);
            }
        }
    };

    let on_enter = make_show(is_open.clone(), timer_slot.clone());
    let on_focus = make_show(is_open.clone(), timer_slot.clone());
    let on_leave = make_hide(is_open.clone(), timer_slot.clone());
    let on_blur = make_hide(is_open.clone(), timer_slot.clone());
    let on_down = make_hide(is_open.clone(), timer_slot.clone());
    let on_key = {
        let open_sig = is_open.clone();
        let slot_sig = timer_slot.clone();
        move |e: strata_dom::Event| {
            if e.key == "Escape" {
                if let Some(tid) = slot_sig.get().borrow_mut().take() {
                    strata_dom::cancel_timeout(tid);
                }
                open_sig.set(false);
            }
        }
    };

    let custom = class.unwrap_or("");
    let currently_open = !is_disabled && is_open.get();
    let portal_view = if currently_open {
        let bubble_class = format!(
            "flex items-center px-2.5 py-1 rounded-md bg-neutral-900 border border-neutral-700 text-xs font-medium text-neutral-100 shadow-lg pointer-events-none whitespace-nowrap {custom}"
        );
        let bubble = if let Some(custom_node) = tooltip_content {
            rsx! { <div class={bubble_class}>{custom_node}</div> }
        } else {
            let text = content.unwrap_or_default();
            rsx! { <div class={bubble_class}>{text}</div> }
        };
        Some(strata_dom::create_tooltip_portal(
            trigger_id.clone(),
            anchor_placement,
            anchor_offset,
            tooltip_id.clone(),
            bubble,
        ))
    } else {
        None
    };

    let described_by = if currently_open {
        tooltip_id
    } else {
        String::new()
    };

    rsx! {
        <div
            id={trigger_id}
            class="inline-flex"
            aria-describedby={described_by}
            onmouseenter={on_enter}
            onmouseleave={on_leave}
            onfocus={on_focus}
            onblur={on_blur}
            onmousedown={on_down}
            onkeydown={on_key}
        >
            {children.unwrap_or_default()}
            {if let Some(p) = portal_view {
                p.root
            } else {
                NodeBlueprint::Fragment(vec![])
            }}
        </div>
    }
}

/// Floating Tooltip appearing on hover or focus in a viewport-clamped Top-Layer portal.
#[component]
pub fn Tooltip(
    content: &'static str,
    children: Option<Vec<NodeBlueprint>>,
    class: Option<&'static str>,
) -> View {
    TooltipPortal(
        Some(content.to_string()),
        None,
        children,
        None,
        None,
        None,
        None,
        None,
        class,
    )
}

/// Alert banner style variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlertVariant {
    #[default]
    Info,
    Success,
    Warning,
    Destructive,
}

/// Accessible inline Alert notification banner with status icon.
#[component]
pub fn Alert(
    variant: Option<AlertVariant>,
    title: &'static str,
    description: Option<&'static str>,
    children: Option<Vec<NodeBlueprint>>,
    class: Option<&'static str>,
) -> View {
    let var = variant.unwrap_or_default();
    let (border, bg, text, icon) = match var {
        AlertVariant::Info => (
            "border-indigo-500/20",
            "bg-indigo-500/10",
            "text-indigo-400",
            IconName::Info,
        ),
        AlertVariant::Success => (
            "border-emerald-500/20",
            "bg-emerald-500/10",
            "text-emerald-400",
            IconName::CheckCircle2,
        ),
        AlertVariant::Warning => (
            "border-amber-500/20",
            "bg-amber-500/10",
            "text-amber-400",
            IconName::AlertTriangle,
        ),
        AlertVariant::Destructive => (
            "border-rose-500/20",
            "bg-rose-500/10",
            "text-rose-400",
            IconName::AlertOctagon,
        ),
    };

    let custom = class.unwrap_or("");

    rsx! {
        <div class={format!("w-full rounded-xl border p-4 flex gap-3.5 {} {} {}", border, bg, custom)}>
            <div class={format!("flex-shrink-0 mt-0.5 {}", text)}>
                {Icon(icon, Some("w-5 h-5 text-current")).root}
            </div>
            <div class="flex flex-col gap-1 flex-1">
                <h4 class={format!("text-sm font-semibold {}", text)}>{title}</h4>
                {if let Some(desc) = description {
                    rsx! { <p class="text-xs text-neutral-300 leading-relaxed">{desc}</p> }
                } else {
                    rsx! { <></> }
                }}
                {children.unwrap_or_default()}
            </div>
        </div>
    }
}

/// Linear Progress bar (determinate or indeterminate).
#[component]
pub fn Progress(value: Option<f32>, class: Option<&'static str>) -> View {
    let custom = class.unwrap_or("");
    let base = "w-full h-2 rounded-full bg-neutral-800 overflow-hidden relative";

    rsx! {
        <div class={format!("{} {}", base, custom)}>
            {if let Some(val) = value {
                let clamped = val.clamp(0.0, 100.0);
                rsx! {
                    <div
                        class="h-full bg-indigo-600 rounded-full transition-all duration-300"
                        style={format!("width: {clamped:.1}%;")}
                    />
                }
            } else {
                rsx! {
                    <div class="h-full w-1/3 bg-indigo-600 rounded-full animate-pulse" />
                }
            }}
        </div>
    }
}

/// Circular Loading Spinner.
#[component]
pub fn Spinner(size: Option<&'static str>, class: Option<&'static str>) -> View {
    let sz = size.unwrap_or("w-5 h-5");
    let custom = class.unwrap_or("text-indigo-500");

    rsx! {
        <div class={format!("animate-spin {}", custom)}>
            {Icon(IconName::Loader2, Some(sz)).root}
        </div>
    }
}

/// Shimmer Skeleton placeholder loader.
#[component]
pub fn Skeleton(class: Option<&'static str>) -> View {
    let custom = class.unwrap_or("w-full h-4");
    rsx! {
        <div class={format!("rounded-lg bg-neutral-800/80 animate-pulse {}", custom)} />
    }
}

/// Empty state illustration and prompt when data collections are empty.
#[component]
pub fn EmptyState(
    icon: Option<IconName>,
    title: &'static str,
    description: Option<&'static str>,
    children: Option<Vec<NodeBlueprint>>,
    class: Option<&'static str>,
) -> View {
    let ic = icon.unwrap_or(IconName::Box);
    let custom = class.unwrap_or("");

    rsx! {
        <div class={format!("flex flex-col items-center justify-center p-8 text-center rounded-2xl border border-dashed border-neutral-800 bg-neutral-900/40 gap-3 {}", custom)}>
            <div class="p-3 rounded-xl bg-neutral-800/60 text-neutral-400">
                {Icon(ic, Some("w-8 h-8 text-current")).root}
            </div>
            <div class="flex flex-col gap-1 max-w-sm">
                <h3 class="text-sm font-semibold text-white">{title}</h3>
                {if let Some(desc) = description {
                    rsx! { <p class="text-xs text-neutral-400 leading-relaxed">{desc}</p> }
                } else {
                    rsx! { <></> }
                }}
            </div>
            {if let Some(ch) = children {
                rsx! { <div class="mt-2 flex items-center gap-2">{ch}</div> }
            } else {
                rsx! { <></> }
            }}
        </div>
    }
}

/// Classification category for toast notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Warning,
    Info,
}

/// Single notification message entry in the toast queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastMessage {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub description: Option<String>,
}

static TOAST_ID_GEN: AtomicU64 = AtomicU64::new(1);
static TOAST_QUEUE: Mutex<Vec<ToastMessage>> = Mutex::new(Vec::new());

/// Global reactive notification queue (Sonner-style).
pub struct Toast;

impl Toast {
    pub fn success(title: impl Into<String>) -> u64 {
        Self::push(ToastKind::Success, title, None)
    }

    pub fn error(title: impl Into<String>) -> u64 {
        Self::push(ToastKind::Error, title, None)
    }

    pub fn warning(title: impl Into<String>) -> u64 {
        Self::push(ToastKind::Warning, title, None)
    }

    pub fn info(title: impl Into<String>) -> u64 {
        Self::push(ToastKind::Info, title, None)
    }

    pub fn push(kind: ToastKind, title: impl Into<String>, description: Option<String>) -> u64 {
        let id = TOAST_ID_GEN.fetch_add(1, Ordering::Relaxed);
        let msg = ToastMessage {
            id,
            kind,
            title: title.into(),
            description,
        };
        if let Ok(mut q) = TOAST_QUEUE.lock() {
            q.push(msg);
        }
        id
    }

    pub fn dismiss(id: u64) {
        if let Ok(mut q) = TOAST_QUEUE.lock() {
            q.retain(|m| m.id != id);
        }
    }

    pub fn get_all() -> Vec<ToastMessage> {
        if let Ok(q) = TOAST_QUEUE.lock() {
            q.clone()
        } else {
            Vec::new()
        }
    }

    pub fn clear() {
        if let Ok(mut q) = TOAST_QUEUE.lock() {
            q.clear();
        }
    }
}

/// Container component rendering active toast notifications in the corner.
#[component]
pub fn ToastContainer(class: Option<&'static str>) -> View {
    let items = Toast::get_all();
    let custom = class.unwrap_or("bottom-4 right-4");

    rsx! {
        <div class={format!("fixed z-50 flex flex-col gap-2 pointer-events-none {}", custom)}>
            {items.into_iter().map(|item| {
                let (border, icon, text_color) = match item.kind {
                    ToastKind::Success => ("border-emerald-500/20 bg-emerald-950/60", IconName::CheckCircle2, "text-emerald-400"),
                    ToastKind::Error => ("border-rose-500/20 bg-rose-950/60", IconName::AlertOctagon, "text-rose-400"),
                    ToastKind::Warning => ("border-amber-500/20 bg-amber-950/60", IconName::AlertTriangle, "text-amber-400"),
                    ToastKind::Info => ("border-indigo-500/20 bg-indigo-950/60", IconName::Info, "text-indigo-400"),
                };
                let id = item.id;
                rsx! {
                    <div class={format!("pointer-events-auto flex items-center gap-3 px-4 py-3 rounded-xl border backdrop-blur-md shadow-2xl min-w-[280px] max-w-sm text-sm text-white animate-in slide-in-from-bottom-2 {}", border)}>
                        <span class={text_color}>
                            {Icon(icon, Some("w-4 h-4 text-current")).root}
                        </span>
                        <div class="flex-1 flex flex-col">
                            <span class="font-medium">{item.title}</span>
                            {if let Some(desc) = item.description {
                                rsx! { <span class="text-xs text-neutral-400">{desc}</span> }
                            } else {
                                rsx! { <></> }
                            }}
                        </div>
                        <button
                            type="button"
                            class="text-neutral-400 hover:text-white cursor-pointer"
                            onclick={move |_| Toast::dismiss(id)}
                        >
                            {Icon(IconName::X, Some("w-3.5 h-3.5 text-current")).root}
                        </button>
                    </div>
                }
            })}
        </div>
    }
}
