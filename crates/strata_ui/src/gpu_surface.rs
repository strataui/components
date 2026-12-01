//! Declarative `<GpuSurface>` Component: Low-Level Hardware GPU Escape Hatch.

#![allow(non_snake_case)]

use std::sync::Arc;
use strata_dom::{Attribute, ClassList, NodeBlueprint, Tag, View};
use strata_macro::component;
pub use strata_render::custom_shader::{
    CustomShaderPipeline, FaceCullMode, GpuRenderCallback, GpuRenderContext, GpuSurfaceCallback,
    PrimitiveTopology, WgslShaderSource, WGSL_COMPUTE_TELEMETRY_SHADER, WGSL_PBR_3D_SHADER,
};

/// Declarative Low-Level GPU Escape Hatch Component.
///
/// Exposes raw GPU rendering pass hooks (`on_render`) and custom WGSL compute/fragment
/// shaders directly within the Strata component tree.
#[component]
pub fn GpuSurface(
    width: Option<f32>,
    height: Option<f32>,
    class: Option<&'static str>,
    on_render: Option<GpuRenderCallback>,
) -> View {
    let mut style = String::new();
    if let Some(w) = width {
        style.push_str(&format!("width: {}px; ", w.max(0.0)));
    }
    if let Some(h) = height {
        style.push_str(&format!("height: {}px; ", h.max(0.0)));
    }
    let mut class_tokens: Vec<String> = vec!["relative".to_string(), "overflow-hidden".to_string()];
    if let Some(custom) = class {
        class_tokens.extend(custom.split_whitespace().map(|s| s.to_string()));
    }

    let mut attrs = Vec::with_capacity(4);
    attrs.push(Attribute::property("data-strata-gpu-surface", "true"));
    if !style.is_empty() {
        attrs.push(Attribute::property("style", style.trim()));
    }
    if let Some(cb) = on_render {
        let payload: Arc<dyn std::any::Any + Send + Sync> = Arc::new(GpuSurfaceCallback::new(cb));
        attrs.push(Attribute::scene_payload_arc(payload));
    }

    View::new(NodeBlueprint::element(
        Tag::Canvas,
        ClassList::from(class_tokens),
        attrs,
        Vec::new(),
    ))
}
